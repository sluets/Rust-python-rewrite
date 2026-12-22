//! Persistent metadata import. Scan only on initial import or an explicit refresh.
use super::catalog::{self, Track};
use crate::desktop::{sql_text, sqlite};
use std::{
    collections::HashMap,
    fs, io,
    io::{Read, Write},
    os::{fd::AsRawFd, unix::net::UnixStream},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc,
    },
};

#[derive(serde::Deserialize)]
struct Cached {
    data: String,
}

pub(super) fn load(path: &Path) -> io::Result<Option<Vec<Track>>> {
    match fs::metadata(path) {
        Ok(info) if info.len() == 0 => return Ok(None),
        Ok(_) => (),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    }
    let bytes = sqlite(path, true, "SELECT data FROM indexed_tracks;")?;
    let rows: Vec<Cached> = if bytes.is_empty() {
        Vec::new()
    } else {
        serde_json::from_slice(&bytes).map_err(io::Error::other)?
    };
    let mut tracks: Vec<Track> = rows
        .into_iter()
        .map(|row| serde_json::from_str(&row.data))
        .collect::<Result<_, _>>()
        .map_err(io::Error::other)?;
    catalog::sort(&mut tracks);
    Ok(Some(tracks))
}

fn save(path: &Path, tracks: &[Track]) -> io::Result<()> {
    fs::create_dir_all(path.parent().expect("music index directory"))?;
    let name = path
        .file_name()
        .expect("music index filename")
        .to_string_lossy();
    let temporary = path.with_file_name(format!(".{name}.{}.import", std::process::id()));
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    use std::fmt::Write as _;
    let mut sql = String::from(
        "PRAGMA temp_store=MEMORY; PRAGMA journal_mode=DELETE; BEGIN IMMEDIATE; CREATE TABLE indexed_tracks(path TEXT PRIMARY KEY, data TEXT NOT NULL);",
    );
    for track in tracks {
        let data = serde_json::to_string(track).map_err(io::Error::other)?;
        write!(
            &mut sql,
            "INSERT INTO indexed_tracks VALUES({},{});",
            sql_text(&track.path),
            sql_text(&data)
        )
        .unwrap();
    }
    sql.push_str("COMMIT;");
    let result = sqlite(&temporary, false, &sql).and_then(|_| fs::rename(&temporary, path));
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

pub(super) enum Update {
    Progress { done: usize, total: usize },
    Complete(Result<Imported, String>),
}
pub(super) struct Imported {
    pub tracks: Vec<Track>,
    pub skipped: usize,
    pub reused: usize,
    pub untagged: usize,
    pub metadata_warning: Option<String>,
}
struct Request {
    root: PathBuf,
    database: PathBuf,
    cached: Vec<Track>,
}
struct Shared {
    latest: Mutex<Option<Update>>,
    stopped: AtomicBool,
}

pub(super) struct Feed {
    socket: UnixStream,
    requests: Option<mpsc::Sender<Request>>,
    shared: Arc<Shared>,
    worker: Option<std::thread::JoinHandle<()>>,
}
impl Feed {
    pub fn start() -> io::Result<Self> {
        let (socket, wake) = UnixStream::pair()?;
        socket.set_nonblocking(true)?;
        wake.set_nonblocking(true)?;
        let (sender, receiver) = mpsc::channel::<Request>();
        let shared = Arc::new(Shared {
            latest: Mutex::new(None),
            stopped: AtomicBool::new(false),
        });
        let worker = {
            let shared = shared.clone();
            std::thread::Builder::new()
                .name("music-import".into())
                .spawn(move || {
                    while let Ok(request) = receiver.recv() {
                        if shared.stopped.load(Ordering::Acquire) {
                            break;
                        }
                        let result =
                            import(request, &shared, &wake).map_err(|error| error.to_string());
                        if shared.stopped.load(Ordering::Acquire) {
                            break;
                        }
                        publish(&shared, &wake, Update::Complete(result));
                    }
                })?
        };
        Ok(Self {
            socket,
            requests: Some(sender),
            shared,
            worker: Some(worker),
        })
    }
    pub fn fd(&self) -> i32 {
        self.socket.as_raw_fd()
    }
    pub fn request(&self, root: PathBuf, database: PathBuf, cached: Vec<Track>) -> io::Result<()> {
        self.requests
            .as_ref()
            .expect("music import sender")
            .send(Request {
                root,
                database,
                cached,
            })
            .map_err(|_| io::Error::other("Music import worker disconnected"))
    }
    pub fn take(&mut self) -> Option<Update> {
        let mut data = [0; 64];
        loop {
            match self.socket.read(&mut data) {
                Ok(0) => break,
                Ok(_) => (),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => break,
            }
        }
        crate::events::lock_exchange(&self.shared.latest).take()
    }
}
impl Drop for Feed {
    fn drop(&mut self) {
        self.shared.stopped.store(true, Ordering::Release);
        self.requests.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
fn publish(shared: &Shared, mut wake: &UnixStream, update: Update) {
    let mut latest = crate::events::lock_exchange(&shared.latest);
    if let (Some(Update::Progress { done: previous, .. }), Update::Progress { done, .. }) =
        (&*latest, &update)
        && previous > done
    {
        return;
    }
    *latest = Some(update);
    drop(latest);
    loop {
        match wake.write(&[1]) {
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            _ => break,
        }
    }
}
fn import(request: Request, shared: &Shared, wake: &UnixStream) -> io::Result<Imported> {
    let (mut tracks, skipped) = catalog::scan(&request.root)?;
    let total = tracks.len();
    publish(shared, wake, Update::Progress { done: 0, total });
    let cached: HashMap<_, _> = request
        .cached
        .into_iter()
        .map(|track| (track.path.clone(), track))
        .collect();
    let probe_status = Command::new("timeout")
        .args(["--kill-after=1s", "4s", "ffprobe", "-version"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let metadata_warning = match probe_status {
        Ok(status) if status.success() => None,
        Ok(status) => Some(format!("ffprobe unavailable ({status})")),
        Err(error) => Some(format!("Could not run timeout for ffprobe: {error}")),
    };
    if let Some(warning) = &metadata_warning {
        eprintln!("Music metadata: {warning}");
    }
    let probe_available = metadata_warning.is_none();
    let done = AtomicUsize::new(0);
    let reused = AtomicUsize::new(0);
    let workers = std::thread::available_parallelism().map_or(2, |count| count.get().min(4));
    let chunk = total.div_ceil(workers).max(1);
    std::thread::scope(|scope| {
        for tracks in tracks.chunks_mut(chunk) {
            let (cached, done, reused, root) = (&cached, &done, &reused, &request.root);
            scope.spawn(move || {
                for track in tracks {
                    if shared.stopped.load(Ordering::Acquire) {
                        break;
                    }
                    if let Some(previous) = cached.get(&track.path)
                        && previous.probed
                        && track.stamp.is_some()
                        && previous.stamp == track.stamp
                    {
                        *track = previous.clone();
                        reused.fetch_add(1, Ordering::Relaxed);
                    } else if probe_available {
                        probe(track, &root.join(&track.path));
                    }
                    let count = done.fetch_add(1, Ordering::Relaxed) + 1;
                    if count % 32 == 0 || count == total {
                        publish(shared, wake, Update::Progress { done: count, total });
                    }
                }
            });
        }
    });
    if shared.stopped.load(Ordering::Acquire) {
        return Err(io::Error::new(
            io::ErrorKind::Interrupted,
            "Import cancelled",
        ));
    }
    catalog::sort(&mut tracks);
    save(&request.database, &tracks)?;
    let untagged = tracks.iter().filter(|track| !track.probed).count();
    Ok(Imported {
        tracks,
        skipped,
        reused: reused.load(Ordering::Relaxed),
        untagged,
        metadata_warning,
    })
}
fn probe(track: &mut Track, path: &Path) {
    // ffprobe reads tags and duration only; no decoder or artwork extraction is
    // scheduled during normal browsing. Each helper has a bounded lifetime.
    let output = Command::new("timeout")
        .args([
            "--kill-after=1s",
            "4s",
            "ffprobe",
            "-v",
            "error",
            "-show_entries",
            "format=duration:format_tags=title,artist,album,track,disc",
            "-of",
            "json",
        ])
        .arg(path)
        .stdin(Stdio::null())
        .output();
    let Ok(output) = output else {
        return;
    };
    if !output.status.success() || output.stdout.len() > 1024 * 1024 {
        return;
    }
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(&output.stdout) else {
        return;
    };
    let format = &value["format"];
    track.duration = format["duration"]
        .as_str()
        .and_then(|value| value.parse::<f64>().ok())
        .filter(|seconds| seconds.is_finite() && *seconds >= 0.)
        .map(|seconds| seconds.round() as u64);
    let tag = |key: &str| {
        format["tags"]
            .as_object()
            .and_then(|tags| tags.iter().find(|(name, _)| name.eq_ignore_ascii_case(key)))
            .and_then(|(_, value)| value.as_str())
            .map(|value| {
                value
                    .chars()
                    .filter(|ch| !ch.is_control())
                    .take(256)
                    .collect::<String>()
                    .trim()
                    .to_owned()
            })
            .filter(|value| !value.is_empty())
    };
    let number = |key: &str| {
        tag(key)
            .and_then(|value| value.split('/').next()?.trim().parse::<u32>().ok())
            .filter(|value| *value > 0)
    };
    if let Some(title) = tag("title") {
        track.title = title;
    }
    if let Some(artist) = tag("artist") {
        track.artist = artist;
    }
    track.disc = number("disc");
    track.number = number("track").or(track.number);
    track.search = format!(
        "{} {} {} {} {}",
        track.folder_artist,
        track.artist,
        track.album,
        track.title,
        tag("album").unwrap_or_default()
    )
    .to_lowercase();
    track.probed = true;
}

#[test]
fn refresh_reuses_unchanged_cached_metadata_and_removes_missing_paths() {
    let directory = std::env::current_dir()
        .unwrap()
        .join("target")
        .join(format!("music-cache-test-{}", std::process::id()));
    let root = directory.join("Music");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("before.mp3"), []).unwrap();
    fs::write(root.join("keep.mp3"), []).unwrap();
    let (mut tracks, _) = catalog::scan(&root).unwrap();
    for track in &mut tracks {
        track.probed = true;
        track.duration = Some(123);
    }
    let database = directory.join("test.index.sqlite3");
    save(&database, &tracks).unwrap();
    let cached = load(&database).unwrap().unwrap();
    fs::remove_file(root.join("before.mp3")).unwrap();
    fs::write(root.join("new.mp3"), []).unwrap();
    let mut feed = Feed::start().unwrap();
    feed.request(root, database.clone(), cached).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        assert!(std::time::Instant::now() < deadline, "import timed out");
        if let Some(Update::Complete(result)) = feed.take() {
            let result = result.unwrap();
            assert_eq!(result.reused, 1);
            assert_eq!(result.tracks.len(), 2);
            assert_eq!(
                result
                    .tracks
                    .iter()
                    .find(|track| track.path == "keep.mp3")
                    .unwrap()
                    .duration,
                Some(123)
            );
            assert!(!result.tracks.iter().any(|track| track.path == "before.mp3"));
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(load(&database).unwrap().unwrap().len(), 2);
    drop(feed);
    fs::remove_dir_all(directory).unwrap();
}

#[test]
#[ignore = "imports the real read-only music library to a repository-local test index"]
fn live_music_index_import() {
    let root = PathBuf::from(std::env::var_os("HOME").unwrap())
        .join("Music")
        .canonicalize()
        .unwrap();
    let database = std::env::current_dir()
        .unwrap()
        .join("target/music-live-index.sqlite3");
    let cached = load(&database).unwrap().unwrap_or_default();
    let mut feed = Feed::start().unwrap();
    let start = std::time::Instant::now();
    feed.request(root, database.clone(), cached).unwrap();
    let mut last_report = 0;
    loop {
        assert!(
            start.elapsed() < std::time::Duration::from_secs(600),
            "import timed out"
        );
        match feed.take() {
            Some(Update::Progress { done, total })
                if done >= last_report + 128 || done == total =>
            {
                println!("Music import: {done}/{total}");
                last_report = done;
            }
            Some(Update::Complete(result)) => {
                let result = result.unwrap();
                assert!(!result.tracks.is_empty());
                assert!(result.tracks.iter().any(|track| track.duration.is_some()));
                println!(
                    "Indexed {} tracks in {:.2}s, {} reused, {} without metadata, {} skipped",
                    result.tracks.len(),
                    start.elapsed().as_secs_f64(),
                    result.reused,
                    result.untagged,
                    result.skipped
                );
                let reopened = std::time::Instant::now();
                assert_eq!(load(&database).unwrap().unwrap().len(), result.tracks.len());
                println!("Cached reopen {:.3}s", reopened.elapsed().as_secs_f64());
                break;
            }
            _ => (),
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}
