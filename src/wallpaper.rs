//! Read-only wallpaper catalog, awww submissions and output recovery.
#![forbid(unsafe_code)]
mod recovery;
pub use recovery::Recovery;
use std::{
    collections::HashMap,
    fs, io,
    io::{Read, Write},
    os::{
        fd::{AsRawFd, OwnedFd},
        unix::net::UnixStream,
    },
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

pub const APP_ID: &str = "hyprshell.wallpapers";

/// The existing awww client owns wallpaper transitions and image scaling.
/// Defaults preserve the picker’s original random two-second transition.
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub transition_type: String,
    pub transition_duration: f64,
    pub transition_fps: u16,
    pub transition_step: Option<u8>,
    pub transition_angle: f64,
    pub transition_pos: String,
    pub transition_bezier: String,
    pub transition_wave: String,
    pub invert_y: bool,
    pub resize: String,
    pub crop_gravity: String,
    pub fill_color: String,
    pub filter: String,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            transition_type: "random".into(),
            transition_duration: 2.,
            transition_fps: 60,
            transition_step: None,
            transition_angle: 45.,
            transition_pos: "center".into(),
            transition_bezier: "0.54,0,0.34,0.99".into(),
            transition_wave: "20,20".into(),
            invert_y: false,
            resize: "crop".into(),
            crop_gravity: "center".into(),
            fill_color: "000000ff".into(),
            filter: "Lanczos3".into(),
        }
    }
}
impl Settings {
    pub fn validate(&self) -> Result<(), String> {
        let position = self.transition_pos.as_str();
        let anchor = matches!(
            position,
            "center"
                | "top"
                | "left"
                | "right"
                | "bottom"
                | "top-left"
                | "top-right"
                | "bottom-left"
                | "bottom-right"
        );
        let color = self.fill_color.trim_start_matches('#');
        if !matches!(
            self.transition_type.as_str(),
            "none"
                | "simple"
                | "fade"
                | "left"
                | "right"
                | "top"
                | "bottom"
                | "wipe"
                | "wave"
                | "grow"
                | "center"
                | "any"
                | "outer"
                | "random"
        ) {
            return Err("awww.transition_type is not a supported transition".into());
        }
        if !self.transition_duration.is_finite()
            || self.transition_duration < 0.
            || self.transition_fps == 0
            || self.transition_step == Some(0)
            || !self.transition_angle.is_finite()
        {
            return Err("awww transition duration, FPS, step or angle is invalid".into());
        }
        if (!anchor && !number_list(position, 2))
            || !number_list(&self.transition_bezier, 4)
            || !number_list(&self.transition_wave, 2)
        {
            return Err("awww transition position, bezier or wave requires the documented comma-separated values".into());
        }
        if !matches!(self.resize.as_str(), "no" | "crop" | "fit" | "stretch")
            || !matches!(
                self.crop_gravity.as_str(),
                "top-left"
                    | "top"
                    | "top-right"
                    | "left"
                    | "center"
                    | "right"
                    | "bottom-left"
                    | "bottom"
                    | "bottom-right"
            )
            || !matches!(
                self.filter.as_str(),
                "Nearest" | "Bilinear" | "CatmullRom" | "Mitchell" | "Lanczos3"
            )
            || !matches!(color.len(), 6 | 8)
            || !color.bytes().all(|byte| byte.is_ascii_hexdigit())
        {
            return Err("awww resize, crop_gravity, filter or fill_color is invalid".into());
        }
        Ok(())
    }

    fn arguments(&self, command: &mut Command) {
        let mut color = self.fill_color.trim_start_matches('#').to_owned();
        if color.len() == 6 {
            color.push_str("ff");
        }
        command.args([
            "--transition-type",
            &self.transition_type,
            "--transition-duration",
            &self.transition_duration.to_string(),
            "--transition-fps",
            &self.transition_fps.to_string(),
            "--transition-angle",
            &self.transition_angle.to_string(),
            "--transition-pos",
            &self.transition_pos,
            "--transition-bezier",
            &self.transition_bezier,
            "--transition-wave",
            &self.transition_wave,
            "--resize",
            &self.resize,
            "--crop-gravity",
            &self.crop_gravity,
            "--fill-color",
            &color,
            "--filter",
            &self.filter,
        ]);
        if let Some(step) = self.transition_step {
            command.args(["--transition-step", &step.to_string()]);
        }
        if self.invert_y {
            command.arg("--invert-y");
        } else {
            command.env_remove("INVERT_Y");
        }
    }
}
fn number_list(value: &str, expected: usize) -> bool {
    value.split(',').count() == expected
        && value
            .split(',')
            .all(|part| part.parse::<f64>().is_ok_and(f64::is_finite))
}

#[derive(Default)]
pub struct ViewState {
    pub outputs: Vec<String>,
    pub target: Option<String>,
    pub status: String,
    pub pending: bool,
}

#[derive(Debug, PartialEq, Eq)]
struct Entry {
    original: PathBuf,
    preview: PathBuf,
}

fn images(directory: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path.to_str().is_some()
            && path
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| {
                    matches!(
                        ext.to_ascii_lowercase().as_str(),
                        "jpg" | "jpeg" | "png" | "webp"
                    )
                })
            && path.is_file()
        {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

fn catalog(root: &Path) -> io::Result<Vec<Entry>> {
    let originals = images(root)?;
    let thumbnails = match images(&root.join("Thumbs")) {
        Ok(files) => files,
        Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
        Err(error) => {
            eprintln!("Wallpaper thumbnails unavailable: {error}");
            Vec::new()
        }
    };
    let mut by_name = HashMap::new();
    let mut by_stem = HashMap::new();
    for thumbnail in &thumbnails {
        by_name.insert(thumbnail.file_name().unwrap(), thumbnail);
        by_stem
            .entry(thumbnail.file_stem().unwrap())
            .and_modify(|entry| *entry = None)
            .or_insert(Some(thumbnail));
    }
    let mut original_stems = HashMap::new();
    for original in &originals {
        *original_stems
            .entry(original.file_stem().unwrap().to_owned())
            .or_insert(0usize) += 1;
    }
    Ok(originals
        .into_iter()
        .map(|original| {
            let name = original.file_name().unwrap();
            let stem = original.file_stem().unwrap();
            let preview = by_name
                .get(name)
                .copied()
                .or_else(|| by_stem.get(name).copied().flatten())
                .or_else(|| {
                    (original_stems[stem] == 1)
                        .then(|| by_stem.get(stem).copied().flatten())
                        .flatten()
                })
                .cloned()
                .unwrap_or_else(|| original.clone());
            Entry { original, preview }
        })
        .collect())
}

struct Request {
    settings: Settings,
    original: PathBuf,
    output: Option<String>,
    close: bool,
}

pub struct ResultUpdate {
    pub message: String,
    pub close: bool,
}

fn client(program: &Path) -> Command {
    let mut command = Command::new(program);
    // Standalone and resident pickers must use the same per-output cache.
    if let Ok(root) = std::env::current_dir() {
        command.env("XDG_CACHE_HOME", root.join("target/runtime-cache"));
    }
    command
}

fn command(program: &Path, request: &Request) -> Command {
    let mut command = client(program);
    command.arg("img");
    request.settings.arguments(&mut command);
    if let Some(output) = &request.output {
        command.args(["--outputs", output]);
    }
    command.arg("--").arg(&request.original);
    command
}

// The client submits the image to the daemon; the daemon owns the transition.
// Bound the client lifetime independently of the configured transition duration.
const APPLY_TIMEOUT: Duration = Duration::from_secs(30);

fn run_helper(
    program: &Path,
    request: &Request,
    stopped: &AtomicBool,
    timeout: Duration,
    client_lock: &Mutex<()>,
) -> Result<(), String> {
    let deadline = Instant::now() + timeout;
    let _guard = loop {
        if stopped.load(Ordering::Acquire) {
            return Err("Wallpaper request cancelled".into());
        }
        if let Ok(guard) = client_lock.try_lock() {
            break guard;
        }
        if Instant::now() >= deadline {
            return Err("awww timed out".into());
        }
        std::thread::park_timeout(Duration::from_millis(20));
    };
    run_client(command(program, request), stopped, deadline, false).map(|_| ())
}

fn run_client(
    mut command: Command,
    stopped: &AtomicBool,
    deadline: Instant,
    capture: bool,
) -> Result<Vec<u8>, String> {
    let (mut errors, stderr) = UnixStream::pair().map_err(|error| error.to_string())?;
    errors
        .set_nonblocking(true)
        .map_err(|error| error.to_string())?;
    let stdout = if capture {
        Stdio::from(OwnedFd::from(
            stderr.try_clone().map_err(|error| error.to_string())?,
        ))
    } else {
        Stdio::null()
    };
    let mut child = command
        .stdin(Stdio::null())
        .stdout(stdout)
        .stderr(Stdio::from(OwnedFd::from(stderr)))
        .spawn()
        .map_err(|error| format!("Could not run awww: {error}"))?;
    let limit: usize = if capture { 64 * 1024 } else { 4096 };
    let mut detail = Vec::new();
    loop {
        let status = child.try_wait();
        // Drain a bounded amount of stderr each pass so even a noisy helper
        // cannot delay cancellation or consume unbounded memory.
        let mut buffer = [0; 4096];
        for _ in 0..16 {
            match errors.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let keep = n.min(limit.saturating_sub(detail.len()));
                    detail.extend_from_slice(&buffer[..keep]);
                }
            }
        }
        match status {
            Ok(Some(status)) if status.success() => return Ok(detail),
            Ok(Some(status)) => {
                let message = String::from_utf8_lossy(&detail);
                return Err(format!(
                    "awww failed ({status}): {}",
                    message
                        .lines()
                        .find(|line| !line.trim().is_empty())
                        .unwrap_or("see terminal")
                ));
            }
            Ok(None) => (),
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("Could not wait for awww: {error}"));
            }
        }
        let cancelled = stopped.load(Ordering::Acquire);
        if cancelled || Instant::now() >= deadline {
            let _ = child.kill();
            child
                .wait()
                .map_err(|error| format!("Could not reap awww: {error}"))?;
            return Err(if cancelled {
                "Wallpaper request cancelled".into()
            } else {
                "awww timed out".into()
            });
        }
        std::thread::park_timeout(Duration::from_millis(20));
    }
}

fn apply(
    program: &Path,
    request: Request,
    stopped: &AtomicBool,
    client_lock: &Mutex<()>,
) -> ResultUpdate {
    let result = if !request.original.is_file() {
        Err("Wallpaper file is unavailable".to_owned())
    } else {
        run_helper(program, &request, stopped, APPLY_TIMEOUT, client_lock)
    };
    match result {
        Ok(()) => ResultUpdate {
            message: String::new(),
            close: request.close,
        },
        Err(message) => {
            eprintln!("{message}");
            ResultUpdate {
                message,
                close: false,
            }
        }
    }
}

pub struct Picker {
    entries: Vec<Entry>,
    requests: Option<mpsc::SyncSender<Request>>,
    results: mpsc::Receiver<ResultUpdate>,
    wake: UnixStream,
    worker: Option<std::thread::JoinHandle<()>>,
    stopped: Arc<AtomicBool>,
}

impl Picker {
    pub fn open(recovery: Option<&Recovery>) -> io::Result<(Self, String)> {
        let root = std::env::var_os("HOME")
            .map(PathBuf::from)
            .ok_or_else(|| io::Error::other("HOME is unset"))?
            .join("Pictures/Wallpapers");
        let (entries, status) = match catalog(&root) {
            Ok(entries) if entries.is_empty() => (entries, "No wallpapers found".into()),
            Ok(entries) => (entries, String::new()),
            Err(error) => (Vec::new(), format!("Cannot read wallpaper folder: {error}")),
        };
        Ok((
            Self::start(entries, PathBuf::from("awww"), recovery)?,
            status,
        ))
    }

    fn start(
        entries: Vec<Entry>,
        program: PathBuf,
        recovery: Option<&Recovery>,
    ) -> io::Result<Self> {
        let client_lock = recovery
            .map(|worker| worker.client_lock.clone())
            .unwrap_or_default();
        let (wake, mut notify) = UnixStream::pair()?;
        wake.set_nonblocking(true)?;
        let (requests, incoming) = mpsc::sync_channel(1);
        let (outgoing, results) = mpsc::channel();
        let stopped = Arc::new(AtomicBool::new(false));
        let cancellation = stopped.clone();
        let worker = std::thread::Builder::new()
            .name("wallpaper-apply".into())
            .spawn(move || {
                for request in incoming {
                    if cancellation.load(Ordering::Acquire) {
                        break;
                    }
                    if outgoing
                        .send(apply(&program, request, &cancellation, &client_lock))
                        .is_err()
                        || notify.write_all(&[1]).is_err()
                    {
                        break;
                    }
                }
            })?;
        Ok(Self {
            entries,
            requests: Some(requests),
            results,
            wake,
            worker: Some(worker),
            stopped,
        })
    }
    pub fn previews(&self) -> Vec<String> {
        self.entries
            .iter()
            .map(|entry| entry.preview.to_string_lossy().into_owned())
            .collect()
    }
    pub fn fd(&self) -> i32 {
        self.wake.as_raw_fd()
    }
    pub fn request(
        &self,
        index: usize,
        output: Option<String>,
        close: bool,
        settings: Settings,
    ) -> bool {
        let Some(entry) = self.entries.get(index) else {
            return false;
        };
        self.requests.as_ref().is_some_and(|sender| {
            sender
                .try_send(Request {
                    settings,
                    original: entry.original.clone(),
                    output,
                    close,
                })
                .is_ok()
        })
    }
    pub fn take(&mut self) -> Option<ResultUpdate> {
        let mut buffer = [0; 32];
        while matches!(self.wake.read(&mut buffer), Ok(n) if n > 0) {}
        self.results.try_recv().ok()
    }
}
impl Drop for Picker {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::Release);
        self.requests.take();
        if let Some(worker) = self.worker.take() {
            worker.thread().unpark();
            let _ = worker.join();
        }
    }
}

#[test]
fn thumbnail_matching_and_original_fallback() {
    let root = std::env::temp_dir().join(format!("wallpapers-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    for name in ["a.png", "b.jpg", "c.webp", "c.png", "ignore.txt"] {
        fs::write(root.join(name), []).unwrap();
    }
    let entries = catalog(&root).unwrap();
    assert_eq!(entries.len(), 4);
    assert!(entries.iter().all(|entry| entry.preview == entry.original));
    let thumbs = root.join("Thumbs");
    fs::create_dir(&thumbs).unwrap();
    for name in ["a.png", "b.webp", "c.jpg", "orphan.png"] {
        fs::write(thumbs.join(name), []).unwrap();
    }
    let entries = catalog(&root).unwrap();
    assert_eq!(entries[0].preview, thumbs.join("a.png"));
    assert_eq!(entries[1].preview, thumbs.join("b.webp"));
    assert_eq!(entries[2].preview, entries[2].original);
    assert_eq!(entries[3].preview, entries[3].original);
    let request = Request {
        settings: Settings::default(),
        original: entries[1].original.clone(),
        output: Some("DP-1".into()),
        close: false,
    };
    let command = command(Path::new("awww"), &request);
    let args: Vec<_> = command.get_args().collect();
    assert!(args.windows(2).any(|args| args == ["--outputs", "DP-1"]));
    assert_eq!(args.last().unwrap(), &root.join("b.jpg").as_os_str());
    // Exercise successful click and Enter requests, as well as an Enter
    // failure, against a private executable rather than the desktop daemon.
    use std::{
        os::unix::fs::PermissionsExt,
        time::{Duration, Instant},
    };
    let fake = root.join("fake-awww");
    fs::write(&fake, "#!/bin/sh\nfor last; do :; done\ncase \"$last\" in *b.jpg) exit 0;; *) echo Invalid image >&2; exit 1;; esac\n").unwrap();
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o700)).unwrap();
    let mut picker = Picker::start(entries, fake, None).unwrap();
    for (index, close, expected) in [(1, false, false), (1, true, true), (0, true, false)] {
        assert!(picker.request(index, None, close, Settings::default()));
        crate::events::wait_ipc_event(
            &picker.wake,
            &picker.wake,
            Some(Instant::now() + Duration::from_secs(3)),
        )
        .unwrap();
        let result = picker.take().expect("wallpaper worker result");
        assert_eq!(result.close, expected);
        assert_eq!(result.message.is_empty(), index == 1);
        if index == 0 {
            assert!(result.message.contains("Invalid image"));
        }
    }
    drop(picker);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn configured_awww_arguments() {
    let settings: Settings = toml::from_str(
        r##"
transition_type = "wave"
transition_duration = 1.5
transition_fps = 360
transition_step = 75
transition_angle = 180
transition_pos = "0.25,0.75"
transition_bezier = "0.1,0.2,0.3,0.4"
transition_wave = "50,25"
invert_y = true
resize = "fit"
crop_gravity = "top"
fill_color = "#123456"
filter = "Mitchell"
"##,
    )
    .unwrap();
    settings.validate().unwrap();
    let request = Request {
        settings,
        original: PathBuf::from("/wallpapers/Image with spaces.png"),
        output: Some("DP-2".to_owned()),
        close: false,
    };
    let command = command(Path::new("awww"), &request);
    let args: Vec<_> = command
        .get_args()
        .map(|arg| arg.to_str().unwrap())
        .collect();
    assert_eq!(
        args,
        [
            "img",
            "--transition-type",
            "wave",
            "--transition-duration",
            "1.5",
            "--transition-fps",
            "360",
            "--transition-angle",
            "180",
            "--transition-pos",
            "0.25,0.75",
            "--transition-bezier",
            "0.1,0.2,0.3,0.4",
            "--transition-wave",
            "50,25",
            "--resize",
            "fit",
            "--crop-gravity",
            "top",
            "--fill-color",
            "123456ff",
            "--filter",
            "Mitchell",
            "--transition-step",
            "75",
            "--invert-y",
            "--outputs",
            "DP-2",
            "--",
            "/wallpapers/Image with spaces.png",
        ]
    );
    for malformed in [
        "transition_type = 'unknown'",
        "transition_fps = 0",
        "transition_duration = -1",
        "transition_angle = nan",
        "transition_pos = 'invalid'",
        "transition_bezier = '1,2,3'",
        "transition_wave = '0,NaN'",
        "resize = 'invalid'",
        "fill_color = '123'",
        "filter = 'Blurry'",
    ] {
        assert!(
            toml::from_str::<Settings>(malformed)
                .unwrap()
                .validate()
                .is_err(),
            "{malformed}"
        );
    }
}

#[test]
fn stalled_helper_times_out_and_picker_cancels() {
    use std::os::unix::fs::PermissionsExt;
    let root = std::env::temp_dir().join(format!("wallpaper-stall-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let image = root.join("image.png");
    fs::write(&image, []).unwrap();
    let helper = root.join("fake-awww");
    // exec preserves the direct child PID and creates no descendants.
    fs::write(
        &helper,
        "#!/bin/sh\nfor last; do :; done\necho $$ > \"$last.pid\"\nexec sleep 60\n",
    )
    .unwrap();
    fs::set_permissions(&helper, fs::Permissions::from_mode(0o700)).unwrap();
    let pid_file = root.join("image.png.pid");
    let request = Request {
        settings: Settings::default(),
        original: image.clone(),
        output: None,
        close: true,
    };
    let start = Instant::now();
    assert_eq!(
        run_helper(
            &helper,
            &request,
            &AtomicBool::new(false),
            Duration::from_millis(200),
            &Mutex::new(())
        ),
        Err("awww timed out".into())
    );
    assert!(start.elapsed() < Duration::from_secs(3));
    let pid = fs::read_to_string(&pid_file).unwrap();
    assert!(!Path::new("/proc").join(pid.trim()).exists());
    fs::remove_file(&pid_file).unwrap();

    let picker = Picker::start(
        vec![Entry {
            original: image.clone(),
            preview: image,
        }],
        helper,
        None,
    )
    .unwrap();
    assert!(picker.request(0, None, true, Settings::default()));
    let deadline = Instant::now() + Duration::from_secs(3);
    let pid = loop {
        if let Ok(pid) = fs::read_to_string(&pid_file)
            && pid.trim().parse::<u32>().is_ok()
        {
            break pid;
        }
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(10));
    };
    let start = Instant::now();
    drop(picker);
    assert!(start.elapsed() < Duration::from_secs(1));
    assert!(!Path::new("/proc").join(pid.trim()).exists());
    fs::remove_dir_all(root).unwrap();
}
