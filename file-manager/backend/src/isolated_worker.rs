//! Single-file rsync authority boundary. The worker sees only two bind-mounted
//! regular-file aliases on a private tmpfs. No staging directory is passed to rsync.
use super::*;
use std::os::unix::ffi::OsStrExt;

fn mount_path(
    source: Option<&Path>,
    target: &Path,
    filesystem: Option<&str>,
    flags: libc::c_ulong,
    options: Option<&str>,
) -> Result<()> {
    let source = source
        .map(|path| CString::new(path.as_os_str().as_bytes()))
        .transpose()?;
    let target = CString::new(target.as_os_str().as_bytes())?;
    let filesystem = filesystem.map(CString::new).transpose()?;
    let options = options.map(CString::new).transpose()?;
    // SAFETY: all paths and options are owned NUL-terminated strings. Only called
    // after entry into a private user and mount namespace.
    checked(unsafe {
        libc::mount(
            source.as_ref().map_or(std::ptr::null(), |s| s.as_ptr()),
            target.as_ptr(),
            filesystem.as_ref().map_or(std::ptr::null(), |s| s.as_ptr()),
            flags,
            options
                .as_ref()
                .map_or(std::ptr::null(), |s| s.as_ptr().cast()),
        )
    })?;
    Ok(())
}

fn bind_file(root: &Dir, source: &Path, name: &str, expected: (u64, u64)) -> Result<()> {
    root.open_entry(name, libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL, 0o600)?;
    mount_path(
        Some(source),
        &root.proc_path().join(name),
        None,
        libc::MS_BIND,
        None,
    )?;
    let alias = root.regular(name)?;
    let meta = alias.metadata()?;
    // The coordinator retains the original descriptors until the worker exits,
    // so a substituted path cannot reuse either original inode in this interval.
    if !meta.is_file() || (meta.dev(), meta.ino()) != expected {
        return fail("bound worker file identity changed before transfer");
    }
    Ok(())
}

fn parse_identity(dev: &std::ffi::OsStr, ino: &std::ffi::OsStr) -> Result<(u64, u64)> {
    Ok((
        dev.to_str().ok_or("invalid device")?.parse()?,
        ino.to_str().ok_or("invalid inode")?.parse()?,
    ))
}

pub(super) fn run(args: &[std::ffi::OsString]) -> Result<()> {
    if args.len() != 13 || unsafe { libc::geteuid() } == 0 {
        return fail("invalid isolated copy worker invocation");
    }
    if fs::read_link("/proc/self/ns/user")?.as_os_str() == args[11]
        || fs::read_link("/proc/self/ns/mnt")?.as_os_str() == args[12]
    {
        return fail("private worker namespaces missing");
    }
    let root_path = Path::new(&args[6]);
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .ok_or("missing repository")?;
    if !root_path.starts_with(repo.join("target/file-manager-tests"))
        || root_path.canonicalize()? != root_path
        || root_path.file_name().and_then(|s| s.to_str()) != Some("worker-mount")
    {
        return fail("invalid private worker mount path");
    }
    let previous = Dir::open(root_path)?.id()?;
    mount_path(
        Some(Path::new("tmpfs")),
        root_path,
        Some("tmpfs"),
        libc::MS_NOSUID | libc::MS_NODEV | libc::MS_NOEXEC,
        Some("size=65536,mode=0700"),
    )?;
    let root = Dir::open(root_path)?;
    if root.id()?.mount == previous.mount {
        return fail("private worker mount was not established");
    }
    // Verify the newly mounted directory really is tmpfs before creating its aliases.
    let mut stats = std::mem::MaybeUninit::<libc::statfs>::uninit();
    // SAFETY: fstatfs fills the provided structure on success.
    checked(unsafe { libc::fstatfs(root.0.as_raw_fd(), stats.as_mut_ptr()) })?;
    if unsafe { stats.assume_init() }.f_type != libc::TMPFS_MAGIC {
        return fail("private worker mount is not tmpfs");
    }
    bind_file(
        &root,
        Path::new(&args[3]),
        "source",
        parse_identity(&args[7], &args[8])?,
    )?;
    mount_path(
        None,
        &root.proc_path().join("source"),
        None,
        libc::MS_BIND
            | libc::MS_REMOUNT
            | libc::MS_RDONLY
            | libc::MS_NOSUID
            | libc::MS_NODEV
            | libc::MS_NOEXEC,
        None,
    )?;
    let source = root.regular("source")?;
    let mut flags = std::mem::MaybeUninit::<libc::statvfs>::uninit();
    // SAFETY: valid descriptor and writable statvfs output.
    checked(unsafe { libc::fstatvfs(source.as_raw_fd(), flags.as_mut_ptr()) })?;
    if unsafe { flags.assume_init() }.f_flag & libc::ST_RDONLY == 0 {
        return fail("worker source alias is not read-only");
    }
    bind_file(
        &root,
        Path::new(&args[4]),
        "destination",
        parse_identity(&args[9], &args[10])?,
    )?;
    // The child inherits this stable directory descriptor. All regular-file aliases
    // are bind mountpoints, so rename/unlink cannot replace their target inodes.
    let fd = root.0.as_raw_fd();
    let flags = unsafe { libc::fcntl(fd, libc::F_GETFD) };
    checked(flags)?;
    checked(unsafe { libc::fcntl(fd, libc::F_SETFD, flags & !libc::FD_CLOEXEC) })?;
    let source = format!("/proc/self/fd/{fd}/source");
    let destination = format!("/proc/self/fd/{fd}/destination");
    let status = Command::new("/usr/bin/setpriv")
        .args([
            "--bounding-set=-all",
            "--inh-caps=-all",
            "--ambient-caps=-all",
            "--no-new-privs",
        ])
        .arg(&args[2])
        .args([
            "--inplace",
            "--times",
            "--perms",
            "--fsync",
            "--ignore-times",
            "--no-owner",
            "--no-group",
        ])
        .arg(&args[5])
        .arg("--")
        .arg(source)
        .arg(destination)
        .stdin(Stdio::null())
        .status()?;
    // Private namespace mounts disappear when its last process exits.
    if status.success() {
        Ok(())
    } else {
        fail(format!("isolated rsync failed: {status}"))
    }
}
