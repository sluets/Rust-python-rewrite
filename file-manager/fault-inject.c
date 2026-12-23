/* Test-only interception. All faults are confined to one explicitly named
 * synthetic engine fixture or journal. No production binary includes this. */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

static bool fd_path(int fd, char *path, size_t capacity) {
    char link[64];
    snprintf(link, sizeof(link), "/proc/self/fd/%d", fd);
    ssize_t n = readlink(link, path, capacity - 1);
    if (n < 0) return false;
    path[n] = '\0';
    return true;
}

static bool matches(int fd, const char *variable, const char *suffix_prefix, bool regular) {
    const char *root = getenv(variable);
    char path[4096];
    struct stat metadata;
    if (!root || !strstr(root, "/case-") || !fd_path(fd, path, sizeof(path))) return false;
    size_t size = strlen(root);
    if (strncmp(path, root, size) || path[size] != '/') return false;
    if (strncmp(path + size + 1, suffix_prefix, strlen(suffix_prefix))) return false;
    if (fstat(fd, &metadata) < 0) return false;
    return regular ? S_ISREG(metadata.st_mode) : S_ISDIR(metadata.st_mode);
}

static bool mode_is(const char *mode) {
    const char *selected = getenv("FM_INJECT_MODE");
    return selected && !strcmp(selected, mode);
}

static void report(const char *operation, int error, int fd, const char *name, int target_fd, const char *target_name) {
    static unsigned occurrence;
    const char *invocation = getenv("FM_INJECT_INVOCATION");
    char path[4096], target[4096];
    if (invocation && fd_path(fd, path, sizeof(path))) {
        if (name && target_name && fd_path(target_fd, target, sizeof(target))) {
            fprintf(stderr, "FM_IO_FAULT %s %s %ld %ld %u %d %s/%s -> %s/%s\n",
                    invocation, operation, (long)getpid(), (long)getpgrp(), ++occurrence, error,
                    path, name, target, target_name);
        } else if (!name) {
            fprintf(stderr, "FM_IO_FAULT %s %s %ld %ld %u %d %s\n",
                    invocation, operation, (long)getpid(), (long)getpgrp(), ++occurrence, error, path);
        }
    }
    errno = error;
}

/* Journal faults target the coordinator's exact pending record. */
static bool journal_fault(int fd, const char *operation) {
    const char *mode = getenv("FM_INJECT_MODE");
    const char *journal = getenv("FM_INJECT_JOURNAL");
    const char *invocation = getenv("FM_INJECT_INVOCATION");
    unsigned sequence;
    int error;
    if (!mode || !journal || !invocation || !strstr(journal, "/target/file-manager-tests/run-")) return false;
    if (!strcmp(mode, "journal-sync-6-eio") && !strcmp(operation, "fsync")) {
        sequence = 6;
        error = EIO;
    } else if (strcmp(operation, "write")) {
        return false;
    } else if (!strcmp(mode, "journal-write-1-enospc")) {
        sequence = 1;
        error = ENOSPC;
    } else if (!strcmp(mode, "journal-write-6-eio")) {
        sequence = 6;
        error = EIO;
    } else if (!strcmp(mode, "journal-write-8-enospc")) {
        sequence = 8;
        error = ENOSPC;
    } else {
        return false;
    }
    char path[4096], expected[4096];
    struct stat metadata;
    int length = snprintf(expected, sizeof(expected), "%s/pending-%ld-%u", journal, (long)getpid(), sequence);
    if (length < 0 || (size_t)length >= sizeof(expected) || !fd_path(fd, path, sizeof(path)) ||
        strcmp(path, expected) || fstat(fd, &metadata) < 0 || !S_ISREG(metadata.st_mode)) return false;
    fprintf(stderr, "FM_JOURNAL_FAULT %s %s %ld %u %d %s\n", invocation, operation, (long)getpid(), sequence, error, path);
    errno = error;
    return true;
}

ssize_t write(int fd, const void *data, size_t size) {
    ssize_t (*real_write)(int, const void *, size_t) = dlsym(RTLD_NEXT, "write");
    static bool shortened;
    if (journal_fault(fd, "write")) return -1;
    if (!shortened && mode_is("stage-short-write") && size > 2 &&
        matches(fd, "FM_INJECT_FIXTURE", "dst/.fm-staging-copy-v1/", true)) {
        char path[4096];
        const char *invocation = getenv("FM_INJECT_INVOCATION");
        if (invocation && fd_path(fd, path, sizeof(path))) {
            shortened = true;
            ssize_t wrote = real_write(fd, data, 2);
            int saved_errno = errno;
            fprintf(stderr, "FM_SHORT_WRITE %s %ld %ld %zu %zd %s\n",
                    invocation, (long)getpid(), (long)getpgrp(), size, wrote, path);
            errno = saved_errno;
            return wrote;
        }
    }
    if (mode_is("stage-write") && matches(fd, "FM_INJECT_FIXTURE", "dst/.fm-staging-copy-v1/", true)) {
        report("write", ENOSPC, fd, NULL, -1, NULL);
        return -1;
    }
    if (mode_is("partial-wait") && size >= 2 && matches(fd, "FM_INJECT_FIXTURE", "dst/.fm-staging-copy-v1/", true)) {
        ssize_t wrote = real_write(fd, data, 2);
        if (wrote == 2) {
            char path[4096];
            if (fd_path(fd, path, sizeof(path))) {
                fprintf(stderr, "FM_PARTIAL_WAIT pid=%ld path=%s\n", (long)getpid(), path);
                fflush(stderr);
                for (;;) pause();
            }
        }
        return wrote;
    }
    return real_write(fd, data, size);
}

int fsync(int fd) {
    int (*real_fsync)(int) = dlsym(RTLD_NEXT, "fsync");
    if (journal_fault(fd, "fsync")) return -1;
    if (mode_is("coordinator-stage-sync") && getpid() == getpgrp() &&
        matches(fd, "FM_INJECT_FIXTURE", "dst/.fm-staging-copy-v1/f", true)) {
        report("fsync", EIO, fd, NULL, -1, NULL);
        return -1;
    }
    if (mode_is("stage-sync") && matches(fd, "FM_INJECT_FIXTURE", "dst/.fm-staging-copy-v1/", true)) {
        report("fsync", EIO, fd, NULL, -1, NULL);
        return -1;
    }
    if (mode_is("publish-sync") && matches(fd, "FM_INJECT_FIXTURE", "dst", false)) {
        char path[4096];
        const char *fixture = getenv("FM_INJECT_FIXTURE");
        char destination[4096];
        snprintf(destination, sizeof(destination), "%s/dst", fixture);
        if (fd_path(fd, path, sizeof(path)) && !strcmp(path, destination) && faccessat(fd, "f", F_OK, AT_SYMLINK_NOFOLLOW) == 0) {
            report("fsync", EIO, fd, NULL, -1, NULL);
            return -1;
        }
    }
    return real_fsync(fd);
}

int renameat2(int olddir, const char *oldname, int newdir, const char *newname, unsigned flags) {
    int (*real_rename)(int, const char *, int, const char *, unsigned) = dlsym(RTLD_NEXT, "renameat2");
    if (mode_is("publish-rename") && !strcmp(oldname, "f") && !strcmp(newname, "f") &&
        matches(olddir, "FM_INJECT_FIXTURE", "dst/.fm-staging-copy-v1", false)) {
        report("renameat2", EIO, olddir, oldname, newdir, newname);
        return -1;
    }
    return real_rename(olddir, oldname, newdir, newname, flags);
}
