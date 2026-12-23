//! Copy-milestone engine. Only a harness-owned regular `src/f` to absent `dst/f`.
mod isolated_worker;
mod tree;

use serde::{Deserialize, Serialize};
use std::ffi::CString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, Read, Seek, SeekFrom, Write};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicI32, Ordering};

const STAGE: &str = ".fm-staging-copy-v1";
const RSYNC_HASH: &str = "245d32392d01cab0f3e1fc358c600660a7e7001f304281eb372f962a62c31b0e";
static EXIT_STATUS: AtomicI32 = AtomicI32::new(0);
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Debug)]
struct SourceChanged;

impl std::fmt::Display for SourceChanged {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("source identity, metadata or content changed")
    }
}

impl std::error::Error for SourceChanged {}

fn fail<T>(message: impl Into<String>) -> Result<T> {
    Err(message.into().into())
}
fn checked(value: libc::c_int) -> io::Result<()> {
    if value < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct Identity {
    dev: u64,
    ino: u64,
    mount: u64,
}
fn identity(file: &File) -> Result<Identity> {
    let meta = file.metadata()?;
    let info = fs::read_to_string(format!("/proc/self/fdinfo/{}", file.as_raw_fd()))?;
    let mount = info
        .lines()
        .find_map(|line| line.strip_prefix("mnt_id:\t"))
        .ok_or("missing mount identity")?
        .parse()?;
    Ok(Identity {
        dev: meta.dev(),
        ino: meta.ino(),
        mount,
    })
}

struct Dir(File);
impl Dir {
    fn open(path: &Path) -> Result<Self> {
        Ok(Self(
            OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC)
                .open(path)?,
        ))
    }
    fn open_entry(&self, name: &str, flags: i32, mode: u32) -> Result<File> {
        let name = CString::new(name)?;
        // SAFETY: valid descriptor and NUL-terminated, single-component name; owned fd on success.
        let fd = unsafe {
            libc::openat(
                self.0.as_raw_fd(),
                name.as_ptr(),
                flags | libc::O_NOFOLLOW | libc::O_CLOEXEC,
                mode,
            )
        };
        checked(fd)?;
        Ok(unsafe { File::from_raw_fd(fd) })
    }
    fn sub(&self, name: &str) -> Result<Dir> {
        Ok(Dir(self.open_entry(
            name,
            libc::O_RDONLY | libc::O_DIRECTORY,
            0,
        )?))
    }
    fn regular(&self, name: &str) -> Result<File> {
        self.open_entry(name, libc::O_RDONLY | libc::O_NONBLOCK, 0)
    }
    fn id(&self) -> Result<Identity> {
        identity(&self.0)
    }
    fn sync(&self) -> Result<()> {
        Ok(self.0.sync_all()?)
    }
    fn proc_path(&self) -> PathBuf {
        PathBuf::from(format!(
            "/proc/{}/fd/{}",
            std::process::id(),
            self.0.as_raw_fd()
        ))
    }
    fn names(&self) -> Result<Vec<String>> {
        fs::read_dir(self.proc_path())?
            .map(|entry| {
                entry?
                    .file_name()
                    .into_string()
                    .map_err(|_| "non-UTF8 staging name".into())
            })
            .collect()
    }
    fn exists(&self, name: &str) -> Result<bool> {
        let name = CString::new(name)?;
        let mut meta = std::mem::MaybeUninit::<libc::stat>::uninit();
        // SAFETY: stat buffer is writable; AT_SYMLINK_NOFOLLOW detects even dangling links.
        let status = unsafe {
            libc::fstatat(
                self.0.as_raw_fd(),
                name.as_ptr(),
                meta.as_mut_ptr(),
                libc::AT_SYMLINK_NOFOLLOW,
            )
        };
        if status == 0 {
            return Ok(true);
        }
        let error = io::Error::last_os_error();
        if error.kind() == io::ErrorKind::NotFound {
            Ok(false)
        } else {
            Err(error.into())
        }
    }
    fn mkdir(&self, name: &str) -> Result<()> {
        let name = CString::new(name)?;
        // SAFETY: valid dir fd and name, private mode.
        Ok(checked(unsafe {
            libc::mkdirat(self.0.as_raw_fd(), name.as_ptr(), 0o700)
        })?)
    }
    fn unlink(&self, name: &str, directory: bool) -> Result<()> {
        let name = CString::new(name)?;
        // SAFETY: operation-owned entry, dirfd anchored; no link traversal.
        Ok(checked(unsafe {
            libc::unlinkat(
                self.0.as_raw_fd(),
                name.as_ptr(),
                if directory { libc::AT_REMOVEDIR } else { 0 },
            )
        })?)
    }
    fn publish(&self, old: &str, dest: &Dir, new: &str) -> Result<()> {
        let (old, new) = (CString::new(old)?, CString::new(new)?);
        // SAFETY: anchored dirs and names; RENAME_NOREPLACE forbids overwriting.
        Ok(checked(unsafe {
            libc::renameat2(
                self.0.as_raw_fd(),
                old.as_ptr(),
                dest.0.as_raw_fd(),
                new.as_ptr(),
                libc::RENAME_NOREPLACE,
            )
        })?)
    }
}

fn hash_file(file: &File) -> Result<String> {
    let mut cloned = file.try_clone()?;
    cloned.seek(SeekFrom::Start(0))?;
    let output = Command::new("/usr/bin/sha256sum")
        .stdin(Stdio::from(cloned))
        .output()?;
    if !output.status.success() {
        return fail("sha256sum failed");
    }
    let digest = std::str::from_utf8(&output.stdout)?
        .split_whitespace()
        .next()
        .ok_or("missing hash")?;
    if digest.len() != 64 || !digest.bytes().all(|c| c.is_ascii_hexdigit()) {
        return fail("invalid hash");
    }
    Ok(digest.into())
}
fn hash_bytes(bytes: &[u8]) -> Result<String> {
    let mut child = Command::new("/usr/bin/sha256sum")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    child
        .stdin
        .take()
        .ok_or("missing hash pipe")?
        .write_all(bytes)?;
    let output = child.wait_with_output()?;
    if !output.status.success() {
        return fail("journal checksum failed");
    }
    Ok(std::str::from_utf8(&output.stdout)?
        .split_whitespace()
        .next()
        .ok_or("missing checksum")?
        .into())
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Stamp {
    id: Identity,
    mode: u32,
    uid: u32,
    gid: u32,
    len: u64,
    mtime: i64,
    mtime_ns: i64,
    ctime: i64,
    ctime_ns: i64,
}
fn stamp(file: &File) -> Result<Stamp> {
    let m = file.metadata()?;
    Ok(Stamp {
        id: identity(file)?,
        mode: m.mode() & 0o7777,
        uid: m.uid(),
        gid: m.gid(),
        len: m.len(),
        mtime: m.mtime(),
        mtime_ns: m.mtime_nsec(),
        ctime: m.ctime(),
        ctime_ns: m.ctime_nsec(),
    })
}
fn regular_supported(file: &File) -> Result<bool> {
    let meta = file.metadata()?;
    // SAFETY: null list and zero length query only; no mutation.
    let xattrs = unsafe { libc::flistxattr(file.as_raw_fd(), std::ptr::null_mut(), 0) };
    if xattrs < 0 {
        return Err(io::Error::last_os_error().into());
    }
    let mut list = vec![0_u8; xattrs as usize];
    if !list.is_empty() {
        // SAFETY: buffer has the requested capacity; a concurrent growth returns ERANGE.
        let read =
            unsafe { libc::flistxattr(file.as_raw_fd(), list.as_mut_ptr().cast(), list.len()) };
        if read < 0 {
            return Err(io::Error::last_os_error().into());
        }
        list.truncate(read as usize);
    }
    // Btrfs may expose inherited compression as a filesystem-specific property.
    // It describes storage allocation, not the user metadata preserved by this profile.
    let attributes_supported = list
        .split(|byte| *byte == 0)
        .all(|name| name.is_empty() || name == b"btrfs.compression");
    Ok(meta.is_file()
        && meta.nlink() == 1
        && meta.uid() == unsafe { libc::geteuid() }
        && matches!(meta.mode() & 0o7777, 0o600 | 0o644)
        && attributes_supported)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Request {
    fixture: PathBuf,
    fixture_identity: Identity,
    source_dir: Identity,
    dest_dir: Identity,
    rsync: PathBuf,
    expected_sha256: String,
    expected_size: u64,
    allow_external: bool,
    no_replace_supported: bool,
    #[serde(default)]
    tree: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Record {
    sequence: u64,
    request_digest: String,
    state: String,
    source: Stamp,
    stage: Option<Identity>,
    staged_file: Option<Stamp>,
    worker: Option<Worker>,
    verdict: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Worker {
    pid: u32,
    start: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    boot_id: Option<String>,
}
#[derive(Serialize, Deserialize)]
struct Envelope {
    record: Record,
    sha256: String,
}
struct Journal {
    dir: Dir,
    record: Record,
}
impl Record {
    fn validate_copy_history(&self, previous: Option<&Record>) -> Result<()> {
        let earlier = previous.map_or("None", |record| record.state.as_str());
        let legal = match earlier {
            "None" => self.state == "ReserveIntent",
            "ReserveIntent" => matches!(
                self.state.as_str(),
                "StageOwned" | "RecoveryCleanupIntent" | "RecoveryRequired"
            ),
            "StageOwned" => matches!(
                self.state.as_str(),
                "WorkerRegistered" | "RecoveryCleanupIntent" | "RecoveryRequired"
            ),
            "WorkerRegistered" => matches!(
                self.state.as_str(),
                "Staged" | "RecoveryCleanupIntent" | "RecoveryRequired"
            ),
            "Staged" => matches!(
                self.state.as_str(),
                "Verified" | "RecoveryCleanupIntent" | "RecoveryRequired"
            ),
            "Verified" => matches!(
                self.state.as_str(),
                "StagingSynced" | "RecoveryCleanupIntent" | "RecoveryRequired"
            ),
            "StagingSynced" => matches!(
                self.state.as_str(),
                "Published" | "RecoveryCleanupIntent" | "RecoveryRequired"
            ),
            "Published" => matches!(
                self.state.as_str(),
                "Published" | "DestinationDurable" | "RecoveryRequired"
            ),
            "DestinationDurable" => self.state == "CleanupIntent",
            "CleanupIntent" => self.state == "Finalized",
            "RecoveryCleanupIntent" => {
                matches!(self.state.as_str(), "Finalized" | "RecoveryRequired")
                    || (self.state == "RecoveryCleanupIntent"
                        && previous.is_some_and(|record| record.reason.is_none())
                        && self.reason.is_none())
            }
            "RecoveryRequired" => {
                previous.and_then(|record| record.reason.as_deref()) == Some("DestinationSync")
                    && self.state == "Published"
            }
            _ => false,
        };
        if !legal {
            return fail(format!(
                "illegal journal transition {earlier} -> {}",
                self.state
            ));
        }
        if previous.is_some_and(|old| {
            old.source != self.source || old.request_digest != self.request_digest
        }) {
            return fail("changed journal source or request binding");
        }
        fn binding<T: Eq>(
            old: Option<&T>,
            new: Option<&T>,
            introduce: bool,
            required: bool,
        ) -> bool {
            match old {
                Some(value) => new == Some(value),
                None => {
                    if required {
                        new.is_some()
                    } else {
                        introduce || new.is_none()
                    }
                }
            }
        }
        if !binding(
            previous.and_then(|r| r.stage.as_ref()),
            self.stage.as_ref(),
            self.state == "StageOwned",
            self.state == "StageOwned",
        ) || !binding(
            previous.and_then(|r| r.worker.as_ref()),
            self.worker.as_ref(),
            self.state == "WorkerRegistered",
            self.state == "WorkerRegistered",
        ) || !binding(
            previous.and_then(|r| r.staged_file.as_ref()),
            self.staged_file.as_ref(),
            matches!(self.state.as_str(), "Verified" | "RecoveryRequired"),
            self.state == "Verified",
        ) {
            return fail("invalid journal object or worker binding");
        }
        let verdict = self.verdict.as_deref();
        let reason = self.reason.as_deref();
        let labels_valid = match self.state.as_str() {
            "Finalized" => {
                reason.is_none()
                    && if earlier == "CleanupIntent" {
                        verdict == Some("Copied")
                    } else {
                        matches!(
                            verdict,
                            Some("FailedBeforeCommit" | "CancelledBeforeCommit" | "Conflict")
                        ) && previous
                            .and_then(|record| record.reason.as_deref())
                            .is_none_or(|intended| verdict == Some(intended))
                    }
            }
            // Historical completed journals can lack a disposition. An unfinished
            // legacy intent is refused during recovery rather than guessed.
            "RecoveryCleanupIntent" => {
                verdict.is_none()
                    && matches!(
                        reason,
                        None | Some("FailedBeforeCommit" | "CancelledBeforeCommit" | "Conflict")
                    )
            }
            "StagingSynced" => verdict.is_none() && reason == Some("PublishIntent"),
            "RecoveryRequired" => {
                verdict == Some("RecoveryRequired") && reason.is_some_and(|r| !r.is_empty())
            }
            _ => verdict.is_none() && reason.is_none(),
        };
        if !labels_valid
            || (matches!(
                self.state.as_str(),
                "StagingSynced" | "Published" | "DestinationDurable" | "CleanupIntent"
            ) && self.staged_file.is_none())
        {
            return fail("invalid journal state evidence or verdict");
        }
        Ok(())
    }
}
impl Journal {
    fn save(&mut self, state: &str, verdict: Option<&str>) -> Result<()> {
        self.save_reason(state, verdict, None)
    }
    fn save_reason(
        &mut self,
        state: &str,
        verdict: Option<&str>,
        reason: Option<&str>,
    ) -> Result<()> {
        let mut next = self.record.clone();
        next.sequence += 1;
        next.state = state.into();
        next.verdict = verdict.map(str::to_string);
        next.reason = reason.map(str::to_string);
        let checksum = hash_bytes(&serde_json::to_vec(&next)?)?;
        let envelope = Envelope {
            record: next.clone(),
            sha256: checksum,
        };
        let pending = format!("pending-{}-{}", std::process::id(), next.sequence);
        let final_name = format!("record-{:08}.json", next.sequence);
        let mut file = self.dir.open_entry(
            &pending,
            libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL,
            0o600,
        )?;
        serde_json::to_writer(&mut file, &envelope)?;
        file.write_all(b"\n")?;
        file.sync_all()?;
        self.dir.publish(&pending, &self.dir, &final_name)?;
        self.dir.sync()?;
        self.record = next;
        Ok(())
    }
    fn load(dir: Dir, request_digest: &str, copy_history: bool) -> Result<Option<Self>> {
        let mut names: Vec<_> = dir
            .names()?
            .into_iter()
            .filter(|n| n.starts_with("record-"))
            .collect();
        names.sort();
        let mut last = None;
        for (index, name) in names.iter().enumerate() {
            let envelope: Envelope = serde_json::from_reader(dir.regular(name)?)?;
            if envelope.record.sequence != index as u64 + 1
                || *name != format!("record-{:08}.json", envelope.record.sequence)
                || envelope.sha256 != hash_bytes(&serde_json::to_vec(&envelope.record)?)?
                || envelope.record.request_digest != request_digest
            {
                return fail("journal corrupt or incomplete");
            }
            if copy_history {
                envelope.record.validate_copy_history(last.as_ref())?;
            }
            last = Some(envelope.record);
        }
        Ok(last.map(|record| Self { dir, record }))
    }
}
fn boot_id() -> Result<String> {
    let id = fs::read_to_string("/proc/sys/kernel/random/boot_id")?;
    let id = id.trim();
    if id.is_empty() {
        return fail("missing kernel boot identity");
    }
    Ok(id.to_owned())
}
fn proc_start(pid: u32) -> Result<u64> {
    let value = fs::read_to_string(format!("/proc/{pid}/stat"))?;
    Ok(value
        .rsplit_once(") ")
        .ok_or("invalid proc stat")?
        .1
        .split_whitespace()
        .nth(19)
        .ok_or("missing process start")?
        .parse()?)
}
fn group_alive(worker: &Worker) -> bool {
    // SAFETY: signal zero only tests process group existence.
    let status = unsafe { libc::kill(-(worker.pid as i32), 0) };
    status == 0 || io::Error::last_os_error().raw_os_error() != Some(libc::ESRCH)
}

struct Context {
    request: Request,
    request_digest: String,
    root: Dir,
    src: Dir,
    dst: Dir,
    journal_path: PathBuf,
    _lock: File,
    barrier: Option<String>,
}
impl Context {
    fn open(journal_path: PathBuf, barrier: Option<String>) -> Result<Self> {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .ok_or("missing file manager source directory")?
            .parent()
            .ok_or("missing repository source directory")?;
        let journal_path = journal_path.canonicalize()?;
        if !journal_path.starts_with(repo.join("target/file-manager-tests")) {
            return fail("journal outside repository test area");
        }
        let journal = Dir::open(&journal_path)?;
        let mut request_bytes = Vec::new();
        journal
            .regular("request.json")?
            .read_to_end(&mut request_bytes)?;
        let request_digest = hash_bytes(&request_bytes)?;
        let request: Request = serde_json::from_slice(&request_bytes)?;
        let expected_fixture = request.fixture.canonicalize()?;
        if expected_fixture != request.fixture
            || (!request.allow_external
                && !expected_fixture.starts_with(repo.join("target/file-manager-tests")))
            || !expected_fixture
                .file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with("case-"))
        {
            return fail("fixture outside authorized test area");
        }
        let root = Dir::open(&request.fixture)?;
        let src = root.sub("src")?;
        let dst = root.sub("dst")?;
        if root.id()? != request.fixture_identity
            || src.id()? != request.source_dir
            || dst.id()? != request.dest_dir
        {
            return fail("fixture identity changed");
        }
        let root_mode = root.0.metadata()?.mode() & 0o777;
        if root_mode != 0o700
            || src.0.metadata()?.mode() & 0o777 != 0o700
            || dst.0.metadata()?.mode() & 0o777 != 0o700
        {
            return fail("fixture directories must be private");
        }
        // A run-wide stable lock prevents competing coordinators/recovery in this run.
        let run = Dir::open(journal_path.parent().ok_or("journal missing run root")?)?;
        let lock = run.open_entry("engine.lock", libc::O_RDWR | libc::O_CREAT, 0o600)?;
        // SAFETY: lock owns descriptor until Context is dropped.
        checked(unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) })?;
        Ok(Self {
            request,
            request_digest,
            root,
            src,
            dst,
            journal_path,
            _lock: lock,
            barrier,
        })
    }
    fn check_root(&self) -> Result<()> {
        let root = Dir::open(&self.request.fixture)?;
        if root.id()? != self.root.id()?
            || root.sub("src")?.id()? != self.src.id()?
            || root.sub("dst")?.id()? != self.dst.id()?
        {
            return fail("fixture mount or path identity changed");
        }
        Ok(())
    }
    fn point(&self, name: &str) -> Result<bool> {
        if self
            .barrier
            .as_deref()
            .is_some_and(|barriers| barriers.split(',').any(|barrier| barrier == name))
        {
            println!("{}", serde_json::json!({"barrier":name}));
            io::stdout().flush()?;
            let mut line = String::new();
            if io::stdin().lock().read_line(&mut line)? == 0 {
                return fail("test barrier supervisor disconnected");
            }
            if line.trim() == "cancel" {
                return Ok(true);
            }
            if line.trim() != "continue" {
                return fail("test barrier interrupted");
            }
        }
        Ok(false)
    }
    fn original(&self, expected: &Stamp) -> Result<()> {
        let file = self.src.regular("f")?;
        if stamp(&file)? != *expected
            || hash_file(&file)? != self.request.expected_sha256
            || stamp(&file)? != *expected
        {
            return Err(Box::new(SourceChanged));
        }
        Ok(())
    }
    fn staged_matches(&self, file: &File, source: &Stamp) -> Result<Stamp> {
        let before = stamp(file)?;
        if !regular_supported(file)?
            || before.mode != source.mode
            || before.len != source.len
            || before.mtime != source.mtime
            || before.mtime_ns != source.mtime_ns
            || before.gid != self.dst.0.metadata()?.gid()
            || hash_file(file)? != self.request.expected_sha256
            || stamp(file)? != before
        {
            return fail("staged/published file verification failed");
        }
        Ok(before)
    }
}
fn result(verdict: &str, state: &str, detail: &str) {
    println!(
        "{}",
        serde_json::json!({"verdict":verdict,"journal_state":state,"detail":detail})
    );
    EXIT_STATUS.store(if verdict == "Copied" { 0 } else { 1 }, Ordering::Relaxed);
}

fn recovery_required(journal: &mut Journal, reason: &str, detail: &str) -> Result<()> {
    journal.save_reason("RecoveryRequired", Some("RecoveryRequired"), Some(reason))?;
    result("RecoveryRequired", "RecoveryRequired", detail);
    Ok(())
}

fn source_recovery_required(
    ctx: &Context,
    journal: &mut Journal,
    error: &(dyn std::error::Error + 'static),
) -> Result<()> {
    let reason = match ctx.src.exists("f") {
        Ok(false) => "SourceMissing",
        Ok(true) if error.is::<SourceChanged>() => "SourceChanged",
        Ok(true) => "SourceCheckFailed",
        Err(_) => "SourceCheckFailed",
    };
    recovery_required(
        journal,
        reason,
        &format!("source unavailable or changed: {error}"),
    )
}

fn clean_stage(ctx: &Context, journal: &Journal) -> Result<()> {
    ctx.check_root()?;
    if !ctx.dst.exists(STAGE)? {
        return ctx.dst.sync();
    }
    let stage = ctx.dst.sub(STAGE)?;
    if Some(stage.id()?) != journal.record.stage {
        return fail("unproven staging ownership");
    }
    let mut entries = Vec::new();
    for name in stage.names()? {
        if name != "f" || journal.record.state == "CleanupIntent" {
            return fail("unexpected staging entry");
        }
        let expected = journal
            .record
            .staged_file
            .as_ref()
            .ok_or("staging entry has no verified object binding")?;
        let file = stage.regular(&name)?;
        let meta = file.metadata()?;
        if !meta.is_file() || meta.nlink() != 1 || meta.uid() != unsafe { libc::geteuid() } {
            return fail("unexpected staged object");
        }
        let observed = stamp(&file)?;
        if observed != *expected {
            return fail("unexpected verified stage entry");
        }
        entries.push((name, observed));
    }
    if !entries.is_empty() {
        ctx.point("after_cleanup_inventory_before_unlink")?;
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    for index in 0..entries.len() {
        ctx.check_root()?;
        ctx.original(&journal.record.source)?;
        if ctx.dst.sub(STAGE)?.id()? != stage.id()? {
            return fail("staging identity changed before cleanup");
        }
        let remaining = &entries[index..];
        let mut names = stage.names()?;
        names.sort();
        if names
            .iter()
            .map(String::as_str)
            .ne(remaining.iter().map(|(name, _)| name.as_str()))
        {
            return fail("staging inventory changed before cleanup");
        }
        for (name, observed) in remaining {
            if stamp(&stage.regular(name)?)? != *observed {
                return fail("staging entry changed before cleanup");
            }
        }
        stage.unlink(&remaining[0].0, false)?;
    }
    if journal.record.state == "RecoveryCleanupIntent" && !entries.is_empty() {
        ctx.point("after_recovery_stage_unlink_before_rmdir")?;
    }
    stage.sync()?;
    if ctx.dst.sub(STAGE)?.id()? != stage.id()? || !stage.names()?.is_empty() {
        return fail("staging identity or inventory changed before directory removal");
    }
    ctx.dst.unlink(STAGE, true)?;
    if journal.record.state == "CleanupIntent" {
        ctx.point("after_rmdir_before_parent_sync_and_final_record")?;
    }
    ctx.dst.sync()?;
    Ok(())
}
fn finalize_failure(ctx: &Context, journal: &mut Journal, verdict: &str) -> Result<()> {
    if journal.record.worker.as_ref().is_some_and(group_alive) {
        return fail("worker group still alive");
    }
    if ctx.dst.exists(STAGE)? && !ctx.dst.sub(STAGE)?.names()?.is_empty() {
        if journal.record.worker.is_none() {
            return recovery_required(
                journal,
                "StageOwnership",
                "unexpected entries before transfer",
            );
        }
        if let Err(error) = ctx.original(&journal.record.source) {
            return source_recovery_required(ctx, journal, error.as_ref());
        }
    }
    if journal.record.state == "RecoveryCleanupIntent" {
        if journal.record.reason.as_deref() != Some(verdict) {
            return fail("cleanup disposition is missing or changed");
        }
    } else {
        journal.save_reason("RecoveryCleanupIntent", None, Some(verdict))?;
    }
    ctx.point("recovery_after_cleanup_intent_before_rmdir")?;
    if let Err(error) = clean_stage(ctx, journal) {
        return recovery_required(journal, "StageOwnership", &error.to_string());
    }
    ctx.point("recovery_after_rmdir_before_final_record")?;
    journal.save("Finalized", Some(verdict))?;
    result(verdict, "Finalized", "pre-publication operation ended");
    Ok(())
}
fn copied_receipt(ctx: &Context, journal: &Journal) -> Result<()> {
    let expected = journal
        .record
        .staged_file
        .as_ref()
        .ok_or("committed copy missing identity")?;
    let observation = (|| -> Result<&str> {
        ctx.check_root()?;
        if !ctx.dst.exists("f")? {
            return Ok("Missing");
        }
        let file = ctx.dst.regular("f")?;
        if identity(&file)? != expected.id {
            return Ok("Replaced");
        }
        if ctx.staged_matches(&file, &journal.record.source).is_err() {
            return Ok("Changed");
        }
        if identity(&ctx.dst.regular("f")?)? != expected.id {
            return Ok("Replaced");
        }
        Ok("Verified")
    })()
    .unwrap_or("Unavailable");
    let observed_at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_millis();
    println!(
        "{}",
        serde_json::json!({
            "verdict": "Copied", "journal_state": "Finalized", "detail": "existing durable copy receipt",
            "committed_identity": expected.id, "destination_observation": observation,
            "destination_observed_at_unix_ms": observed_at
        })
    );
    EXIT_STATUS.store(0, Ordering::Relaxed);
    Ok(())
}

fn finish_published(ctx: &Context, journal: &mut Journal) -> Result<()> {
    ctx.check_root()?;
    let already_durable = matches!(
        journal.record.state.as_str(),
        "DestinationDurable" | "CleanupIntent"
    );
    let stage = if ctx.dst.exists(STAGE)? {
        let stage = ctx.dst.sub(STAGE)?;
        if Some(stage.id()?) != journal.record.stage || !stage.names()?.is_empty() {
            return fail("publishing stage is not owned and empty");
        }
        Some(stage)
    } else {
        None
    };
    if !already_durable {
        let stage = stage
            .as_ref()
            .ok_or("published stage missing before durable cleanup")?;
        let file = ctx.dst.regular("f")?;
        let expected = journal
            .record
            .staged_file
            .as_ref()
            .ok_or("publication has no staged identity")?;
        let actual = ctx.staged_matches(&file, &journal.record.source)?;
        if actual.id != expected.id {
            return fail("destination is not the verified staged file");
        }
        journal.save("Published", None)?;
        ctx.point("after_published_record_before_parent_sync")?;
        ctx.point("recovery_after_published_record_before_parent_sync")?;
        if let Err(error) = file
            .sync_all()
            .map_err(Into::into)
            .and_then(|_| stage.sync())
            .and_then(|_| ctx.dst.sync())
        {
            return recovery_required(journal, "DestinationSync", &error.to_string());
        }
        ctx.point("after_parent_sync_before_durable_record")?;
        let current = ctx
            .dst
            .regular("f")
            .and_then(|current| ctx.staged_matches(&current, &journal.record.source));
        if !matches!(current, Ok(ref stamp) if stamp.id == actual.id && *stamp == actual) {
            return recovery_required(
                journal,
                "DestinationChanged",
                "published destination changed before durable commit",
            );
        }
        journal.save("DestinationDurable", None)?;
    }
    if journal.record.state == "DestinationDurable" {
        ctx.point("after_durable_record_before_cleanup_intent")?;
        journal.save("CleanupIntent", None)?;
    }
    ctx.point("after_cleanup_intent_before_rmdir")?;
    clean_stage(ctx, journal)?;
    ctx.dst.sync()?;
    journal.save("Finalized", Some("Copied"))?;
    ctx.point("after_final_record_before_result_delivery")?;
    copied_receipt(ctx, journal)
}

fn spawn_worker(ctx: &Context, journal: &mut Journal, source: &File, output: &File) -> Result<()> {
    let source_id = identity(source)?;
    let output_id = identity(output)?;
    journal.dir.mkdir("worker-mount")?;
    spawn_transfer(
        ctx,
        journal,
        ctx.request.fixture.join("src/f"),
        ctx.request.fixture.join("dst").join(STAGE).join("f"),
        &format!("--chmod=F{:o}", journal.record.source.mode),
        Some((source_id, output_id)),
    )
}

fn spawn_transfer(
    ctx: &Context,
    journal: &mut Journal,
    source: PathBuf,
    destination: PathBuf,
    option: &str,
    isolated: Option<(Identity, Identity)>,
) -> Result<()> {
    let rsync = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW)
        .open(&ctx.request.rsync)?;
    if hash_file(&rsync)? != RSYNC_HASH {
        return fail("unqualified rsync executable");
    }
    let parent = std::process::id();
    let mut command = Command::new(std::env::current_exe()?);
    command
        .arg(if isolated.is_some() {
            "copy-worker"
        } else {
            "worker"
        })
        .arg(&ctx.request.rsync)
        .arg(source)
        .arg(destination)
        .arg(option)
        .arg(parent.to_string())
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .process_group(0);
    if let Some((source, output)) = isolated {
        command.arg(ctx.journal_path.join("worker-mount")).args([
            source.dev.to_string(),
            source.ino.to_string(),
            output.dev.to_string(),
            output.ino.to_string(),
        ]);
    }
    // SAFETY: only async-signal-safe syscalls in child; gate prevents rsync before registration.
    unsafe {
        command.pre_exec(move || {
            checked(libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM, 0, 0, 0))?;
            if libc::getppid() as u32 != parent {
                return Err(io::Error::other("coordinator already exited"));
            }
            Ok(())
        });
    }
    let mut child = command.spawn()?;
    let outcome = (|| -> Result<()> {
        ctx.point("after_worker_spawn_before_durable_registration")?;
        journal.record.worker = Some(Worker {
            pid: child.id(),
            start: proc_start(child.id())?,
            boot_id: Some(boot_id()?),
        });
        journal.save("WorkerRegistered", None)?;
        ctx.point("after_registration_before_gate_release")?;
        if let Some((source, output)) = isolated {
            ctx.check_root()?;
            let stage = ctx.dst.sub(STAGE)?;
            if Some(stage.id()?) != journal.record.stage
                || stage.names()? != ["f"]
                || identity(&stage.regular("f")?)? != output
                || identity(&ctx.src.regular("f")?)? != source
            {
                return fail("file or staging binding changed before worker gate release");
            }
        }
        child
            .stdin
            .take()
            .ok_or("worker gate missing")?
            .write_all(b"G")?;
        let status = child.wait()?;
        if !status.success() {
            return fail(format!("rsync failed: {status}"));
        }
        if journal.record.worker.as_ref().is_some_and(group_alive) {
            return fail("worker descendants remain");
        }
        Ok(())
    })();
    if outcome.is_err() {
        // SAFETY: group belongs to child spawned above, before it can be reused; terminate before wait.
        if child.try_wait()?.is_none() {
            unsafe {
                libc::kill(-(child.id() as i32), libc::SIGKILL);
            }
            let _ = child.wait();
        }
    }
    outcome
}
fn copy(ctx: &Context) -> Result<()> {
    ctx.check_root()?;
    let journal_dir = Dir::open(&ctx.journal_path)?;
    if let Some(journal) = Journal::load(Dir::open(&ctx.journal_path)?, &ctx.request_digest, true)?
    {
        if journal.record.state == "Finalized" {
            return recover_existing(ctx, journal);
        }
        return fail("job already exists; recover instead");
    }
    if !ctx.request.no_replace_supported {
        result("Unsupported", "None", "no-replace capability not qualified");
        return Ok(());
    }
    if ctx.dst.exists("f")? {
        result("Conflict", "None", "destination exists");
        return Ok(());
    }
    if ctx.dst.exists(STAGE)? {
        return fail("unowned stage already exists");
    }
    let source = ctx.src.regular("f")?;
    if !regular_supported(&source)? {
        result("Unsupported", "None", "source outside regular-file profile");
        return Ok(());
    }
    let source_stamp = stamp(&source)?;
    ctx.original(&source_stamp)?;
    if source_stamp.len != ctx.request.expected_size {
        return fail("source size differs from manifest");
    }
    let mut journal = Journal {
        dir: journal_dir,
        record: Record {
            sequence: 0,
            request_digest: ctx.request_digest.clone(),
            state: "None".into(),
            source: source_stamp,
            stage: None,
            staged_file: None,
            worker: None,
            verdict: None,
            reason: None,
        },
    };
    ctx.point("before_durable_reserve_intent")?;
    journal.save("ReserveIntent", None)?;
    ctx.point("after_durable_reserve_intent_before_mkdir")?;
    ctx.dst.mkdir(STAGE)?;
    ctx.dst.sync()?;
    ctx.point("after_mkdir_before_stage_identity_record")?;
    let stage = ctx.dst.sub(STAGE)?;
    journal.record.stage = Some(stage.id()?);
    journal.save("StageOwned", None)?;
    if ctx.point("after_stage_identity_record_before_spawn")? {
        return finalize_failure(ctx, &mut journal, "CancelledBeforeCommit");
    }
    if !matches!(ctx.src.regular("f").and_then(|current| stamp(&current)), Ok(current) if current == journal.record.source)
    {
        return finalize_failure(ctx, &mut journal, "FailedBeforeCommit");
    }
    let file = stage.open_entry("f", libc::O_RDWR | libc::O_CREAT | libc::O_EXCL, 0o600)?;
    let output_id = identity(&file)?;
    stage.sync()?;
    let worker_result = spawn_worker(ctx, &mut journal, &source, &file);
    ctx.point("after_worker_exit_before_cleanup")?;
    if let Err(error) = worker_result {
        eprintln!("{error}");
        return finalize_failure(ctx, &mut journal, "FailedBeforeCommit");
    }
    ctx.point("worker_success_before_staged_record")?;
    journal.save("Staged", None)?;
    ctx.point("after_staged_record_before_verification")?;
    if stage.names()? != ["f"]
        || !matches!(stage.regular("f").and_then(|current| identity(&current)), Ok(current) if current == output_id)
    {
        return recovery_required(
            &mut journal,
            "StageOwnership",
            "reserved staging file changed during isolated transfer",
        );
    }
    let verified = ctx.staged_matches(&file, &journal.record.source)?;
    journal.record.staged_file = Some(verified);
    if let Err(error) = ctx.original(&journal.record.source) {
        return source_recovery_required(ctx, &mut journal, error.as_ref());
    }
    journal.save("Verified", None)?;
    ctx.point("after_verification_record_before_sync")?;
    file.sync_all()?;
    stage.sync()?;
    ctx.dst.sync()?;
    journal.save_reason("StagingSynced", None, Some("PublishIntent"))?;
    if ctx.point("after_sync_and_publish_intent_before_rename")? {
        return finalize_failure(ctx, &mut journal, "CancelledBeforeCommit");
    }
    ctx.check_root()?;
    if let Err(error) = ctx.original(&journal.record.source) {
        return source_recovery_required(ctx, &mut journal, error.as_ref());
    }
    let staged_identity = journal
        .record
        .staged_file
        .as_ref()
        .ok_or("missing verified staged identity")?;
    if stamp(&file)? != *staged_identity
        || identity(&stage.regular("f")?)? != identity(&file)?
        || ctx.dst.sub(STAGE)?.id()? != stage.id()?
    {
        return fail("staged identity changed");
    }
    if let Err(error) = stage.publish("f", &ctx.dst, "f") {
        eprintln!("publication failed: {error}");
        let verdict = if ctx.dst.exists("f")? {
            "Conflict"
        } else {
            "FailedBeforeCommit"
        };
        return finalize_failure(ctx, &mut journal, verdict);
    }
    if ctx.point("after_rename_before_published_record")? {
        eprintln!("cancellation after publication; completing durability checks");
    }
    finish_published(ctx, &mut journal)
}
fn recover(ctx: &Context) -> Result<()> {
    ctx.check_root()?;
    let Some(journal) = Journal::load(Dir::open(&ctx.journal_path)?, &ctx.request_digest, true)?
    else {
        if ctx.dst.exists(STAGE)? || ctx.dst.exists("f")? {
            return fail("no journal for existing output or stage");
        }
        result("FailedBeforeCommit", "None", "no durable intent");
        return Ok(());
    };
    recover_existing(ctx, journal)
}

fn recover_existing(ctx: &Context, mut journal: Journal) -> Result<()> {
    if journal.record.request_digest != ctx.request_digest {
        return fail("request changed since durable reservation");
    }
    if let Some(worker) = &journal.record.worker {
        if worker.boot_id.as_deref() != Some(boot_id()?.as_str()) {
            return fail("worker boot identity unavailable or changed; recovery stopped");
        }
        if group_alive(worker) {
            return fail(format!(
                "worker group {} start {} still active; recovery stopped",
                worker.pid, worker.start
            ));
        }
    }
    if journal.record.state == "Finalized" {
        if journal.record.verdict.as_deref() == Some("Copied") {
            return copied_receipt(ctx, &journal);
        }
        result(
            journal
                .record
                .verdict
                .as_deref()
                .ok_or("missing terminal verdict")?,
            "Finalized",
            "existing terminal record",
        );
        return Ok(());
    }
    if ctx.dst.exists(STAGE)? && journal.record.stage.is_none() {
        if journal.record.state != "RecoveryRequired" {
            return recovery_required(
                &mut journal,
                "UnprovenStageIdentity",
                "unproven staging identity; retained for review",
            );
        }
        result(
            "RecoveryRequired",
            "RecoveryRequired",
            "unproven staging identity; retained for review",
        );
        return Ok(());
    }
    let may_publish = matches!(
        journal.record.state.as_str(),
        "StagingSynced" | "Published" | "DestinationDurable" | "CleanupIntent"
    ) || (journal.record.state == "RecoveryRequired"
        && journal.record.reason.as_deref() == Some("DestinationSync"));
    if matches!(
        journal.record.state.as_str(),
        "DestinationDurable" | "CleanupIntent"
    ) || (ctx.dst.exists("f")? && may_publish)
    {
        return finish_published(ctx, &mut journal);
    }
    if matches!(
        journal.record.state.as_str(),
        "Published" | "DestinationDurable" | "CleanupIntent"
    ) {
        return fail("journal says published but destination missing");
    }
    if journal.record.state == "RecoveryRequired" {
        result(
            "RecoveryRequired",
            "RecoveryRequired",
            "unresolved journal recovery reason; retained for review",
        );
        return Ok(());
    }
    let verdict = if journal.record.state == "RecoveryCleanupIntent" {
        journal
            .record
            .reason
            .clone()
            .ok_or("legacy cleanup intent has no original disposition")?
    } else {
        "FailedBeforeCommit".into()
    };
    ctx.original(&journal.record.source)?;
    if ctx.dst.exists("f")? && verdict != "Conflict" {
        return fail("unexpected external destination during recovery");
    }
    finalize_failure(ctx, &mut journal, &verdict)
}

extern "C" fn stop_worker_group(_: libc::c_int) {
    // SAFETY: kill is async-signal-safe. Only the dedicated worker-group leader installs this handler.
    unsafe {
        libc::kill(0, libc::SIGKILL);
    }
}

fn worker(args: &[std::ffi::OsString]) -> Result<()> {
    let isolated = args[1] == "copy-worker";
    if args.len() != if isolated { 12 } else { 7 } {
        return fail("invalid worker invocation");
    }
    let parent: u32 = args[6].to_str().ok_or("invalid parent PID")?.parse()?;
    // SAFETY: inspect this process group and parent; never install the group-kill handler in an inherited group.
    if unsafe { libc::getpgrp() } != std::process::id() as i32
        || unsafe { libc::getppid() } as u32 != parent
    {
        return fail("worker is not in its own registered group");
    }
    // SAFETY: install an async-signal-safe handler before starting rsync. Parent death during setup prevents launch.
    unsafe {
        let mut action: libc::sigaction = std::mem::zeroed();
        action.sa_sigaction = stop_worker_group as *const () as usize;
        checked(libc::sigemptyset(&mut action.sa_mask))?;
        checked(libc::sigaction(
            libc::SIGTERM,
            &action,
            std::ptr::null_mut(),
        ))?;
        checked(libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM, 0, 0, 0))?;
        if libc::getppid() as u32 != parent {
            return fail("worker parent exited before gate");
        }
    }
    let mut gate = [0];
    io::stdin().read_exact(&mut gate)?;
    if gate != *b"G" {
        return fail("worker start gate rejected");
    }
    if std::env::var_os("FM_TEST_WORKER_WAIT").is_some() {
        eprintln!("FM_WORKER_WAIT pid={}", std::process::id());
        // Test-only gate: parent death invokes the dedicated group termination handler.
        loop {
            unsafe {
                libc::pause();
            }
        }
    }
    let wrapper = std::process::id();
    let mut transfer = if isolated {
        let mut command = Command::new("/usr/bin/unshare");
        command
            .args([
                "--user",
                "--map-current-user",
                "--keep-caps",
                "--mount",
                "--propagation",
                "private",
            ])
            .arg(std::env::current_exe()?)
            .arg("isolated-worker")
            .args(&args[2..6])
            .args(&args[7..])
            .arg(fs::read_link("/proc/self/ns/user")?)
            .arg(fs::read_link("/proc/self/ns/mnt")?);
        command
    } else {
        let mut command = Command::new(Path::new(&args[2]));
        command
            .args([
                "--times",
                "--perms",
                "--fsync",
                "--ignore-times",
                "--no-owner",
                "--no-group",
            ])
            .arg(&args[5])
            .arg("--")
            .arg(&args[3])
            .arg(&args[4]);
        command
    };
    transfer.stdin(Stdio::null());
    // SAFETY: child setup uses only syscalls; rsync inherits the dedicated process group.
    unsafe {
        transfer.pre_exec(move || {
            checked(libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL, 0, 0, 0))?;
            if libc::getppid() as u32 != wrapper {
                return Err(io::Error::other("worker wrapper exited"));
            }
            Ok(())
        });
    }
    let status = transfer.status()?;
    std::process::exit(
        status
            .code()
            .unwrap_or_else(|| 128 + status.signal().unwrap_or(1)),
    );
}

fn main_inner() -> Result<()> {
    let args: Vec<_> = std::env::args_os().collect();
    let operation = args
        .get(1)
        .and_then(|s| s.to_str())
        .ok_or("usage: file-manager-copy copy|recover JOURNAL [BARRIER]")?;
    if matches!(operation, "worker" | "copy-worker") {
        return worker(&args);
    }
    if operation == "isolated-worker" {
        return isolated_worker::run(&args);
    }
    if !(3..=4).contains(&args.len()) {
        return fail("usage: file-manager-copy copy|recover JOURNAL [BARRIER]");
    }
    let ctx = match Context::open(
        PathBuf::from(&args[2]),
        args.get(3).map(|s| s.to_string_lossy().into_owned()),
    ) {
        Ok(ctx) => ctx,
        Err(error)
            if error
                .downcast_ref::<io::Error>()
                .is_some_and(|e| e.kind() == io::ErrorKind::WouldBlock) =>
        {
            result("Busy", "None", "another coordinator holds the run lock");
            return Ok(());
        }
        Err(error) => return Err(error),
    };
    match operation {
        "tree-copy" if ctx.request.tree => tree::copy_tree(&ctx),
        "copy" if !ctx.request.tree => copy(&ctx),
        "recover" if !ctx.request.tree => recover(&ctx),
        _ => fail("unknown operation"),
    }
}
fn main() {
    if let Err(error) = main_inner() {
        eprintln!("{error}");
        result("RecoveryRequired", "Unknown", &error.to_string());
        std::process::exit(1);
    }
    std::process::exit(EXIT_STATUS.load(Ordering::Relaxed));
}
