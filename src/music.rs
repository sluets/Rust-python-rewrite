//! Native music library and resident playback.
#![deny(unsafe_code)]
mod catalog;
mod import;
mod playback;
mod storage;
mod view;

use crate::input::{Editor, Key};
use catalog::Track;
use std::{
    collections::HashMap,
    hash::{BuildHasher, DefaultHasher, Hash, Hasher},
    io,
    os::{
        fd::AsRawFd,
        linux::net::SocketAddrExt,
        unix::ffi::OsStrExt,
        unix::net::{SocketAddr, UnixDatagram},
    },
    path::PathBuf,
    time::{Duration, Instant},
};
use storage::Session;

pub const APP_ID: &str = "hyprshell.music";
pub const WIDTH: i32 = 1180;
pub const HEIGHT: i32 = 700;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Select(usize),
    Search,
    Refresh,
    DismissMenu,
    PlaySelection,
    Transport,
    Previous,
    Next,
    Stop,
    Seek(u8),
    Volume(u8),
    Shuffle,
    Scrollbar,
}
#[derive(Clone, Debug)]
enum Row {
    Album { artist: String, album: String },
    Track { path: String },
}
impl Row {
    fn track(&self) -> Option<&str> {
        match self {
            Self::Track { path } => Some(path),
            _ => None,
        }
    }
}
struct ContextMenu {
    x: f32,
    y: f32,
    row: usize,
}

pub struct Player {
    root: PathBuf,
    database: PathBuf,
    instance: UnixDatagram,
    playback: Option<playback::Feed>,
    playback_state: playback::Snapshot,
    queue_revision: u64,
    playback_pending: bool,
    tracks: Vec<Track>,
    lookup: HashMap<String, usize>,
    saved: Session,
    rows: Vec<Row>,
    first: usize,
    selected: Option<usize>,
    last_click: Option<(usize, Instant)>,
    scroll_drag: Option<f32>,
    search: Editor,
    status: String,
    context: Option<ContextMenu>,
    importing: bool,
    progress: Option<(usize, usize)>,
    index_path: PathBuf,
    feed: import::Feed,
}

fn instance_address() -> io::Result<SocketAddr> {
    let mut hash = DefaultHasher::new();
    std::env::current_dir()?.hash(&mut hash);
    std::env::var_os("XDG_RUNTIME_DIR").hash(&mut hash);
    SocketAddr::from_abstract_name(format!("hyprshell-music-{:016x}", hash.finish()))
}

pub fn request_existing() -> io::Result<bool> {
    let socket = UnixDatagram::unbound()?;
    socket.set_nonblocking(true)?;
    match socket.send_to_addr(b"open", &instance_address()?) {
        Ok(_) => Ok(true),
        Err(error)
            if error.kind() == io::ErrorKind::ConnectionRefused
                || error.kind() == io::ErrorKind::NotFound =>
        {
            Ok(false)
        }
        Err(error) => Err(error),
    }
}

impl Player {
    pub fn open(root: Option<PathBuf>) -> io::Result<Self> {
        let default_root = PathBuf::from(
            std::env::var_os("HOME").ok_or_else(|| io::Error::other("HOME unavailable"))?,
        )
        .join("Music");
        let root = root
            .unwrap_or_else(|| default_root.clone())
            .canonicalize()?;
        let instance = UnixDatagram::bind_addr(&instance_address()?)?;
        let database = if default_root.canonicalize().ok().as_ref() == Some(&root) {
            PathBuf::from(".local-archive/music/library.sqlite3")
        } else {
            // Separate alternate collections without tying their saved identity to
            // Rust's implementation-specific hash algorithm.
            let key = root
                .as_os_str()
                .as_bytes()
                .iter()
                .fold(0xcbf29ce484222325u64, |hash, byte| {
                    (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
                });
            PathBuf::from(format!(".local-archive/music/library-{key:016x}.sqlite3"))
        };
        let mut player = Self::load(root, database, instance)?;
        let cache = std::env::current_dir()?.join("target/music-artwork");
        match playback::Feed::start(cache) {
            Ok(feed) => {
                player.playback = Some(feed);
                player.playback_command(playback::Command::Volume(
                    f64::from(player.saved.volume_percent.unwrap_or(100)) / 100.,
                ));
                player.sync_queue(false);
            }
            Err(error) => {
                player.status = format!("Playback unavailable: {error}");
                eprintln!("{}", player.status);
            }
        }
        Ok(player)
    }
    fn load(root: PathBuf, database: PathBuf, instance: UnixDatagram) -> io::Result<Self> {
        instance.set_nonblocking(true)?;
        let saved = storage::load(&database)?;
        let index_path = database.with_extension("index.sqlite3");
        let cached = match import::load(&index_path) {
            Ok(cached) => cached,
            Err(error) => {
                eprintln!("Music index unavailable: {error}");
                None
            }
        };
        let initial_volume = f64::from(saved.volume_percent.unwrap_or(100)) / 100.;
        let needs_import = cached.is_none();
        let tracks = cached.unwrap_or_default();
        let lookup = tracks
            .iter()
            .enumerate()
            .map(|(i, track)| (track.path.clone(), i))
            .collect();
        eprintln!("Music library: {} cached tracks", tracks.len());
        let mut player = Self {
            root,
            database,
            instance,
            playback: None,
            playback_state: playback::Snapshot {
                volume: initial_volume,
                ..Default::default()
            },
            queue_revision: 0,
            playback_pending: false,
            tracks,
            lookup,
            saved,
            rows: Vec::new(),
            first: 0,
            selected: None,
            last_click: None,
            scroll_drag: None,
            search: Default::default(),
            status: String::new(),
            context: None,
            importing: false,
            progress: None,
            index_path,
            feed: import::Feed::start()?,
        };
        let preferred = player.saved.selected.clone();
        player.rebuild(preferred);
        player.reveal(HEIGHT as f32);
        if needs_import {
            player.start_import();
        }
        Ok(player)
    }
    pub fn fd(&self) -> i32 {
        self.feed.fd()
    }
    pub fn playback_fd(&self) -> i32 {
        self.playback.as_ref().map_or(-1, playback::Feed::fd)
    }
    pub fn control_fd(&self) -> i32 {
        self.instance.as_raw_fd()
    }
    pub fn take_open(&self) -> bool {
        let mut bytes = [0; 16];
        let mut open = false;
        while let Ok(n) = self.instance.recv(&mut bytes) {
            open |= &bytes[..n] == b"open";
        }
        open
    }
    pub fn resident(&self) -> bool {
        self.playback_pending || self.playback_state.status != playback::Status::Stopped
    }
    pub fn playing(&self) -> bool {
        self.playback_state.status == playback::Status::Playing
    }
    pub fn quit_requested(&self) -> bool {
        self.playback_state.quit_requested
    }

    fn sync_queue(&mut self, start: bool) {
        let Some(feed) = &self.playback else {
            return;
        };
        let tracks = self
            .saved
            .queue
            .iter()
            .map(|path| {
                let track = self.track(path)?;
                Some(playback::Track {
                    path: self.root.join(&track.path),
                    title: track.title.clone(),
                    artist: track.artist.clone(),
                    album: track.album.clone(),
                    length: track
                        .duration
                        .map(|seconds| seconds.saturating_mul(1_000_000)),
                })
            })
            .collect();
        let revision = self.queue_revision.wrapping_add(1).max(1);
        if feed.send(playback::Command::Queue {
            revision,
            tracks,
            cursor: self.saved.queue_cursor,
            position: self.saved.position_us,
            start,
            shuffle: self.saved.shuffle,
        }) {
            self.queue_revision = revision;
            self.playback_pending = start || self.playback_pending;
        } else {
            self.status = "Playback worker unavailable".into();
        }
    }
    fn playback_command(&mut self, command: playback::Command) {
        if let Some(feed) = &self.playback {
            if feed.send(command) {
                self.playback_pending = true;
                return;
            }
            self.status = "Playback worker unavailable".into();
        }
    }
    pub fn take_playback(&mut self, height: f32) -> bool {
        let Some(feed) = self.playback.as_mut() else {
            return false;
        };
        let Some(snapshot) = feed.take() else {
            if feed.disconnected() {
                self.playback = None;
                self.playback_pending = false;
                self.playback_state.status = playback::Status::Stopped;
                self.playback_state.started = None;
                self.status = "Playback worker disconnected".into();
                return true;
            }
            return false;
        };
        if snapshot.revision != self.queue_revision {
            return false;
        }
        self.playback_pending = false;
        let previous_selection = self.saved.selected.clone();
        self.update_playback_selection(&snapshot, height);
        let position = snapshot.position_at(Instant::now());
        let volume = (snapshot.volume * 100.).round().clamp(0., 200.) as u16;
        let changed = self.saved.selected != previous_selection
            || self.saved.queue_cursor != snapshot.cursor
            || self.saved.position_us != position
            || self.saved.shuffle != snapshot.shuffle
            || self.saved.volume_percent != Some(volume);
        self.saved.queue_cursor = snapshot.cursor;
        self.saved.position_us = position;
        self.saved.shuffle = snapshot.shuffle;
        self.saved.volume_percent = Some(volume);
        if changed && let Err(error) = storage::save_playback(&self.database, &self.saved) {
            eprintln!("Music resume state: {error}");
        }
        if let Some(error) = &snapshot.error {
            self.status = error.clone();
        } else if snapshot.status != playback::Status::Stopped
            && (self.status.starts_with("Shuffle")
                || self.playback_state.error.as_deref() == Some(&self.status))
        {
            self.status.clear();
        }
        self.playback_state = snapshot;
        true
    }

    fn update_playback_selection(&mut self, snapshot: &playback::Snapshot, height: f32) {
        if snapshot.track_id == self.playback_state.track_id
            && snapshot.revision == self.playback_state.revision
        {
            return;
        }
        if snapshot.status == playback::Status::Stopped {
            return;
        }
        if let Some(path) = snapshot
            .cursor
            .and_then(|cursor| self.saved.queue.get(cursor))
        {
            self.saved.selected = Some(path.clone());
            if let Some(index) = self
                .rows
                .iter()
                .position(|row| row.track() == Some(path.as_str()))
            {
                self.selected = Some(index);
                self.last_click = None;
                self.context = None;
                self.reveal(height);
            }
        }
    }

    pub fn checkpoint_position(&mut self) {
        if self.playing() && self.playback_state.revision == self.queue_revision {
            let position = self.playback_state.position_at(Instant::now());
            if position != self.saved.position_us {
                self.saved.position_us = position;
                if let Err(error) = storage::save_resume(&self.database, position) {
                    eprintln!("Music resume checkpoint: {error}");
                }
            }
        }
    }

    fn start_import(&mut self) {
        if self.importing {
            return;
        }
        match self.feed.request(
            self.root.clone(),
            self.index_path.clone(),
            self.tracks.clone(),
        ) {
            Ok(()) => {
                self.importing = true;
                self.progress = None;
                self.status = String::new();
            }
            Err(error) => self.status = format!("Import failed: {error}"),
        }
    }
    pub fn take_import(&mut self, height: f32) -> bool {
        let Some(update) = self.feed.take() else {
            return false;
        };
        match update {
            import::Update::Progress { done, total } => self.progress = Some((done, total)),
            import::Update::Complete(result) => {
                self.importing = false;
                self.progress = None;
                match result {
                    Ok(result) => {
                        let preferred = self.selected_key().or_else(|| self.saved.selected.clone());
                        self.tracks = result.tracks;
                        self.lookup = self
                            .tracks
                            .iter()
                            .enumerate()
                            .map(|(index, track)| (track.path.clone(), index))
                            .collect();
                        self.context = None;
                        self.rebuild(preferred);
                        self.reveal(height);
                        self.sync_queue(false);
                        self.status = if result.skipped + result.untagged > 0 {
                            format!(
                                "{} indexed · {} without tags · {} skipped",
                                self.tracks.len(),
                                result.untagged,
                                result.skipped
                            )
                        } else {
                            String::new()
                        };
                        eprintln!(
                            "Music import complete: {} tracks, {} reused, {} without metadata, {} skipped",
                            self.tracks.len(),
                            result.reused,
                            result.untagged,
                            result.skipped
                        );
                    }
                    Err(error) => {
                        self.status = format!("Import failed: {error}");
                        eprintln!("Music import: {error}");
                    }
                }
            }
        }
        true
    }
    fn track(&self, path: &str) -> Option<&Track> {
        self.lookup.get(path).and_then(|&i| self.tracks.get(i))
    }
    fn selected_track(&self) -> Option<&str> {
        self.rows.get(self.selected?)?.track()
    }
    fn selected_key(&self) -> Option<String> {
        self.selected_track().map(str::to_owned)
    }
    fn rebuild(&mut self, preferred: Option<String>) {
        self.last_click = None;
        self.scroll_drag = None;
        let query = self.search.text.to_lowercase();
        let terms: Vec<_> = query.split_whitespace().collect();
        let mut rows = Vec::new();
        let mut folder: Option<&str> = None;
        for track in &self.tracks {
            if !terms.iter().all(|term| track.search.contains(term)) {
                continue;
            }
            if folder != Some(&track.folder) {
                rows.push(Row::Album {
                    artist: track.folder_artist.clone(),
                    album: track.album.clone(),
                });
                folder = Some(&track.folder);
            }
            rows.push(Row::Track {
                path: track.path.clone(),
            });
        }
        self.selected = preferred
            .as_deref()
            .and_then(|path| rows.iter().position(|row| row.track() == Some(path)))
            .or_else(|| rows.iter().position(|row| row.track().is_some()));
        self.rows = rows;
        self.first = self.first.min(self.rows.len().saturating_sub(1));
    }
    fn save_edit(&mut self, before: Session, message: &str) -> bool {
        self.save_playback_edit(before, message, false)
    }
    fn save_playback_edit(&mut self, before: Session, message: &str, start: bool) -> bool {
        if let Some(path) = self.selected_key() {
            self.saved.selected = Some(path);
        }
        if let Err(error) = storage::save(&self.database, &self.saved) {
            self.saved = before;
            self.status = format!("Could not save: {error}");
            eprintln!("Music playback selection: {error}");
            return false;
        }
        self.status = message.into();
        if start
            || before.queue != self.saved.queue
            || before.queue_cursor != self.saved.queue_cursor
        {
            self.sync_queue(start);
        } else if before.shuffle != self.saved.shuffle {
            self.playback_command(playback::Command::Shuffle(self.saved.shuffle));
        }
        true
    }
    pub fn finish(&mut self) {
        let selected = self.selected_key();
        if selected.is_some() {
            self.saved.selected = selected;
        }
        if self.playback_state.status != playback::Status::Stopped {
            self.saved.position_us = self.playback_state.position_at(Instant::now());
        }
        if let Err(error) = storage::save(&self.database, &self.saved) {
            eprintln!("Music selection: {error}");
        }
    }
    fn prepare_playback(&mut self) {
        let Some(selected) = self.selected else {
            return;
        };
        let mut queue = Vec::new();
        let mut cursor = None;
        for (index, row) in self.rows.iter().enumerate() {
            if let Some(path) = row.track()
                && self.track(path).is_some()
            {
                if index == selected {
                    cursor = Some(queue.len());
                }
                queue.push(path.to_owned());
            }
        }
        let Some(mut cursor) = cursor else {
            return;
        };
        if self.saved.shuffle {
            queue.swap(0, cursor);
            let random = std::collections::hash_map::RandomState::new();
            for index in (2..queue.len()).rev() {
                let other = 1 + (random.hash_one(index) % index as u64) as usize;
                queue.swap(index, other);
            }
            cursor = 0;
        }
        let before = self.saved.clone();
        self.saved.queue = queue;
        self.saved.queue_cursor = Some(cursor);
        self.saved.position_us = 0;
        self.save_playback_edit(before, "", true);
    }

    pub(crate) fn start_scrollbar_drag(&mut self, y: f32, width: f32, height: f32) -> bool {
        let Some(bar) = view::scrollbar(width, height, self.rows.len(), self.first) else {
            return false;
        };
        let offset = if (bar.thumb.1..=bar.thumb.1 + bar.thumb.3).contains(&y) {
            y - bar.thumb.1
        } else {
            bar.thumb.3 * 0.5
        };
        self.scroll_drag = Some(offset);
        self.last_click = None;
        self.drag_scrollbar(y, width, height);
        true
    }
    pub(crate) fn drag_scrollbar(&mut self, y: f32, width: f32, height: f32) -> bool {
        let Some(offset) = self.scroll_drag else {
            return false;
        };
        if let Some(bar) = view::scrollbar(width, height, self.rows.len(), self.first) {
            self.first = bar.row_at(y, offset);
        }
        true
    }
    pub(crate) fn end_scrollbar_drag(&mut self) -> bool {
        self.scroll_drag.take().is_some()
    }

    pub(crate) fn right_click(&mut self, action: Option<Action>, x: f32, y: f32, _height: f32) {
        self.last_click = None;
        if self.context.take().is_some() {
            return;
        }
        if let Some(Action::Select(index)) = action
            && self
                .rows
                .get(index)
                .is_some_and(|row| row.track().is_some())
        {
            self.selected = Some(index);
            self.context = Some(ContextMenu { x, y, row: index });
        }
    }
    pub(crate) fn click(&mut self, action: Action, _height: f32) {
        if !matches!(action, Action::Select(_)) {
            self.last_click = None;
        }
        if let Some(menu) = self.context.take()
            && action == Action::PlaySelection
        {
            self.selected = Some(menu.row);
        }
        match action {
            Action::Select(index)
                if self
                    .rows
                    .get(index)
                    .is_some_and(|row| row.track().is_some()) =>
            {
                self.selected = Some(index);
                let now = Instant::now();
                if self.last_click.is_some_and(|(previous, time)| {
                    previous == index && now.duration_since(time) <= Duration::from_millis(350)
                }) {
                    self.last_click = None;
                    self.prepare_playback();
                } else {
                    self.last_click = Some((index, now));
                }
            }
            Action::PlaySelection => {
                self.last_click = None;
                self.prepare_playback();
            }
            Action::Transport => {
                if self.saved.queue.is_empty()
                    || (self.playback_state.status == playback::Status::Stopped
                        && self.selected_track().is_some_and(|path| {
                            self.saved
                                .queue_cursor
                                .and_then(|i| self.saved.queue.get(i))
                                .is_none_or(|current| current != path)
                        }))
                {
                    self.prepare_playback();
                } else {
                    self.playback_command(playback::Command::Toggle);
                }
            }
            Action::Previous => self.playback_command(playback::Command::Previous),
            Action::Next => self.playback_command(playback::Command::Next),
            Action::Stop => self.playback_command(playback::Command::Stop),
            Action::Volume(value) => {
                self.playback_command(playback::Command::Volume(f64::from(value.min(100)) / 100.))
            }
            Action::Seek(percent) => {
                if let Some(length) = self
                    .playback_state
                    .track
                    .as_ref()
                    .and_then(|track| track.length)
                {
                    let position = length.saturating_mul(u64::from(percent)) / 100;
                    self.playback_command(playback::Command::SetPosition(
                        self.playback_state.object_path(),
                        position.min(i64::MAX as u64) as i64,
                    ));
                }
            }
            Action::Shuffle => {
                let before = self.saved.clone();
                self.saved.shuffle = !self.saved.shuffle;
                let message = if self.saved.shuffle {
                    "Shuffle on"
                } else {
                    "Shuffle off"
                };
                self.save_edit(before, message);
            }
            Action::Search | Action::DismissMenu => (),
            Action::Refresh => self.start_import(),
            _ => (),
        }
    }
    fn reveal(&mut self, height: f32) {
        let capacity = view::capacity(height);
        if let Some(index) = self.selected {
            if index < self.first {
                self.first = index;
            }
            if index >= self.first + capacity {
                self.first = index.saturating_sub(capacity - 1);
            }
        }
        self.first = self.first.min(self.rows.len().saturating_sub(capacity));
    }
    pub fn key(&mut self, key: Key, height: f32) -> bool {
        self.last_click = None;
        if key == Key::Escape {
            if self.context.take().is_some() {
                return false;
            }
            return true;
        }
        if self.context.is_some() {
            return false;
        }
        match key {
            Key::Enter => self.prepare_playback(),
            Key::Up | Key::Down | Key::PageUp | Key::PageDown => {
                let direction = if matches!(key, Key::Up | Key::PageUp) {
                    -1
                } else {
                    1
                };
                let distance = if matches!(key, Key::PageUp | Key::PageDown) {
                    view::capacity(height)
                } else {
                    1
                };
                if let Some(current) = self.selected {
                    let mut index = current;
                    for _ in 0..distance {
                        let next = if direction > 0 {
                            (index + 1..self.rows.len()).find(|&i| self.rows[i].track().is_some())
                        } else {
                            (0..index).rev().find(|&i| self.rows[i].track().is_some())
                        };
                        if let Some(next) = next {
                            index = next;
                        } else {
                            break;
                        }
                    }
                    self.selected = Some(index);
                    self.reveal(height);
                }
            }
            _ => {
                if self.search.edit(key) {
                    self.first = 0;
                    let current = self
                        .saved
                        .queue_cursor
                        .and_then(|cursor| self.saved.queue.get(cursor))
                        .cloned();
                    self.rebuild(current);
                    self.reveal(height);
                }
            }
        }
        false
    }
    pub fn scroll(&mut self, steps: isize, height: f32) {
        self.last_click = None;
        if self.context.is_none() {
            self.first = self
                .first
                .saturating_add_signed(steps)
                .min(self.rows.len().saturating_sub(view::capacity(height)));
        }
    }
}

#[test]
fn filtered_playback_queue_shuffle_and_scrollbar_use_visible_results() {
    use std::fs;
    let directory = std::env::current_dir()
        .unwrap()
        .join("target")
        .join(format!("music-playback-test-{}", std::process::id()));
    let root = directory.join("Music");
    let face = root.join("Face to Face/Album");
    fs::create_dir_all(&face).unwrap();
    fs::create_dir_all(root.join("Other Band/Album")).unwrap();
    for name in ["01 One.mp3", "02 Two.mp3", "03 Three.mp3"] {
        fs::write(face.join(name), []).unwrap();
    }
    fs::write(root.join("Other Band/Album/Another.mp3"), []).unwrap();
    let database = directory.join("library.sqlite3");
    let mut player =
        Player::load(root, database.clone(), UnixDatagram::unbound().unwrap()).unwrap();
    let height = HEIGHT as f32;
    let deadline = Instant::now() + Duration::from_secs(10);
    while player.importing {
        assert!(Instant::now() < deadline, "music import timed out");
        player.take_import(height);
        std::thread::sleep(Duration::from_millis(10));
    }
    for ch in "face to face".chars() {
        player.key(Key::Text(ch), height);
    }
    let expected: Vec<_> = ["01 One.mp3", "02 Two.mp3", "03 Three.mp3"]
        .map(|name| format!("Face to Face/Album/{name}"))
        .into();
    player.click(Action::Select(2), height);
    player.key(Key::Enter, height);
    assert_eq!(player.saved.queue, expected);
    assert_eq!(player.saved.queue_cursor, Some(1));
    player.click(Action::Shuffle, height);
    player.click(Action::PlaySelection, height);
    assert!(player.saved.shuffle);
    assert_eq!(player.saved.queue_cursor, Some(0));
    assert_eq!(player.saved.queue[0], expected[1]);
    let mut actual = player.saved.queue.clone();
    actual.sort();
    let mut expected_sorted = expected.clone();
    expected_sorted.sort();
    assert_eq!(actual, expected_sorted);
    let restored = storage::load(&database).unwrap();
    assert_eq!(restored.queue, player.saved.queue);
    assert_eq!(restored.queue_cursor, Some(0));
    assert!(restored.shuffle);
    // A playback publication selects the new visible library row, while
    // the active playback order remains the snapshot of the original search.
    let next = playback::Snapshot {
        track: Some(playback::Track {
            path: player.root.join(&player.saved.queue[1]),
            artist: "Face to Face".into(),
            title: "Current Song".into(),
            album: "Album".into(),
            length: Some(120_000_000),
        }),
        volume: 0.61,
        revision: 1,
        track_id: 2,
        cursor: Some(1),
        status: playback::Status::Playing,
        ..Default::default()
    };
    let next_path = player.saved.queue[1].clone();
    player.update_playback_selection(&next, height);
    assert_eq!(player.selected_track(), Some(next_path.as_str()));
    player.saved.queue_cursor = next.cursor;
    player.playback_state = next;
    let config = crate::config::Config::fixture();
    let scene = player.scene(
        945.,
        502.,
        &config.theme,
        crate::widgets::Pointer::default(),
        true,
    );
    assert!(scene.paint.iter().any(|paint| matches!(
        paint, crate::widgets::Paint::LeftLabel(_, label, ..) if label == "Face to Face - Current Song"
    )));
    assert!(
        scene
            .sliders
            .iter()
            .any(|(_, _, _, action)| action(61) == crate::state::Action::Music(Action::Volume(61)))
    );
    assert!(scene.hits.iter().all(|(bounds, _)| bounds.0 >= 0.
        && bounds.1 >= 0.
        && bounds.0 + bounds.2 <= 945.
        && bounds.1 + bounds.3 <= 502.));
    for ch in " other".chars() {
        player.key(Key::Text(ch), height);
    }
    assert_eq!(player.saved.queue.len(), 3);
    assert!(player.rows.is_empty());
    player.key(Key::Clear, height);
    assert!(player.rows.len() > 3);
    assert_eq!(player.saved.queue.len(), 3);
    assert_eq!(player.selected_track(), Some(next_path.as_str()));
    // Legacy named lists survive the simplified library and playback-state updates.
    player.saved.playlists.push(storage::Playlist {
        id: 1,
        name: "Legacy".into(),
        tracks: vec![expected[0].clone()],
    });
    storage::save(&database, &player.saved).unwrap();
    player.saved.volume_percent = Some(61);
    storage::save_playback(&database, &player.saved).unwrap();
    assert_eq!(storage::load(&database).unwrap(), player.saved);
    // Starting from an unfiltered library includes every track.
    player.click(Action::PlaySelection, height);
    assert_eq!(player.saved.queue.len(), 4);
    player.rows = vec![
        Row::Track {
            path: expected[0].clone(),
        };
        10_000
    ];
    player.first = 0;
    let width = WIDTH as f32;
    let bar = view::scrollbar(width, height, player.rows.len(), 0).unwrap();
    assert_eq!(bar.row_at(bar.track.1, 0.), 0);
    let config = crate::config::Config::fixture();
    let scene = player.scene(
        width,
        height,
        &config.theme,
        crate::widgets::Pointer::default(),
        true,
    );
    assert_eq!(
        scene.hit(bar.track.0 + 4., bar.track.1 + 10.),
        Some(crate::state::Action::Music(Action::Scrollbar))
    );
    assert!(player.start_scrollbar_drag(bar.track.1 + bar.track.3, width, height));
    assert_eq!(player.first, player.rows.len() - view::capacity(height));
    assert!(player.drag_scrollbar(bar.track.1, width, height));
    assert_eq!(player.first, 0);
    assert!(player.end_scrollbar_drag());
    assert!(!player.drag_scrollbar(bar.track.1, width, height));
    drop(player);
    fs::remove_dir_all(directory).unwrap();
}
