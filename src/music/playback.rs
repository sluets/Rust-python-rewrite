//! Event-driven local playback and MPRIS publication. The GUI prepares the
//! playback order; this worker owns the active audio stream and track clock.
#[allow(unsafe_code)]
mod gio;

use crate::{events::lock_exchange, media::gio::Context};
use std::{
    io::{self, Read, Write},
    os::{fd::AsRawFd, unix::net::UnixStream},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Track {
    pub path: PathBuf,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub length: Option<u64>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Status {
    #[default]
    Stopped,
    Paused,
    Playing,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Snapshot {
    pub revision: u64,
    pub cursor: Option<usize>,
    pub track: Option<Track>,
    pub status: Status,
    pub position: u64,
    pub started: Option<Instant>,
    pub track_id: u64,
    pub artwork: Option<PathBuf>,
    pub next: bool,
    pub previous: bool,
    pub shuffle: bool,
    pub volume: f64,
    pub error: Option<String>,
    pub quit_requested: bool,
}
impl Snapshot {
    pub fn position_at(&self, now: Instant) -> u64 {
        let position = self.position.saturating_add(self.started.map_or(0, |at| {
            now.saturating_duration_since(at)
                .as_micros()
                .min(u64::MAX as u128) as u64
        }));
        position.min(
            self.track
                .as_ref()
                .and_then(|t| t.length)
                .unwrap_or(u64::MAX),
        )
    }
    pub(super) fn object_path(&self) -> String {
        if self.track.is_some() {
            format!("/org/mpris/MediaPlayer2/track/{}", self.track_id)
        } else {
            "/org/mpris/MediaPlayer2/TrackList/NoTrack".into()
        }
    }
}

pub(super) enum Command {
    Queue {
        revision: u64,
        tracks: Vec<Option<Track>>,
        cursor: Option<usize>,
        position: u64,
        start: bool,
        shuffle: bool,
    },
    Toggle,
    Play,
    Pause,
    Stop,
    Next,
    Previous,
    Seek(i64),
    SetPosition(String, i64),
    Volume(f64),
    Shuffle(bool),
    Quit,
}
#[derive(Clone, Copy)]
enum ChildKind {
    Audio,
    Artwork,
}
enum Event {
    Finished(ChildKind, u64, bool),
    Volume(crate::audio::StreamTarget, u16),
}

struct Engine {
    queue: Vec<Option<Track>>,
    state: Snapshot,
    audio: Option<gio::Child>,
    mixer: Option<crate::audio::StreamVolume>,
    volume_revision: u64,
    art: Option<gio::Child>,
    art_deadline: Option<Instant>,
    art_file: Option<PathBuf>,
    cache: PathBuf,
    serial: u64,
    audio_serial: u64,
    events: mpsc::Sender<Event>,
    quitting: bool,
}
impl Engine {
    fn new(cache: PathBuf, events: mpsc::Sender<Event>, context: Arc<Context>) -> Self {
        let volume_events = events.clone();
        let mixer = crate::audio::StreamVolume::start(move |target, percent| {
            if volume_events.send(Event::Volume(target, percent)).is_ok() {
                context.wake();
            }
        })
        .map_err(|error| eprintln!("Music stream mixer unavailable: {error}"))
        .ok();
        Self {
            queue: Vec::new(),
            state: Snapshot {
                volume: 1.,
                ..Default::default()
            },
            audio: None,
            mixer,
            volume_revision: 0,
            art: None,
            art_deadline: None,
            art_file: None,
            cache,
            serial: 0,
            audio_serial: 0,
            events,
            quitting: false,
        }
    }
    fn stop_audio(&mut self) {
        if let Some(mixer) = &self.mixer {
            mixer.target(None);
        }
        self.audio.take();
    }
    fn apply_volume(&mut self) {
        if let (Some(mixer), Some(pid)) =
            (&self.mixer, self.audio.as_ref().and_then(gio::Child::pid))
        {
            self.volume_revision = self.volume_revision.wrapping_add(1).max(1);
            mixer.target(Some(crate::audio::StreamTarget {
                pid,
                generation: self.audio_serial,
                revision: self.volume_revision,
                percent: (self.state.volume * 100.).round() as u16,
            }));
        }
    }
    fn stream_volume(&mut self, target: crate::audio::StreamTarget, percent: u16) -> bool {
        if self.audio.is_none()
            || target.generation != self.audio_serial
            || target.revision != self.volume_revision
        {
            return false;
        }
        let volume = f64::from(percent) / 100.;
        let changed = self.state.volume != volume;
        self.state.volume = volume;
        if changed {
            self.apply_volume();
        }
        changed
    }
    fn available(&self, index: usize) -> bool {
        self.queue
            .get(index)
            .and_then(Option::as_ref)
            .is_some_and(|track| track.path.is_file())
    }
    fn next_from(&self, cursor: usize) -> Option<usize> {
        (cursor.saturating_add(1)..self.queue.len()).find(|&index| self.available(index))
    }
    fn previous_from(&self, cursor: usize) -> Option<usize> {
        (0..cursor).rev().find(|&index| self.available(index))
    }
    fn capabilities(&mut self) {
        self.state.next = self.state.cursor.and_then(|i| self.next_from(i)).is_some();
        self.state.previous = self
            .state
            .cursor
            .and_then(|i| self.previous_from(i))
            .is_some();
    }
    fn clear_art(&mut self) {
        self.art.take();
        self.art_deadline = None;
        self.state.artwork = None;
        if let Some(path) = self.art_file.take() {
            let _ = std::fs::remove_file(path);
        }
    }
    fn select(&mut self, cursor: Option<usize>, position: u64) {
        self.stop_audio();
        self.clear_art();
        self.serial = self.serial.wrapping_add(1).max(1);
        self.state.track_id = self.serial;
        self.state.cursor = cursor;
        self.state.track = cursor
            .and_then(|i| self.queue.get(i))
            .and_then(Clone::clone);
        self.state.position = position.min(
            self.state
                .track
                .as_ref()
                .and_then(|t| t.length)
                .unwrap_or(u64::MAX),
        );
        self.state.started = None;
        self.state.error = None;
        self.capabilities();
        self.start_art();
    }
    fn start_art(&mut self) {
        let Some(track) = &self.state.track else {
            return;
        };
        if !track.path.is_file() || std::fs::create_dir_all(&self.cache).is_err() {
            return;
        }
        let path = self.cache.join(format!(
            "{}-{}.jpg",
            std::process::id(),
            self.state.track_id
        ));
        let args = vec![
            "ffmpeg".into(),
            "-nostdin".into(),
            "-hide_banner".into(),
            "-loglevel".into(),
            "error".into(),
            "-y".into(),
            "-i".into(),
            track.path.as_os_str().to_owned(),
            "-map".into(),
            "0:v:0".into(),
            "-frames:v".into(),
            "1".into(),
            "-vf".into(),
            "scale=320:320:force_original_aspect_ratio=decrease".into(),
            "-f".into(),
            "image2".into(),
            path.as_os_str().to_owned(),
        ];
        if let Ok(child) = gio::Child::spawn(
            args,
            ChildKind::Artwork,
            self.state.track_id,
            self.events.clone(),
            true,
        ) {
            self.art = Some(child);
            self.art_file = Some(path);
            self.art_deadline = Some(Instant::now() + Duration::from_secs(5));
        }
    }
    fn pause(&mut self) {
        if self.state.status != Status::Playing {
            return;
        }
        self.state.position = self.state.position_at(Instant::now());
        self.stop_audio();
        self.state.started = None;
        self.state.status = Status::Paused;
    }
    fn stop(&mut self) {
        self.stop_audio();
        self.state.started = None;
        self.state.position = 0;
        self.state.status = Status::Stopped;
    }
    fn fail(&mut self, message: String) {
        self.stop();
        eprintln!("Music playback: {message}");
        self.state.error = Some(message);
    }
    fn play(&mut self) {
        if self.state.status == Status::Playing {
            return;
        }
        let cursor = self
            .state
            .cursor
            .filter(|i| self.available(*i))
            .or_else(|| (0..self.queue.len()).find(|&i| self.available(i)));
        if cursor != self.state.cursor {
            self.select(cursor, 0);
        }
        let Some(track) = &self.state.track else {
            return;
        };
        if !track.path.is_file() {
            self.fail("Track file unavailable".into());
            return;
        }
        if track
            .length
            .is_some_and(|length| self.state.position >= length)
        {
            self.state.position = 0;
        }
        self.audio_serial = self.audio_serial.wrapping_add(1).max(1);
        let mut args = vec![
            "ffmpeg".into(),
            "-nostdin".into(),
            "-hide_banner".into(),
            "-loglevel".into(),
            "error".into(),
            "-ss".into(),
            format!("{:.6}", self.state.position as f64 / 1_000_000.).into(),
            "-i".into(),
            track.path.as_os_str().to_owned(),
            "-map".into(),
            "0:a:0".into(),
            "-vn".into(),
            "-sn".into(),
            "-dn".into(),
            "-c:a".into(),
            "pcm_f32le".into(),
        ];
        if self.mixer.is_none() && self.state.volume != 1. {
            args.extend(["-af".into(), format!("volume={}", self.state.volume).into()]);
        }
        args.extend([
            "-f".into(),
            "pulse".into(),
            "-name".into(),
            "Shell Lab Music".into(),
            "-stream_name".into(),
            track.title.clone().into(),
            "-buffer_duration".into(),
            "120".into(),
            "Shell Lab Music".into(),
        ]);
        match gio::Child::spawn(
            args,
            ChildKind::Audio,
            self.audio_serial,
            self.events.clone(),
            false,
        ) {
            Ok(child) => {
                self.audio = Some(child);
                self.state.status = Status::Playing;
                self.state.started = Some(Instant::now());
                self.apply_volume();
                self.state.error = None;
            }
            Err(error) => self.fail(format!("Could not start FFmpeg: {error}")),
        }
    }
    fn move_to(&mut self, cursor: Option<usize>) {
        let status = self.state.status;
        if let Some(cursor) = cursor {
            self.select(Some(cursor), 0);
            self.state.status = status;
            if status == Status::Playing {
                self.state.status = Status::Paused;
                self.play();
            }
        } else if status == Status::Playing {
            self.stop();
        }
    }
    fn seek(&mut self, position: u64) -> bool {
        let Some(length) = self.state.track.as_ref().and_then(|t| t.length) else {
            return false;
        };
        if self.state.status == Status::Stopped {
            return false;
        }
        let playing = self.state.status == Status::Playing;
        if playing {
            self.pause();
        }
        self.state.position = position.min(length.saturating_sub(1));
        if playing {
            self.play();
        }
        true
    }
    /// Returns true for an explicit position discontinuity (MPRIS Seeked).
    fn control(&mut self, command: Command) -> bool {
        match command {
            Command::Queue {
                revision,
                tracks,
                cursor,
                position,
                start,
                shuffle,
            } => {
                let old_track = self.state.track.clone();
                self.state.revision = revision;
                self.state.shuffle = shuffle;
                self.queue = tracks;
                let mut cursor = cursor.filter(|i| *i < self.queue.len());
                if !start
                    && self.state.status != Status::Stopped
                    && let Some(old) = &old_track
                {
                    let still_current = cursor
                        .and_then(|i| self.queue[i].as_ref())
                        .is_some_and(|track| track.path == old.path);
                    if !still_current
                        && let Some(index) = self.queue.iter().position(|track| {
                            track.as_ref().is_some_and(|track| track.path == old.path)
                        })
                    {
                        cursor = Some(index);
                    }
                }
                let track = cursor
                    .and_then(|i| self.queue.get(i))
                    .and_then(Option::as_ref);
                let same = track.map(|t| &t.path) == old_track.as_ref().map(|t| &t.path);
                if start || !same {
                    let previous_status = self.state.status;
                    self.select(cursor, position);
                    self.state.status = Status::Stopped;
                    if start || (previous_status == Status::Playing && self.state.track.is_some()) {
                        self.play();
                    } else if previous_status == Status::Paused && self.state.track.is_some() {
                        self.state.status = Status::Paused;
                    }
                } else {
                    self.state.track = track.cloned();
                    self.state.cursor = cursor;
                    self.capabilities();
                }
            }
            Command::Toggle => {
                if self.state.status == Status::Playing {
                    self.pause();
                } else {
                    self.play();
                }
            }
            Command::Play => self.play(),
            Command::Pause => self.pause(),
            Command::Stop => self.stop(),
            Command::Next => {
                if let Some(cursor) = self.state.cursor.and_then(|i| self.next_from(i)) {
                    self.move_to(Some(cursor));
                }
            }
            Command::Previous => {
                if let Some(cursor) = self.state.cursor.and_then(|i| self.previous_from(i)) {
                    self.move_to(Some(cursor));
                }
            }
            Command::Seek(offset) => {
                let position = self
                    .state
                    .position_at(Instant::now())
                    .saturating_add_signed(offset);
                return self.seek(position);
            }
            Command::SetPosition(track, position) => {
                if track == self.state.object_path() && position >= 0 {
                    return self.seek(position as u64);
                }
            }
            Command::Volume(volume)
                if volume.is_finite()
                    && (0. ..=2.).contains(&volume)
                    && volume != self.state.volume =>
            {
                if self.mixer.is_some() {
                    self.state.volume = volume;
                    self.apply_volume();
                } else {
                    let playing = self.state.status == Status::Playing;
                    if playing {
                        self.pause();
                    }
                    self.state.volume = volume;
                    if playing {
                        self.play();
                    }
                }
            }
            Command::Volume(_) => (),
            Command::Shuffle(shuffle) => self.state.shuffle = shuffle,
            Command::Quit => {
                self.pause();
                self.state.status = Status::Stopped;
                self.quitting = true;
                self.state.quit_requested = true;
            }
        }
        false
    }
    fn finished(&mut self, kind: ChildKind, serial: u64, success: bool) -> bool {
        match kind {
            ChildKind::Audio if serial == self.audio_serial && self.audio.is_some() => {
                self.stop_audio();
                self.state.started = None;
                if success {
                    let next = self.state.cursor.and_then(|i| self.next_from(i));
                    if next.is_some() {
                        self.move_to(next);
                    } else {
                        self.stop();
                    }
                } else {
                    self.fail("Audio output or decoding failed".into());
                }
                true
            }
            ChildKind::Artwork if serial == self.state.track_id && self.art.is_some() => {
                self.art.take();
                self.art_deadline = None;
                if success && self.art_file.as_ref().is_some_and(|path| path.is_file()) {
                    self.state.artwork = self.art_file.clone();
                } else {
                    self.clear_art();
                }
                true
            }
            _ => false,
        }
    }
}
impl Drop for Engine {
    fn drop(&mut self) {
        self.stop_audio();
        self.clear_art();
    }
}

pub(super) struct Feed {
    wake: UnixStream,
    latest: Arc<Mutex<Option<Snapshot>>>,
    commands: mpsc::SyncSender<Command>,
    volume: Arc<Mutex<Option<f64>>>,
    context: Arc<Context>,
    stopped: Arc<AtomicBool>,
    worker: Option<std::thread::JoinHandle<()>>,
    disconnected: bool,
}
impl Feed {
    pub fn start(cache: PathBuf) -> io::Result<Self> {
        let context = Arc::new(Context::new().ok_or_else(|| io::Error::other("GIO unavailable"))?);
        let (wake, mut notify) = UnixStream::pair()?;
        wake.set_nonblocking(true)?;
        notify.set_nonblocking(true)?;
        let latest = Arc::new(Mutex::new(None));
        let stopped = Arc::new(AtomicBool::new(false));
        let (commands, incoming) = mpsc::sync_channel(32);
        let volume = Arc::new(Mutex::new(None));
        let pending_volume = volume.clone();
        let (events, child_events) = mpsc::channel();
        let worker_context = context.clone();
        let worker_latest = latest.clone();
        let worker_stop = stopped.clone();
        let worker = std::thread::Builder::new()
            .name("music-playback".into())
            .spawn(move || {
                let _guard = worker_context.enter();
                let mut engine = Engine::new(cache, events, worker_context.clone());
                let mut server = None;
                let mut retry = Instant::now();
                while !worker_stop.load(Ordering::Acquire) {
                    if server.as_ref().is_some_and(gio::Server::closed) {
                        server = None;
                        retry = Instant::now();
                    }
                    if server.is_none() && Instant::now() >= retry {
                        server = gio::Server::connect(&engine.state);
                        retry = Instant::now() + Duration::from_secs(1);
                    }
                    let mut changed = false;
                    let mut seeked = false;
                    for command in incoming.try_iter() {
                        seeked |= engine.control(command);
                        changed = true;
                    }
                    if let Some(volume) = lock_exchange(&pending_volume).take() {
                        engine.control(Command::Volume(volume));
                        changed = true;
                    }
                    if let Some(server) = server.as_mut() {
                        for command in server.commands() {
                            seeked |= engine.control(command);
                            changed = true;
                        }
                    }
                    for event in child_events.try_iter() {
                        match event {
                            Event::Finished(kind, serial, success) => {
                                changed |= engine.finished(kind, serial, success)
                            }
                            Event::Volume(target, percent) => {
                                changed |= engine.stream_volume(target, percent)
                            }
                        }
                    }
                    if engine.art_deadline.is_some_and(|at| at <= Instant::now()) {
                        engine.clear_art();
                        changed = true;
                    }
                    if changed {
                        *lock_exchange(&worker_latest) = Some(engine.state.clone());
                        let _ = notify.write(&[1]);
                        if let Some(server) = server.as_mut() {
                            server.update(&engine.state, seeked);
                        }
                    }
                    if engine.quitting || worker_stop.load(Ordering::Acquire) {
                        break;
                    }
                    let deadline = engine
                        .art_deadline
                        .into_iter()
                        .chain(server.is_none().then_some(retry))
                        .min();
                    gio::wait(&worker_context, deadline);
                }
                if engine.quitting {
                    let _ = notify.write(&[1]);
                }
                drop(server);
                drop(engine);
                gio::drain(&worker_context);
            })?;
        Ok(Self {
            wake,
            latest,
            commands,
            volume,
            context,
            stopped,
            worker: Some(worker),
            disconnected: false,
        })
    }
    pub fn fd(&self) -> i32 {
        if self.disconnected {
            -1
        } else {
            self.wake.as_raw_fd()
        }
    }
    pub fn disconnected(&self) -> bool {
        self.disconnected
    }
    pub fn send(&self, command: Command) -> bool {
        let sent = if let Command::Volume(volume) = command {
            *lock_exchange(&self.volume) = Some(volume);
            true
        } else {
            self.commands.try_send(command).is_ok()
        };
        if sent {
            self.context.wake();
        }
        sent
    }
    pub fn take(&mut self) -> Option<Snapshot> {
        let mut bytes = [0; 64];
        loop {
            match self.wake.read(&mut bytes) {
                Ok(0) => {
                    self.disconnected = true;
                    break;
                }
                Ok(_) => (),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(_) => {
                    self.disconnected = true;
                    break;
                }
            }
        }
        lock_exchange(&self.latest).take()
    }
}
impl Drop for Feed {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::Release);
        self.context.wake();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[test]
#[ignore = "requires private MPRIS bus and silent PulseAudio output"]
fn private_local_playback() {
    assert_eq!(std::env::var("SHELL_LAB_PRIVATE_MUSIC").as_deref(), Ok("1"));
    use crate::{media, state::Action};
    #[track_caller]
    fn wait<T>(mut next: impl FnMut() -> Option<T>) -> T {
        let caller = std::panic::Location::caller();
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(value) = next() {
                return value;
            }
            assert!(
                Instant::now() < deadline,
                "Music player update timed out at {caller}"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    #[track_caller]
    fn stream_at(rate: &str, title: &str, percent: u64) -> u64 {
        println!("Waiting for {title} at {rate}, {percent}%");
        let stream = wait(|| {
            let output = std::process::Command::new("pactl")
                .args(["-f", "json", "list", "sink-inputs"])
                .output()
                .ok()?;
            if !output.status.success() {
                return None;
            }
            let entries: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).ok()?;
            entries.into_iter().find_map(|entry| {
                let name = entry["properties"]["application.name"].as_str()?;
                let spec = entry["sample_specification"].as_str()?;
                let pid = entry["properties"]["application.process.id"]
                    .as_str()?
                    .parse::<u32>()
                    .ok()?;
                let status = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
                let parent = status
                    .lines()
                    .find_map(|line| line.strip_prefix("PPid:"))?
                    .trim()
                    .parse::<u32>()
                    .ok()?;
                let volume = entry["volume"].as_object()?.values().next()?["value"].as_u64()?;
                (name == "Shell Lab Music"
                    && parent == std::process::id()
                    && entry["properties"]["media.name"].as_str()? == title
                    && (volume * 100 + 32768) / 65536 == percent
                    && spec.contains(rate)
                    && spec.contains("2ch")
                    && spec.contains("float32le"))
                .then(|| entry["index"].as_u64())
                .flatten()
            })
        });
        println!("Actual PulseAudio stream {stream}: {rate}, {percent}%");
        stream
    }
    let root = PathBuf::from(std::env::var_os("SHELL_LAB_TEST_MUSIC_ROOT").unwrap());
    let tracks = vec![
        Some(Track {
            path: root.join("first.mp3"),
            title: "First local".into(),
            artist: "Test Artist".into(),
            album: "Album".into(),
            length: Some(12_000_000),
        }),
        Some(Track {
            path: root.join("second.wav"),
            title: "Second local".into(),
            artist: "Test Artist".into(),
            album: "Album".into(),
            length: Some(4_000_000),
        }),
    ];
    let mut playback = Feed::start(root.join("cache")).unwrap();
    let mut bar = media::Feed::start().unwrap();
    assert!(playback.send(Command::Queue {
        revision: 1,
        tracks,
        cursor: Some(0),
        position: 0,
        start: true,
        shuffle: false
    }));
    let mut first = wait(|| {
        bar.take()
            .filter(|r| r.title == "First local" && r.playing && r.artwork.is_some())
    });
    assert_eq!(first.artist, "Test Artist");
    assert_eq!(first.length_us, Some(12_000_000));
    assert!(Path::new(first.artwork.as_ref().unwrap()).is_file());
    assert!(first.toggle && first.next && first.can_seek);
    assert!(first.can_quit);
    let index = stream_at("44100Hz", "First local", 100);
    bar.request(&first, Action::MediaVolume(37));
    wait(|| bar.take().filter(|r| r.volume_percent == Some(37)));
    assert_eq!(stream_at("44100Hz", "First local", 37), index);
    // Simulate rapid pointer motion in each volume control. The last
    // requested value must reach the stream even if intermediate values merge.
    for percent in 1..=76 {
        bar.request(&first, Action::MediaVolume(percent));
    }
    wait(|| bar.take().filter(|r| r.volume_percent == Some(76)));
    assert_eq!(stream_at("44100Hz", "First local", 76), index);
    for percent in 20..=58 {
        assert!(playback.send(Command::Volume(f64::from(percent) / 100.)));
    }
    wait(|| bar.take().filter(|r| r.volume_percent == Some(58)));
    assert_eq!(stream_at("44100Hz", "First local", 58), index);
    // External mixer changes after the initial session-manager restore
    // should still flow back to MPRIS.
    std::thread::sleep(Duration::from_millis(350));
    assert!(
        std::process::Command::new("pactl")
            .args(["set-sink-input-volume", &index.to_string(), "61%"])
            .status()
            .unwrap()
            .success()
    );
    first = wait(|| bar.take().filter(|r| r.volume_percent == Some(61)));
    assert_eq!(stream_at("44100Hz", "First local", 61), index);
    println!("local first track and artwork");
    bar.request(&first, Action::Media);
    first = wait(|| {
        bar.take()
            .filter(|r| r.title == "First local" && !r.playing)
    });
    let paused = wait(|| playback.take().filter(|s| s.status == Status::Paused));
    assert!(paused.started.is_none());
    let expected = first.seek_position(128).unwrap();
    bar.request(&first, Action::Seek(128));
    let seek = wait(|| playback.take().filter(|s| s.position == expected));
    assert_eq!(seek.position, expected);
    bar.request(&first, Action::Media);
    first = wait(|| bar.take().filter(|r| r.title == "First local" && r.playing));
    stream_at("44100Hz", "First local", 61);
    bar.request(&first, Action::Track(1));
    let second = wait(|| {
        bar.take()
            .filter(|r| r.title == "Second local" && r.playing)
    });
    assert!(second.previous);
    stream_at("48000Hz", "Second local", 61);
    bar.request(&second, Action::Track(-1));
    first = wait(|| bar.take().filter(|r| r.title == "First local" && r.playing));
    println!("spotify ready");
    let spotify = wait(|| {
        bar.take()
            .filter(|r| r.title == "Spotify track" && r.playing)
    });
    assert_ne!(spotify.owner, first.owner);
    println!("spotify selected");
    first = wait(|| bar.take().filter(|r| r.title == "First local" && r.playing));
    bar.request(&first, Action::Seek(250));
    let second = wait(|| {
        bar.take()
            .filter(|r| r.title == "Second local" && r.playing)
    });
    println!("automatic queue advancement");
    bar.request(&second, Action::Seek(250));
    wait(|| playback.take().filter(|s| s.status == Status::Stopped));
    wait(|| bar.take().filter(|r| r.owner.is_empty()));
    assert!(playback.send(Command::Play));
    let reading = wait(|| bar.take().filter(|r| r.playing && r.can_quit));
    bar.request(&reading, Action::MediaQuit);
    wait(|| playback.take().filter(|s| s.quit_requested));
    wait(|| bar.take().filter(|r| r.owner.is_empty()));
    println!("local playback complete");
}
