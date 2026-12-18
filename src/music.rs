//! Standalone native music library and playlist manager. Playback is a later phase.
#![forbid(unsafe_code)]
mod catalog;
mod import;
mod storage;
mod view;

use crate::input::{Editor, Key};
use catalog::Track;
use std::{
    collections::HashMap,
    hash::{BuildHasher, DefaultHasher, Hash, Hasher},
    io,
    os::{
        linux::net::SocketAddrExt,
        unix::ffi::OsStrExt,
        unix::net::{SocketAddr, UnixDatagram},
    },
    path::PathBuf,
    time::{Duration, Instant},
};
use storage::{Playlist, Session};

pub const APP_ID: &str = "hyprshell.music";
pub const WIDTH: i32 = 1180;
pub const HEIGHT: i32 = 700;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Library,
    Queue,
    Playlist(u64),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Mode(Mode),
    Select(usize),
    Search,
    NewPlaylist,
    RenamePlaylist,
    CommitName,
    Cancel,
    DeletePlaylist,
    ConfirmDelete,
    AddQueue,
    AddPlaylist,
    Destination(u64),
    Remove,
    Move(i32),
    Refresh,
    DismissMenu,
    NewDestination,
    NameField,
    TabScroll(usize),
    PlaySelection,
    Shuffle,
    Scrollbar,
}
#[derive(Clone, Debug)]
enum Row {
    Album {
        artist: String,
        album: String,
    },
    Track {
        path: String,
        position: Option<usize>,
    },
}
impl Row {
    fn track(&self) -> Option<(&str, Option<usize>)> {
        match self {
            Self::Track { path, position } => Some((path, *position)),
            _ => None,
        }
    }
}
struct NameEdit {
    id: Option<u64>,
    editor: Editor,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum MenuKind {
    Track,
    Destinations,
    Playlist,
}
struct ContextMenu {
    x: f32,
    y: f32,
    kind: MenuKind,
    first: usize,
}

pub struct Player {
    root: PathBuf,
    database: PathBuf,
    _instance: UnixDatagram,
    tracks: Vec<Track>,
    lookup: HashMap<String, usize>,
    saved: Session,
    mode: Mode,
    rows: Vec<Row>,
    first: usize,
    selected: Option<usize>,
    last_click: Option<(usize, Instant)>,
    scroll_drag: Option<f32>,
    search: Editor,
    name: Option<NameEdit>,
    pending_add: Option<String>,
    confirm_delete: bool,
    playlist_first: usize,
    status: String,
    context: Option<ContextMenu>,
    importing: bool,
    progress: Option<(usize, usize)>,
    index_path: PathBuf,
    feed: import::Feed,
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
        // One manager per checkout avoids lost playlist edits between windows.
        let mut hash = DefaultHasher::new();
        std::env::current_dir()?.hash(&mut hash);
        std::env::var_os("XDG_RUNTIME_DIR").hash(&mut hash);
        let address =
            SocketAddr::from_abstract_name(format!("hyprshell-music-{:016x}", hash.finish()))?;
        let instance = UnixDatagram::bind_addr(&address)?;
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
        Self::load(root, database, instance)
    }
    fn load(root: PathBuf, database: PathBuf, instance: UnixDatagram) -> io::Result<Self> {
        let saved = storage::load(&database)?;
        let index_path = database.with_extension("index.sqlite3");
        let cached = match import::load(&index_path) {
            Ok(cached) => cached,
            Err(error) => {
                eprintln!("Music index unavailable: {error}");
                None
            }
        };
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
            _instance: instance,
            tracks,
            lookup,
            saved,
            mode: Mode::Library,
            rows: Vec::new(),
            first: 0,
            selected: None,
            last_click: None,
            scroll_drag: None,
            search: Default::default(),
            name: None,
            pending_add: None,
            confirm_delete: false,
            playlist_first: 0,
            status: String::new(),
            context: None,
            importing: false,
            progress: None,
            index_path,
            feed: import::Feed::start()?,
        };
        let preferred = player.saved.selected.clone().map(|path| (path, None));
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
                        let preferred = self
                            .selected_key()
                            .or_else(|| self.saved.selected.clone().map(|path| (path, None)));
                        self.tracks = result.tracks;
                        self.lookup = self
                            .tracks
                            .iter()
                            .enumerate()
                            .map(|(index, track)| (track.path.clone(), index))
                            .collect();
                        self.context = None;
                        if self.name.is_none() {
                            self.pending_add = None;
                        }
                        self.rebuild(preferred);
                        self.reveal(height);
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
    fn selected_track(&self) -> Option<(&str, Option<usize>)> {
        self.rows.get(self.selected?)?.track()
    }
    fn selected_key(&self) -> Option<(String, Option<usize>)> {
        self.selected_track()
            .map(|(path, position)| (path.to_owned(), position))
    }
    fn playlist(&self, id: u64) -> Option<&Playlist> {
        self.saved.playlists.iter().find(|list| list.id == id)
    }
    fn active_tracks(&self) -> Option<&[String]> {
        match self.mode {
            Mode::Library => None,
            Mode::Queue => Some(&self.saved.queue),
            Mode::Playlist(id) => self.playlist(id).map(|list| list.tracks.as_slice()),
        }
    }
    fn active_tracks_mut(&mut self) -> Option<&mut Vec<String>> {
        match self.mode {
            Mode::Library => None,
            Mode::Queue => Some(&mut self.saved.queue),
            Mode::Playlist(id) => self
                .saved
                .playlists
                .iter_mut()
                .find(|list| list.id == id)
                .map(|list| &mut list.tracks),
        }
    }
    fn matches(&self, track: &Track, terms: &[&str]) -> bool {
        terms.iter().all(|term| track.search.contains(term))
    }
    fn rebuild(&mut self, preferred: Option<(String, Option<usize>)>) {
        self.last_click = None;
        self.scroll_drag = None;
        let query = self.search.text.to_lowercase();
        let terms: Vec<_> = query.split_whitespace().collect();
        let mut rows = Vec::new();
        if self.mode == Mode::Library {
            let mut folder: Option<&str> = None;
            for track in &self.tracks {
                if !self.matches(track, &terms) {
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
                    position: None,
                });
            }
        } else if let Some(tracks) = self.active_tracks() {
            for (position, path) in tracks.iter().enumerate() {
                let matches = self.track(path).map_or_else(
                    || terms.iter().all(|term| path.to_lowercase().contains(term)),
                    |track| self.matches(track, &terms),
                );
                if matches {
                    rows.push(Row::Track {
                        path: path.clone(),
                        position: Some(position),
                    });
                }
            }
        }
        self.selected = preferred
            .as_ref()
            .and_then(|(path, position)| {
                rows.iter()
                    .position(|row| row.track() == Some((path.as_str(), *position)))
            })
            .or_else(|| rows.iter().position(|row| row.track().is_some()));
        self.rows = rows;
        self.first = self.first.min(self.rows.len().saturating_sub(1));
    }
    fn change_mode(&mut self, mode: Mode, height: f32) {
        if self.mode == mode {
            return;
        }
        self.mode = mode;
        self.search = Default::default();
        self.first = 0;
        self.name = None;
        self.pending_add = None;
        self.confirm_delete = false;
        self.context = None;
        self.rebuild(None);
        self.reveal(height);
    }
    fn save_edit(&mut self, before: Session, message: &str) -> bool {
        if let Some((path, _)) = self.selected_key() {
            self.saved.selected = Some(path);
        }
        if let Err(error) = storage::save(&self.database, &self.saved) {
            self.saved = before;
            self.status = format!("Could not save: {error}");
            eprintln!("Music playlists: {error}");
            return false;
        }
        self.status = message.into();
        true
    }
    pub fn finish(&mut self) {
        let selected = self.selected_key().map(|(path, _)| path);
        if selected.is_some() && self.saved.selected != selected {
            self.saved.selected = selected;
            if let Err(error) = storage::save(&self.database, &self.saved) {
                eprintln!("Music selection: {error}");
            }
        }
    }
    fn commit_name(&mut self, height: f32) {
        let Some(edit) = &self.name else {
            return;
        };
        let name = edit.editor.text.trim().to_owned();
        if name.is_empty() {
            self.status = "Enter a playlist name".into();
            return;
        }
        if self
            .saved
            .playlists
            .iter()
            .any(|list| Some(list.id) != edit.id && list.name.eq_ignore_ascii_case(&name))
        {
            self.status = "A playlist with that name already exists".into();
            return;
        }
        let before = self.saved.clone();
        let id = edit.id.unwrap_or_else(|| {
            self.saved
                .playlists
                .iter()
                .map(|list| list.id)
                .max()
                .unwrap_or(0)
                + 1
        });
        if let Some(list) = self.saved.playlists.iter_mut().find(|list| list.id == id) {
            list.name = name;
        } else {
            self.saved.playlists.push(Playlist {
                id,
                name,
                tracks: Vec::new(),
            });
        }
        if let Some(path) = self.pending_add.as_ref()
            && let Some(list) = self.saved.playlists.iter_mut().find(|list| list.id == id)
            && !list.tracks.contains(path)
        {
            list.tracks.push(path.clone());
        }
        if self.save_edit(before, "Playlist saved") {
            self.pending_add = None;
            self.name = None;
            self.change_mode(Mode::Playlist(id), height);
        }
    }
    fn prepare_playback(&mut self, height: f32) {
        let Some(selected) = self.selected else {
            return;
        };
        let mut queue = Vec::new();
        let mut cursor = None;
        for (index, row) in self.rows.iter().enumerate() {
            if let Some((path, _)) = row.track()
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
        let count = queue.len();
        self.saved.queue = queue;
        self.saved.queue_cursor = Some(cursor);
        let message = format!("Queue ready · {count} tracks");
        if self.save_edit(before, &message) && self.mode == Mode::Queue {
            let preferred = self
                .saved
                .queue
                .get(cursor)
                .cloned()
                .map(|path| (path, Some(cursor)));
            self.rebuild(preferred);
            self.reveal(height);
        }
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

    pub(crate) fn right_click(&mut self, action: Option<Action>, x: f32, y: f32, height: f32) {
        self.last_click = None;
        self.pending_add = None;
        if self.context.is_some() {
            self.context = None;
            return;
        }
        if self.name.is_some() || self.confirm_delete {
            return;
        }
        let kind = match action {
            Some(Action::Select(index))
                if self
                    .rows
                    .get(index)
                    .is_some_and(|row| row.track().is_some()) =>
            {
                self.selected = Some(index);
                MenuKind::Track
            }
            Some(Action::Mode(Mode::Playlist(id))) => {
                self.change_mode(Mode::Playlist(id), height);
                MenuKind::Playlist
            }
            _ => return,
        };
        self.context = Some(ContextMenu {
            x,
            y,
            kind,
            first: 0,
        });
    }
    pub(crate) fn click(&mut self, action: Action, height: f32) {
        if !matches!(action, Action::Select(_)) {
            self.last_click = None;
        }
        if !matches!(
            action,
            Action::AddPlaylist | Action::Destination(_) | Action::NewDestination
        ) {
            self.context = None;
        }
        match action {
            Action::Mode(mode) => self.change_mode(mode, height),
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
                    self.prepare_playback(height);
                } else {
                    self.last_click = Some((index, now));
                }
            }
            Action::PlaySelection => {
                self.last_click = None;
                self.prepare_playback(height);
            }
            Action::Shuffle => {
                let before = self.saved.clone();
                self.saved.shuffle = !self.saved.shuffle;
                let message = if self.saved.shuffle {
                    "Shuffle on · next playback queue"
                } else {
                    "Shuffle off"
                };
                self.save_edit(before, message);
            }
            Action::Search => self.name = None,
            Action::DismissMenu => {
                self.context = None;
                self.pending_add = None;
            }
            Action::TabScroll(first) => {
                self.playlist_first = first.min(self.saved.playlists.len().saturating_sub(1));
            }
            Action::NewDestination => {
                self.context = None;
                self.name = Some(NameEdit {
                    id: None,
                    editor: Default::default(),
                });
            }
            Action::NewPlaylist => {
                self.confirm_delete = false;
                self.pending_add = None;
                self.name = Some(NameEdit {
                    id: None,
                    editor: Default::default(),
                });
            }
            Action::RenamePlaylist => {
                if let Mode::Playlist(id) = self.mode
                    && let Some(list) = self.playlist(id)
                {
                    self.name = Some(NameEdit {
                        id: Some(id),
                        editor: Editor {
                            text: list.name.clone(),
                            caret: list.name.len(),
                            all: true,
                        },
                    });
                }
            }
            Action::CommitName => self.commit_name(height),
            Action::Cancel => {
                self.name = None;
                self.pending_add = None;
                self.confirm_delete = false;
            }
            Action::DeletePlaylist => {
                self.confirm_delete = matches!(self.mode, Mode::Playlist(_));
                self.name = None;
            }
            Action::ConfirmDelete => {
                if self.confirm_delete
                    && let Mode::Playlist(id) = self.mode
                {
                    let before = self.saved.clone();
                    self.saved.playlists.retain(|list| list.id != id);
                    if self.save_edit(before, "Playlist deleted") {
                        self.change_mode(Mode::Library, height);
                    }
                    self.confirm_delete = false;
                }
            }
            Action::AddQueue => {
                if let Some((path, _)) = self.selected_key()
                    && self.track(&path).is_some()
                {
                    let before = self.saved.clone();
                    self.saved.queue.push(path);
                    self.save_edit(before, "Added to queue");
                    if self.mode == Mode::Queue {
                        let key = self.selected_key();
                        self.rebuild(key);
                    }
                }
            }
            Action::AddPlaylist => {
                if let Some((path, _)) = self.selected_key()
                    && self.track(&path).is_some()
                {
                    self.pending_add = Some(path);
                    self.name = None;
                    self.confirm_delete = false;
                    if let Some(menu) = &mut self.context {
                        menu.kind = MenuKind::Destinations;
                        menu.first = 0;
                    }
                }
            }
            Action::Destination(id) => {
                if let Some(path) = self.pending_add.clone() {
                    let before = self.saved.clone();
                    if let Some(list) = self.saved.playlists.iter_mut().find(|list| list.id == id) {
                        if list.tracks.contains(&path) {
                            self.status = "Track already in playlist".into();
                        } else {
                            list.tracks.push(path);
                            self.save_edit(before, "Added to playlist");
                        }
                        self.pending_add = None;
                        self.context = None;
                        if self.mode == Mode::Playlist(id) {
                            let key = self.selected_key();
                            self.rebuild(key);
                        }
                    }
                }
            }
            Action::Remove | Action::Move(_) => {
                if let Some((path, Some(position))) = self.selected_key() {
                    let before = self.saved.clone();
                    let Some(tracks) = self.active_tracks_mut() else {
                        return;
                    };
                    if position >= tracks.len() {
                        return;
                    }
                    let next = match action {
                        Action::Remove => {
                            tracks.remove(position);
                            let next = position.min(tracks.len().saturating_sub(1));
                            tracks.get(next).cloned().map(|path| (path, Some(next)))
                        }
                        Action::Move(delta) => {
                            let dest = position
                                .saturating_add_signed(delta as isize)
                                .min(tracks.len() - 1);
                            tracks.swap(position, dest);
                            Some((path, Some(dest)))
                        }
                        _ => unreachable!(),
                    };
                    if self.mode == Mode::Queue {
                        self.saved.queue_cursor = before.queue_cursor.and_then(|cursor| {
                            if self.saved.queue.is_empty() {
                                return None;
                            }
                            Some(match action {
                                Action::Remove if cursor > position => cursor - 1,
                                Action::Remove if cursor == position => {
                                    position.min(self.saved.queue.len() - 1)
                                }
                                Action::Move(delta) => {
                                    let dest = position
                                        .saturating_add_signed(delta as isize)
                                        .min(self.saved.queue.len() - 1);
                                    if cursor == position {
                                        dest
                                    } else if cursor == dest {
                                        position
                                    } else {
                                        cursor
                                    }
                                }
                                _ => cursor,
                            })
                        });
                    }
                    if self.save_edit(
                        before,
                        if action == Action::Remove {
                            "Removed from list"
                        } else {
                            "Track moved"
                        },
                    ) {
                        self.rebuild(next);
                        self.reveal(height);
                    }
                }
            }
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
        if let Some(edit) = &mut self.name {
            match key {
                Key::Escape => {
                    self.name = None;
                    self.pending_add = None;
                }
                Key::Enter => self.commit_name(height),
                _ => {
                    edit.editor.edit(key);
                }
            }
            return false;
        }
        if key == Key::Escape {
            if self.context.is_some() {
                self.click(Action::DismissMenu, height);
                return false;
            }
            if self.pending_add.is_some() || self.confirm_delete {
                self.click(Action::Cancel, height);
                return false;
            }
            return true;
        }
        if self.context.is_some() {
            return false;
        }
        match key {
            Key::Enter => self.prepare_playback(height),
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
                    self.pending_add = None;
                    self.rebuild(None);
                }
            }
        }
        false
    }
    pub fn scroll(&mut self, steps: isize, y: f32, width: f32, height: f32) {
        self.last_click = None;
        if let Some(menu) = &mut self.context {
            if menu.kind == MenuKind::Destinations {
                menu.first = menu.first.saturating_add_signed(steps).min(
                    self.saved
                        .playlists
                        .len()
                        .saturating_add(1)
                        .saturating_sub(view::menu_capacity(height)),
                );
            }
            return;
        }
        if y < view::TAB_HEIGHT {
            self.playlist_first = self.playlist_first.saturating_add_signed(steps).min(
                self.saved
                    .playlists
                    .len()
                    .saturating_sub(view::tab_capacity(width)),
            );
        } else {
            self.first = self
                .first
                .saturating_add_signed(steps)
                .min(self.rows.len().saturating_sub(view::capacity(height)));
        }
    }
}

#[test]
fn playlists_and_queue_manage_real_paths_and_restore_order() {
    use std::fs;
    let directory = std::env::current_dir()
        .unwrap()
        .join("target")
        .join(format!("music-model-test-{}", std::process::id()));
    let root = directory.join("Music");
    let album = root.join("Artist/Album");
    fs::create_dir_all(&album).unwrap();
    for name in [
        "02 Second.mp3",
        "01 First.mp3",
        "03 Third.FLAC",
        "ignored.txt",
    ] {
        fs::write(album.join(name), []).unwrap();
    }
    let database = directory.join("library.sqlite3");
    let mut player = Player::load(
        root.clone(),
        database.clone(),
        UnixDatagram::unbound().unwrap(),
    )
    .unwrap();
    let height = HEIGHT as f32;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while player.importing {
        assert!(
            std::time::Instant::now() < deadline,
            "music import timed out"
        );
        player.take_import(height);
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let config = crate::config::Config::fixture();
    let click = |player: &mut Player, action: Action| {
        let scene = player.scene(
            WIDTH as f32,
            height,
            &config.theme,
            crate::widgets::Pointer::default(),
            true,
        );
        let target = crate::state::Action::Music(action);
        let bounds = scene
            .hits
            .iter()
            .find(|(_, candidate)| *candidate == target)
            .expect("visible music action")
            .0;
        assert_eq!(
            scene.hit(bounds.0 + bounds.2 / 2., bounds.1 + bounds.3 / 2.),
            Some(target)
        );
        player.click(action, height);
    };
    let context = |player: &mut Player, action: Action| {
        let scene = player.scene(
            WIDTH as f32,
            height,
            &config.theme,
            crate::widgets::Pointer::default(),
            true,
        );
        let target = crate::state::Action::Music(action);
        let bounds = scene
            .hits
            .iter()
            .find(|(_, candidate)| *candidate == target)
            .expect("right-click target")
            .0;
        player.right_click(
            Some(action),
            bounds.0 + bounds.2 / 2.,
            bounds.1 + bounds.3 / 2.,
            height,
        );
        assert!(player.context.is_some());
    };
    let small = player.scene(
        945.,
        502.,
        &config.theme,
        crate::widgets::Pointer::default(),
        true,
    );
    assert!(small.hits.iter().all(|(bounds, _)| bounds.0 >= 0.
        && bounds.1 >= 0.
        && bounds.0 + bounds.2 <= 945.
        && bounds.1 + bounds.3 <= 502.));
    assert_eq!(player.tracks.len(), 3);
    assert!(
        matches!(&player.rows[0], Row::Album { artist, album } if artist == "Artist" && album == "Album")
    );
    let first = "Artist/Album/01 First.mp3";
    let second = "Artist/Album/02 Second.mp3";
    assert_eq!(player.selected_track().unwrap().0, first);
    click(&mut player, Action::NewPlaylist);
    for ch in "Work Mix".chars() {
        player.key(Key::Text(ch), height);
    }
    player.key(Key::Enter, height);
    let id = player.saved.playlists[0].id;
    assert_eq!(player.mode, Mode::Playlist(id));
    click(&mut player, Action::Mode(Mode::Library));
    for row in [1, 2] {
        context(&mut player, Action::Select(row));
        click(&mut player, Action::AddPlaylist);
        click(&mut player, Action::Destination(id));
        context(&mut player, Action::Select(row));
        click(&mut player, Action::AddQueue);
    }
    assert_eq!(player.saved.playlists[0].tracks, [first, second]);
    click(&mut player, Action::Mode(Mode::Playlist(id)));
    context(&mut player, Action::Select(1));
    click(&mut player, Action::Move(-1));
    assert_eq!(player.saved.playlists[0].tracks, [second, first]);
    context(&mut player, Action::Mode(Mode::Playlist(id)));
    click(&mut player, Action::RenamePlaylist);
    player.key(Key::Clear, height);
    for ch in "Home Mix".chars() {
        player.key(Key::Text(ch), height);
    }
    player.key(Key::Enter, height);
    click(&mut player, Action::Mode(Mode::Queue));
    context(&mut player, Action::Select(0));
    click(&mut player, Action::Remove);
    assert_eq!(player.saved.queue, [second]);
    player.finish();
    drop(player);
    let mut restored =
        Player::load(root, database.clone(), UnixDatagram::unbound().unwrap()).unwrap();
    assert!(!restored.importing);
    assert_eq!(restored.tracks.len(), 3);
    assert_eq!(restored.saved.playlists[0].name, "Home Mix");
    assert_eq!(restored.saved.playlists[0].tracks, [second, first]);
    assert_eq!(restored.saved.queue, [second]);
    assert_eq!(restored.selected_track().unwrap().0, second);
    click(&mut restored, Action::Mode(Mode::Playlist(id)));
    context(&mut restored, Action::Mode(Mode::Playlist(id)));
    click(&mut restored, Action::DeletePlaylist);
    click(&mut restored, Action::ConfirmDelete);
    assert!(storage::load(&database).unwrap().playlists.is_empty());
    drop(restored);
    fs::remove_dir_all(directory).unwrap();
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
    assert_eq!(player.mode, Mode::Library);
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
    player.click(Action::Mode(Mode::Queue), height);
    player.click(Action::Select(0), height);
    player.click(Action::Move(1), height);
    assert_eq!(player.saved.queue_cursor, Some(1));
    assert_eq!(player.saved.queue[1], expected[1]);
    player.click(Action::Remove, height);
    assert_eq!(player.saved.queue.len(), 2);
    assert_eq!(player.saved.queue_cursor, Some(1));
    player.rows = vec![
        Row::Track {
            path: expected[0].clone(),
            position: None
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
