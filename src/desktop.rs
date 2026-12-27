//! Installed application metadata for the opt-in launcher.
#![deny(unsafe_code)]

#[path = "desktop/gio.rs"]
#[allow(unsafe_code)]
mod gio;
mod state;
pub(crate) use state::{sql_text, sqlite};

mod bookmarks;
pub(crate) mod icons;

use crate::hyprland::windows::ApplicationMove;
use std::{
    borrow::Cow,
    cmp::Reverse,
    collections::HashMap,
    io,
    io::Read,
    os::{fd::AsRawFd, unix::net::UnixStream},
    path::{Path, PathBuf},
    process::Command,
};

pub const APP_ID: &str = "hyprshell.applications";

fn bar_utility_command(
    action: crate::state::Action,
) -> Option<(&'static str, &'static [&'static str])> {
    use crate::state::Action;
    match action {
        Action::Network => Some(("kitty", &["-e", "nmtui"])),
        Action::Bluetooth => Some(("blueman-manager", &[])),
        Action::Volume => Some(("pavucontrol", &[])),
        _ => None,
    }
}

pub fn launch_bar_utility(action: crate::state::Action) -> bool {
    let Some((program, arguments)) = bar_utility_command(action) else {
        return false;
    };
    // Wait on the child off the GUI thread so exited utilities are reaped
    // without introducing an idle polling timer.
    if let Err(error) = std::thread::Builder::new()
        .name(format!("launch-{program}"))
        .spawn(move || {
            let error = match Command::new(program)
                .args(arguments)
                .stdin(std::process::Stdio::null())
                .status()
            {
                Ok(status) if status.success() => return,
                Ok(status) => format!("{program} exited with {status}"),
                Err(error) => format!("Could not launch {program}: {error}"),
            };
            eprintln!("{error}");
            if let Err(error) =
                crate::notifications::send_utility_notice("Utility unavailable", &error)
            {
                eprintln!("Utility notification: {error}");
            }
        })
    {
        eprintln!("Could not start {program} launcher: {error}");
    }
    true
}

#[test]
fn bar_utility_actions_use_the_reference_commands() {
    use crate::state::Action;
    assert_eq!(
        bar_utility_command(Action::Network),
        Some(("kitty", &["-e", "nmtui"][..]))
    );
    assert_eq!(
        bar_utility_command(Action::Bluetooth),
        Some(("blueman-manager", &[][..]))
    );
    assert_eq!(
        bar_utility_command(Action::Volume),
        Some(("pavucontrol", &[][..]))
    );
    assert_eq!(bar_utility_command(Action::Media), None);
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    id: String,
    name: String,
    detail: String,
    startup_class: Option<String>,
    terminal: bool,
    icon: Option<String>,
    bookmark: Option<String>,
    builtin: Option<&'static str>,
    // Keep the original path bytes and command for revalidation.
    path: Vec<u8>,
    command: Vec<u8>,
}

pub struct Catalog {
    entries: Vec<Entry>,
    visible: Vec<usize>,
    icons: Vec<Option<String>>,
    state: state::State,
    hidden_only: bool,
    selection: Option<Selection>,
}

/// A single startup result. The socket closes on completion or panic, so the
/// existing event wait never needs a timer to check the catalog.
pub struct CatalogStartup {
    pub origin: Option<std::time::Instant>,
    ready: UnixStream,
    worker: Option<std::thread::JoinHandle<io::Result<Catalog>>>,
}

impl CatalogStartup {
    pub fn start(bookmarks: Option<PathBuf>, rebuild: bool) -> io::Result<Self> {
        let (ready, wake) = UnixStream::pair()?;
        ready.set_nonblocking(true)?;
        let worker = crate::startup::spawn("launcher-catalog", move || {
            let result = Catalog::open(bookmarks.as_deref(), rebuild);
            drop(wake);
            result
        })?;
        Ok(Self {
            origin: crate::startup::origin(),
            ready,
            worker: Some(worker),
        })
    }

    pub fn fd(&self) -> i32 {
        self.ready.as_raw_fd()
    }

    pub fn take(&mut self) -> Option<io::Result<Catalog>> {
        if self
            .ready
            .read(&mut [0; 1])
            .is_err_and(|e| e.kind() == io::ErrorKind::WouldBlock)
        {
            return None;
        }
        let worker = self.worker.take()?;
        Some(
            worker
                .join()
                .unwrap_or_else(|_| Err(io::Error::other("Launcher discovery failed"))),
        )
    }
}

enum Selection {
    Open(usize),
    Move(usize),
    Website(String),
}

pub enum PreferenceAction {
    Favorite(usize),
    Hide(usize),
    ToggleHidden,
}

pub struct RowsUpdate {
    pub rows: Vec<(String, String)>,
    pub icons: Vec<Option<String>>,
    pub previous_indices: Vec<Option<usize>>,
    pub hidden_only: bool,
    pub web_start: Option<usize>,
}

fn builtins() -> impl Iterator<Item = Entry> {
    [
        (
            "calculator",
            "Calculator",
            "Shell Lab · Arithmetic",
            "Utility",
        ),
        ("timer", "Timer", "Shell Lab · Stopwatch and alarm", "Timer"),
        (
            "music",
            "Music Player",
            "Shell Lab · Music library and playlists",
            "Music",
        ),
        (
            "theme",
            "Theme Editor",
            "Shell Lab · Preview and edit themes",
            "Graphics",
        ),
        (
            "playground",
            "Playground",
            "Shell Lab · GUI demos and samples",
            "System",
        ),
    ]
    .into_iter()
    .map(|(mode, name, detail, icon)| Entry {
        id: format!("builtin:{mode}"),
        name: name.into(),
        detail: detail.into(),
        startup_class: None,
        terminal: false,
        icon: Some(format!("assets/icons/{icon}.svg")),
        bookmark: None,
        builtin: Some(mode),
        path: Vec::new(),
        command: Vec::new(),
    })
}

impl Catalog {
    fn open(bookmark_database: Option<&Path>, rebuild: bool) -> io::Result<Self> {
        let mut entries = gio::entries()?;
        crate::startup::stage("gio_enumeration");
        crate::startup::count("desktop_entries", entries.len());
        entries.extend(builtins());
        crate::startup::stage("builtins");
        if let Some(path) = bookmark_database {
            let bookmarks = bookmarks::read(path)?;
            eprintln!(
                "Application launcher loaded {} opt-in Firefox bookmarks",
                bookmarks.len()
            );
            entries.extend(bookmarks);
            crate::startup::stage("bookmarks");
        }
        entries.sort_by_cached_key(|entry| (entry.name.to_lowercase(), entry.id.clone()));
        crate::startup::stage("catalog_sort");
        let lookup = icons::Icons::open();
        crate::startup::stage("icon_themes");
        let icons = lookup.catalog_icons(&entries, rebuild);
        crate::startup::stage("icon_resolution");
        lookup.report_probes();
        if crate::startup::enabled() {
            crate::startup::count("resolved_icons", icons.iter().flatten().count());
        }
        let mut catalog = Self {
            entries,
            visible: Vec::new(),
            icons,
            state: state::State::open(PathBuf::from(".local-archive/launcher/state.sqlite3")),
            hidden_only: false,
            selection: None,
        };
        crate::startup::stage("preferences_and_history");
        catalog.rebuild();
        crate::startup::stage("visible_sort");
        Ok(catalog)
    }
    pub fn icons(&self) -> Vec<Option<String>> {
        let mut icons: Vec<_> = self
            .visible
            .iter()
            .map(|&index| self.icons[index].clone())
            .collect();
        if !self.hidden_only {
            icons.resize(
                icons.len() + 1 + self.state.websites.len(),
                Some("assets/icons/Browser.svg".into()),
            );
        }
        icons
    }

    pub fn web_start(&self) -> Option<usize> {
        (!self.hidden_only).then_some(self.visible.len())
    }

    pub fn rows(&self) -> Vec<(String, String)> {
        let mut rows: Vec<_> = self
            .visible
            .iter()
            .map(|&index| {
                let app = &self.entries[index];
                let name = if self.state.get(&app.id).favorite() {
                    format!("★ {}", app.name)
                } else {
                    app.name.clone()
                };
                (name, app.detail.clone())
            })
            .collect();
        if !self.hidden_only {
            rows.push(("Open in default browser".into(), String::new()));
            rows.extend(
                self.state
                    .websites
                    .iter()
                    .map(|url| (url.clone(), "Recent website".into())),
            );
        }
        rows
    }

    fn rebuild(&mut self) {
        self.visible = self
            .entries
            .iter()
            .enumerate()
            .filter_map(|(index, entry)| {
                (self.state.get(&entry.id).hidden() == self.hidden_only
                    && (!self.hidden_only || entry.bookmark.is_none()))
                .then_some(index)
            })
            .collect();
        self.visible.sort_by_cached_key(|&index| {
            let preference = self.state.get(&self.entries[index].id);
            (
                self.entries[index].bookmark.is_some(),
                Reverse(preference.favorite()),
                Reverse(preference.launches),
                Reverse(preference.last_used),
                index,
            )
        });
    }

    pub fn change(&mut self, action: PreferenceAction) -> Option<RowsUpdate> {
        match action {
            PreferenceAction::Favorite(row) | PreferenceAction::Hide(row) => {
                let entry = &self.entries[*self.visible.get(row)?];
                if entry.bookmark.is_some() {
                    return None;
                }
                if matches!(action, PreferenceAction::Favorite(_)) {
                    self.state.toggle_favorite(&entry.id);
                } else {
                    self.state.toggle_hidden(&entry.id);
                }
            }
            PreferenceAction::ToggleHidden => self.hidden_only = !self.hidden_only,
        }
        let previous = std::mem::take(&mut self.visible);
        self.rebuild();
        let indices: HashMap<_, _> = self
            .visible
            .iter()
            .enumerate()
            .map(|(row, &entry)| (entry, row))
            .collect();
        Some(RowsUpdate {
            rows: self.rows(),
            icons: self.icons(),
            previous_indices: previous
                .iter()
                .map(|entry| indices.get(entry).copied())
                .collect(),
            hidden_only: self.hidden_only,
            web_start: self.web_start(),
        })
    }

    pub fn select(&mut self, index: usize, query: &str) -> bool {
        let web = !self.hidden_only && is_web_query(query);
        if let Some(&entry) = self.visible.get(index) {
            if web {
                return false;
            }
            self.selection = Some(Selection::Open(entry));
            return true;
        }
        if !web {
            return false;
        }
        let offset = index - self.visible.len();
        let url = if offset == 0 {
            web_address(query).map(Cow::into_owned)
        } else {
            self.state.websites.get(offset - 1).cloned()
        };
        self.selection = url.map(Selection::Website);
        self.selection.is_some()
    }

    pub fn select_move(&mut self, index: usize, query: &str) -> bool {
        if !self.hidden_only && is_web_query(query) {
            return false;
        }
        let Some(&index) = self.visible.get(index) else {
            return false;
        };
        let entry = &self.entries[index];
        if entry.terminal || entry.builtin.is_some() || entry.bookmark.is_some() {
            return false;
        }
        self.selection = Some(Selection::Move(index));
        true
    }

    pub fn prepare_move(&mut self) -> Option<io::Result<ApplicationMove>> {
        let Some(Selection::Move(index)) = self.selection else {
            return None;
        };
        let entry = &self.entries[index];
        let plan = gio::validate_entry(entry)
            .and_then(|()| ApplicationMove::prepare(&entry.id, entry.startup_class.as_deref()));
        if plan.is_err() {
            self.selection = None;
        }
        Some(plan)
    }

    pub fn finish(
        &mut self,
        allow_software: bool,
        prepared_move: Option<ApplicationMove>,
    ) -> io::Result<()> {
        let launched = match self.selection.take() {
            None => Ok(()),
            Some(Selection::Website(url)) => {
                gio::launch_url(&url).map(|()| self.state.visited(url))
            }
            Some(Selection::Move(index)) => prepared_move
                .expect("move prepared before closing")
                .apply()
                .map(|()| {
                    self.state
                        .launched(&self.entries[index].id, crate::events::wall_seconds());
                }),
            Some(Selection::Open(index)) => (|| {
                let entry = &self.entries[index];
                if let Some(url) = &entry.bookmark {
                    return gio::launch_url(url).map(|()| self.state.visited(url.clone()));
                }
                if let Some(mode) = entry.builtin {
                    if !crate::app::forward_utility(mode)? {
                        let mut command = Command::new(std::env::current_exe()?);
                        command.args(["--app", if mode == "timer" { "live-timer" } else { mode }]);
                        if allow_software {
                            command.arg("--allow-software");
                        }
                        command.spawn()?;
                    }
                } else if !gio::reuse_open_window(entry)? {
                    gio::launch(entry)?;
                    eprintln!("Desktop launch accepted");
                } else {
                    eprintln!("Focused existing application window");
                }
                self.state
                    .launched(&entry.id, crate::events::wall_seconds());
                Ok(())
            })(),
        };
        if let Err(error) = self.state.save() {
            eprintln!("Could not save launcher preferences: {error}");
        }
        launched
    }
}

pub fn is_web_query(input: &str) -> bool {
    input.trim_start().starts_with('/') || http_url(input).is_some()
}

pub fn web_address(input: &str) -> Option<Cow<'_, str>> {
    if let Some(address) = input.trim().strip_prefix('/') {
        let authority = address.split(['/', '?', '#']).next()?;
        let (valid_host, port) = if let Some(ip) = authority.strip_prefix('[') {
            let (host, port) = ip.split_once(']')?;
            (host.parse::<std::net::Ipv6Addr>().is_ok(), port)
        } else {
            let port_start = authority.find(':').unwrap_or(authority.len());
            let (host, port) = authority.split_at(port_start);
            let host = host.strip_suffix('.').unwrap_or(host);
            let domain = host.contains('.')
                && host.split('.').all(|label| {
                    !label.is_empty()
                        && !label.starts_with('-')
                        && !label.ends_with('-')
                        && label
                            .chars()
                            .all(|character| character.is_alphanumeric() || character == '-')
                });
            (domain || host.eq_ignore_ascii_case("localhost"), port)
        };
        if !valid_host || (!port.is_empty() && port.strip_prefix(':')?.parse::<u16>().is_err()) {
            return None;
        }
        let url = format!("https://{address}");
        http_url(&url)?;
        return Some(Cow::Owned(url));
    }
    http_url(input).map(Cow::Borrowed)
}

pub fn http_url(input: &str) -> Option<&str> {
    let input = input.trim();
    if input.len() > 4096
        || input
            .chars()
            .any(|ch| ch.is_whitespace() || ch.is_control() || ch == '\\')
    {
        return None;
    }
    let (scheme, rest) = input.split_once("://")?;
    if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
        return None;
    }
    let authority = rest.split(['/', '?', '#']).next()?;
    authority
        .chars()
        .any(char::is_alphanumeric)
        .then_some(input)
}

#[test]
fn direct_links_only_accept_explicit_web_urls() {
    assert_eq!(
        http_url(" https://example.org/page?q=a "),
        Some("https://example.org/page?q=a")
    );
    assert_eq!(
        http_url("HTTP://localhost:8080"),
        Some("HTTP://localhost:8080")
    );
    for input in [
        "example.org",
        "file:///etc/passwd",
        "https:///example.org",
        "https://example.org/a b",
    ] {
        assert_eq!(http_url(input), None);
    }
}

#[test]
fn slash_links_use_https_and_leave_incomplete_queries_for_history() {
    for (input, expected) in [
        ("/chatgpt.com", "https://chatgpt.com"),
        ("/example.org/path?q=a#b", "https://example.org/path?q=a#b"),
        ("/[::1]:443", "https://[::1]:443"),
        ("/localhost:8443", "https://localhost:8443"),
        ("http://localhost:8080", "http://localhost:8080"),
    ] {
        assert_eq!(web_address(input).as_deref(), Some(expected));
    }
    for input in [
        "/",
        "/chat",
        "//example.org",
        "/example.org:bad",
        "/user@example.org",
        "/file:///somewhere",
    ] {
        assert!(is_web_query(input));
        assert_eq!(web_address(input), None);
    }
}

#[test]
fn slash_history_is_a_keyboard_and_pointer_list() {
    use crate::{config::Config, input::Key, mock::MockProvider, state::Action, ui::View};
    let mut model = MockProvider::default();
    model.set_installed_apps(
        vec![
            ("Calculator".into(), "Shell Lab · Arithmetic".into()),
            ("Open in default browser".into(), String::new()),
            ("https://example.org/docs".into(), "Recent website".into()),
            ("https://chatgpt.com".into(), "Recent website".into()),
        ],
        vec![None; 4],
        Some(1),
        6,
    );
    model.activate(Action::Toggle(0), 0);
    model.focus_search(true);
    assert_eq!(model.search_key(Key::Enter, 6), Some(Action::Choose(0, 0)));
    assert_eq!(
        model.search_key(Key::ControlEnter, 6),
        Some(Action::MoveWindow(0))
    );
    model.search_key(Key::Text('/'), 6);
    assert_eq!(model.search_key(Key::Enter, 6), Some(Action::Choose(0, 2)));
    model.search_key(Key::Down, 6);
    assert_eq!(model.search_key(Key::Enter, 6), Some(Action::Choose(0, 3)));
    for ch in "example.org".chars() {
        model.search_key(Key::Text(ch), 6);
    }
    assert_eq!(model.search_key(Key::Enter, 6), Some(Action::Choose(0, 1)));
    let config = Config::fixture();
    let scene = View {
        config: &config,
        model: model.snapshot(),
        hover: None,
        pressed: None,
    }
    .preview(0, 460., 400.);
    assert!(
        scene
            .hits
            .iter()
            .any(|(_, action)| *action == Action::Choose(0, 2))
    );
    assert!(
        !scene
            .hits
            .iter()
            .any(|(_, action)| *action == Action::Choose(0, 3))
    );
    model.search_key(Key::Down, 6);
    assert_eq!(model.search_key(Key::Enter, 6), Some(Action::Choose(0, 2)));
    model.search_key(Key::SelectAll, 6);
    model.search_key(Key::Backspace, 6);
    assert_eq!(model.search_key(Key::Enter, 6), Some(Action::Choose(0, 0)));
}

fn display_text(input: &str) -> String {
    input
        .chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .take(512)
        .collect::<String>()
        .trim()
        .to_owned()
}

#[test]
fn desktop_display_text_contains_no_control_characters() {
    assert_eq!(display_text(" Editor\n日本語\t "), "Editor 日本語");
}

#[test]
fn installed_application_rows_search_details_and_only_use_resolved_icons() {
    use crate::{
        config::Config, input::Key, mock::MockProvider, state::Action, ui::View, widgets::Paint,
    };

    let mut model = MockProvider::default();
    model.set_installed_apps(
        vec![
            ("Example Writer".into(), "Documents and notes".into()),
            ("Timer".into(), "Example utility".into()),
        ],
        vec![Some("/icons/example-writer.svg".into()), None],
        None,
        6,
    );
    model.activate(Action::Toggle(0), 0);
    model.focus_search(true);
    for ch in "notes".chars() {
        model.search_key(Key::Text(ch), 6);
    }
    assert_eq!(model.search_key(Key::Enter, 6), Some(Action::Choose(0, 0)));
    let config = Config::fixture();
    let scene = View {
        config: &config,
        model: model.snapshot(),
        hover: None,
        pressed: None,
    }
    .preview(0, 460., 400.);
    assert!(
        scene
            .paint
            .iter()
            .any(|command| matches!(command, Paint::Image(_, path, ..) if path == "/icons/example-writer.svg"))
    );
    model.search_key(Key::SelectAll, 6);
    for ch in "timer".chars() {
        model.search_key(Key::Text(ch), 6);
    }
    let scene = View {
        config: &config,
        model: model.snapshot(),
        hover: None,
        pressed: None,
    }
    .preview(0, 460., 400.);
    assert!(
        scene
            .hits
            .iter()
            .any(|(_, action)| *action == Action::Choose(0, 1))
    );
    assert!(
        !scene
            .paint
            .iter()
            .any(|command| matches!(command, Paint::Image(..)))
    );
}

#[test]
fn favorites_reorder_rows_and_hidden_apps_can_be_restored() {
    let entry = |id: &str| Entry {
        id: id.into(),
        name: id.into(),
        detail: String::new(),
        startup_class: None,
        terminal: false,
        icon: None,
        bookmark: None,
        builtin: None,
        path: Vec::new(),
        command: Vec::new(),
    };
    let mut catalog = Catalog {
        entries: vec![entry("Alpha"), entry("Beta")],
        visible: Vec::new(),
        icons: vec![None, None],
        state: state::State::default(),
        hidden_only: false,
        selection: None,
    };
    catalog.rebuild();
    assert!(!catalog.select_move(0, "/example.org"));
    assert!(!catalog.select_move(catalog.web_start().unwrap(), ""));
    assert!(catalog.select_move(1, "beta"));
    assert!(matches!(catalog.selection.take(), Some(Selection::Move(1))));
    let favorite = catalog.change(PreferenceAction::Favorite(1)).unwrap();
    assert_eq!(favorite.rows[0].0, "★ Beta");
    assert_eq!(favorite.previous_indices, [Some(1), Some(0)]);

    let hidden = catalog.change(PreferenceAction::Hide(0)).unwrap();
    assert_eq!(hidden.web_start, Some(1));
    assert_eq!(hidden.rows[0].0, "Alpha");
    let view = catalog.change(PreferenceAction::ToggleHidden).unwrap();
    assert!(view.hidden_only);
    assert_eq!(view.rows[0].0, "★ Beta");
    assert!(
        catalog
            .change(PreferenceAction::Hide(0))
            .unwrap()
            .rows
            .is_empty()
    );
    let restored = catalog.change(PreferenceAction::ToggleHidden).unwrap();
    assert_eq!(restored.rows[0].0, "★ Beta");
}
