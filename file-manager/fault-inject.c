/* Test-only interception. All faults are confined to one explicitly named
 * synthetic engine fixture or journal. No production binary includes this. */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <stdbool.h>
#include <signal.h>
#include <stdint.h>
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

static bool bound_worker_file(int fd) {
    const char *journal = getenv("FM_INJECT_JOURNAL");
    char target[4096], expected[4096];
    struct stat metadata;
    if (!journal || !strstr(journal, "/target/file-manager-tests/run-") ||
        !fd_path(fd, target, sizeof(target))) return false;
    if (snprintf(expected, sizeof(expected), "%s/worker-mount/destination", journal) >= (int)sizeof(expected)) return false;
    return !strcmp(target, expected) && fstat(fd, &metadata) == 0 && S_ISREG(metadata.st_mode);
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

static void bound_write_pause(const char *phase, int fd, ssize_t result, int error) {
    char path[4096];
    struct stat metadata;
    if (!fd_path(fd, path, sizeof(path)) || fstat(fd, &metadata)) return;
    fprintf(stderr, "FM_BOUND_WRITE\t%s\t%s\t%ld\t%ld\t%zd\t%d\t%ju\t%ju\t%s\n",
            getenv("FM_INJECT_INVOCATION"), phase, (long)getpid(), (long)getpgrp(), result, error,
            (uintmax_t)metadata.st_dev, (uintmax_t)metadata.st_ino, path);
    fflush(stderr);
    raise(SIGSTOP);
}

ssize_t write(int fd, const void *data, size_t size) {
    ssize_t (*real_write)(int, const void *, size_t) = dlsym(RTLD_NEXT, "write");
    static bool shortened;
    if (journal_fault(fd, "write")) return -1;
    static bool bound_paused;
    if ((mode_is("worker-bound-write") || mode_is("worker-bound-error")) && bound_worker_file(fd)) {
        bool first = !bound_paused;
        if (first) {
            bound_paused = true;
            bound_write_pause("before", fd, 0, 0);
        }
        ssize_t result;
        if (mode_is("worker-bound-error")) {
            report("write", ENOSPC, fd, NULL, -1, NULL);
            result = -1;
        } else {
            result = real_write(fd, data, size);
        }
        int saved_errno = errno;
        if (first) bound_write_pause("after", fd, result, result < 0 ? saved_errno : 0);
        errno = saved_errno;
        return result;
    }
    if (!shortened && mode_is("stage-short-write") && size > 2 &&
        (matches(fd, "FM_INJECT_FIXTURE", "dst/.fm-staging-copy-v1/", true) || bound_worker_file(fd))) {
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
    if ((mode_is("stage-write") || mode_is("worker-unlink-race")) && (matches(fd, "FM_INJECT_FIXTURE", "dst/.fm-staging-copy-v1/", true) || bound_worker_file(fd))) {
        report("write", ENOSPC, fd, NULL, -1, NULL);
        return -1;
    }
    if (mode_is("partial-wait") && size >= 2 && (matches(fd, "FM_INJECT_FIXTURE", "dst/.fm-staging-copy-v1/", true) || bound_worker_file(fd))) {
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
    if (mode_is("stage-sync") && (matches(fd, "FM_INJECT_FIXTURE", "dst/.fm-staging-copy-v1/", true) || bound_worker_file(fd))) {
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

/* Test-only worker rename barriers. Resolve only the parent, because f must
 * be absent at the first barrier. No syscall is replaced or denied here. */
static bool rename_leaf(int dir, const char *name, char *parent, char *leaf) {
    char path[4096], base[4096];
    if (name[0] == '/') {
        if (snprintf(path, sizeof(path), "%s", name) >= (int)sizeof(path)) return false;
    } else {
        if (dir == AT_FDCWD) {
            if (!getcwd(base, sizeof(base))) return false;
        } else if (!fd_path(dir, base, sizeof(base))) return false;
        if (snprintf(path, sizeof(path), "%s/%s", base, name) >= (int)sizeof(path)) return false;
    }
    char *slash = strrchr(path, '/');
    if (!slash || !slash[1] || strlen(slash + 1) >= 256) return false;
    strcpy(leaf, slash + 1);
    *slash = '\0';
    return realpath(path, parent) != NULL;
}

static bool worker_rename_match(int olddir, const char *oldname, int newdir, const char *newname,
                                char *stage, char *temporary) {
    const char *fixture = getenv("FM_INJECT_FIXTURE");
    char oldparent[4096], newparent[4096], newleaf[256];
    if (!mode_is("worker-rename-race") || !fixture || !strstr(fixture, "/target/file-manager-tests/run-") ||
        !strstr(fixture, "/case-W06")) return false;
    if (snprintf(stage, 4096, "%s/dst/.fm-staging-copy-v1", fixture) >= 4096) return false;
    return rename_leaf(olddir, oldname, oldparent, temporary) &&
           rename_leaf(newdir, newname, newparent, newleaf) &&
           !strcmp(oldparent, stage) && !strcmp(newparent, stage) &&
           !strncmp(temporary, ".f.", 3) && !strcmp(newleaf, "f");
}

static void worker_namespace_pause(const char *kind, const char *operation, const char *phase, const char *stage, const char *temporary, int result, int error) {
    fprintf(stderr, "FM_WORKER_%s\t%s\t%s\t%s\t%ld\t%ld\t%d\t%d\t%s\t%s\n",
            kind, getenv("FM_INJECT_INVOCATION"), operation, phase, (long)getpid(), (long)getpgrp(), result, error, stage, temporary);
    fflush(stderr);
    raise(SIGSTOP);
}

int renameat(int olddir, const char *oldname, int newdir, const char *newname) {
    int (*real_rename)(int, const char *, int, const char *) = dlsym(RTLD_NEXT, "renameat");
    char stage[4096], temporary[256];
    bool targeted = worker_rename_match(olddir, oldname, newdir, newname, stage, temporary);
    if (targeted) worker_namespace_pause("RENAME", "renameat", "before", stage, temporary, 0, 0);
    int result = real_rename(olddir, oldname, newdir, newname);
    int saved_errno = errno;
    if (targeted) worker_namespace_pause("RENAME", "renameat", "after", stage, temporary, result, result == 0 ? 0 : saved_errno);
    errno = saved_errno;
    return result;
}

int rename(const char *oldname, const char *newname) {
    int (*real_rename)(const char *, const char *) = dlsym(RTLD_NEXT, "rename");
    char stage[4096], temporary[256];
    bool targeted = worker_rename_match(AT_FDCWD, oldname, AT_FDCWD, newname, stage, temporary);
    if (targeted) worker_namespace_pause("RENAME", "rename", "before", stage, temporary, 0, 0);
    int result = real_rename(oldname, newname);
    int saved_errno = errno;
    if (targeted) worker_namespace_pause("RENAME", "rename", "after", stage, temporary, result, result == 0 ? 0 : saved_errno);
    errno = saved_errno;
    return result;
}

static bool worker_unlink_match(int dir, const char *name, char *stage, char *temporary) {
    const char *fixture = getenv("FM_INJECT_FIXTURE");
    char parent[4096];
    if (!mode_is("worker-unlink-race") || !fixture || !strstr(fixture, "/target/file-manager-tests/run-") ||
        !strstr(fixture, "/case-W07")) return false;
    if (snprintf(stage, 4096, "%s/dst/.fm-staging-copy-v1", fixture) >= 4096) return false;
    return rename_leaf(dir, name, parent, temporary) && !strcmp(parent, stage) && !strncmp(temporary, ".f.", 3);
}

int unlinkat(int dir, const char *name, int flags) {
    int (*real_unlink)(int, const char *, int) = dlsym(RTLD_NEXT, "unlinkat");
    char stage[4096], temporary[256];
    bool targeted = flags == 0 && worker_unlink_match(dir, name, stage, temporary);
    if (targeted) worker_namespace_pause("UNLINK", "unlinkat", "before", stage, temporary, 0, 0);
    int result = real_unlink(dir, name, flags);
    int saved_errno = errno;
    if (targeted) worker_namespace_pause("UNLINK", "unlinkat", "after", stage, temporary, result, result == 0 ? 0 : saved_errno);
    errno = saved_errno;
    return result;
}

int unlink(const char *name) {
    int (*real_unlink)(const char *) = dlsym(RTLD_NEXT, "unlink");
    char stage[4096], temporary[256];
    bool targeted = worker_unlink_match(AT_FDCWD, name, stage, temporary);
    if (targeted) worker_namespace_pause("UNLINK", "unlink", "before", stage, temporary, 0, 0);
    int result = real_unlink(name);
    int saved_errno = errno;
    if (targeted) worker_namespace_pause("UNLINK", "unlink", "after", stage, temporary, result, result == 0 ? 0 : saved_errno);
    errno = saved_errno;
    return result;
}
