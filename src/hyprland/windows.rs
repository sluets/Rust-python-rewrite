//! Snapshot of focusable windows for the opt-in window switcher.
#![forbid(unsafe_code)]

mod feed;

use super::{
    Query, command_socket, lua_string_value, send, snapshot_at,
    workspaces::{Destination, WorkspaceRef},
};
use serde::Deserialize;
use std::{
    collections::{HashMap, HashSet},
    io,
    path::{Path, PathBuf},
};

pub const APP_ID: &str = "hyprshell.windows";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Client {
    address: String,
    mapped: bool,
    hidden: bool,
    accepts_input: Option<bool>,
    pid: i64,
    class: String,
    #[serde(default)]
    initial_class: String,
    title: String,
    workspace: Option<WorkspaceRef>,
    #[serde(default, rename = "focusHistoryID")]
    focus_history: Option<i32>,
    #[serde(default)]
    stable_id: Option<String>,
}

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
struct Identity {
    address: u64,
    pid: i64,
    stable_id: Option<String>,
}

struct Window {
    identity: Identity,
    title: String,
    class: String,
    initial_class: String,
    recent: Option<i32>,
    workspace: Option<WorkspaceRef>,
}

struct ClientSnapshot {
    windows: Vec<Window>,
    destination: Option<Destination>,
}

fn client_snapshot(
    payload: &str,
    picker_pid: i64,
    picker_class: &str,
) -> serde_json::Result<ClientSnapshot> {
    let mut snapshot = all_clients(payload)?;
    snapshot.destination = snapshot
        .windows
        .iter()
        .find(|window| window.identity.pid == picker_pid && window.class == picker_class)
        .and_then(|window| window.workspace.as_ref())
        .and_then(Destination::for_workspace);
    snapshot.windows.retain(|window| {
        window.identity.pid != picker_pid
            && window.class != APP_ID
            && window.class != crate::desktop::APP_ID
    });
    Ok(snapshot)
}

// Reopening needs the calling process's own window, including the two
// pickers deliberately omitted from the ordinary window list.
fn all_clients(payload: &str) -> serde_json::Result<ClientSnapshot> {
    let clients: Vec<Client> = serde_json::from_str(payload)?;
    let mut windows: Vec<_> = clients
        .into_iter()
        .filter_map(|client| {
            if !client.mapped || client.hidden || client.accepts_input == Some(false) {
                return None;
            }
            let address = client.address.strip_prefix("0x")?;
            if !address.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return None;
            }
            let address = u64::from_str_radix(address, 16).ok()?;
            if address == 0 {
                return None;
            }
            let title = label(&client.title);
            let class = label(&client.class);
            Some(Window {
                identity: Identity {
                    address,
                    pid: client.pid,
                    stable_id: client.stable_id.filter(|id| !id.is_empty()),
                },
                title: if title.is_empty() {
                    if class.is_empty() {
                        "Untitled window".into()
                    } else {
                        class.clone()
                    }
                } else {
                    title
                },
                class,
                initial_class: client.initial_class,
                recent: client.focus_history.filter(|&rank| rank >= 0),
                workspace: client.workspace,
            })
        })
        .collect();
    windows.sort_by_key(|window| window.recent.unwrap_or(i32::MAX));
    Ok(ClientSnapshot {
        windows,
        destination: None,
    })
}

fn snapshot(socket: &Path) -> io::Result<ClientSnapshot> {
    picker_snapshot(socket, APP_ID)
}

fn picker_snapshot(socket: &Path, app_id: &str) -> io::Result<ClientSnapshot> {
    let response = snapshot_at(socket, Query::Clients)?;
    client_snapshot(&response, i64::from(std::process::id()), app_id).map_err(io::Error::other)
}

impl Window {
    fn detail(&self) -> String {
        let workspace = self
            .workspace
            .as_ref()
            .map(|workspace| label(workspace.display_name()))
            .filter(|name| !name.is_empty());
        let workspace =
            workspace.map_or_else(|| "Workspace unknown".into(), |name| format!("WS {name}"));
        format!("{workspace}\n{}", self.class)
    }
}

fn label(text: &str) -> String {
    let mut clean = String::new();
    for character in text.chars().filter(|c| !c.is_control()).take(512) {
        clean.push(character);
    }
    clean.trim().into()
}

pub struct Switcher {
    socket: PathBuf,
    windows: Vec<Window>,
    destination: Option<Destination>,
    selection: Option<Selection>,
    feed: feed::Feed,
}

pub struct RowUpdate {
    pub rows: Vec<(String, String)>,
    pub previous_indices: Vec<Option<usize>>,
    pub destination: Option<String>,
}

enum Selection {
    Focus(usize),
    Move(Vec<usize>),
}

impl Switcher {
    pub fn open() -> Result<Self, Box<dyn std::error::Error>> {
        let socket = command_socket()?;
        let ClientSnapshot {
            windows,
            destination,
        } = snapshot(&socket)?;
        let feed = feed::Feed::start(socket.clone())?;
        Ok(Self {
            socket,
            windows,
            destination,
            selection: None,
            feed,
        })
    }

    pub fn rows(&self) -> Vec<(String, String)> {
        self.windows
            .iter()
            .map(|window| (window.title.clone(), window.detail()))
            .collect()
    }

    pub fn fd(&self) -> i32 {
        self.feed.fd()
    }

    pub fn refresh(&mut self) -> Option<RowUpdate> {
        // A queued click indexes the list that was visible at activation.
        if self.selection.is_some() {
            return None;
        }
        let next = self.feed.take()?;
        let (ordered, previous_indices) = reconcile(&self.windows, next.windows);
        let changed = self.destination != next.destination
            || self.windows.len() != ordered.len()
            || self.windows.iter().zip(&ordered).any(|(old, new)| {
                old.identity != new.identity
                    || old.title != new.title
                    || old.class != new.class
                    || old.workspace != new.workspace
            });
        self.windows = ordered;
        self.destination = next.destination;
        changed.then(|| RowUpdate {
            rows: self.rows(),
            previous_indices,
            destination: self.destination_name().map(label),
        })
    }

    pub fn destination_name(&self) -> Option<&str> {
        self.destination.as_ref().map(Destination::name)
    }

    pub fn select_focus(&mut self, index: usize) -> bool {
        if index >= self.windows.len() {
            return false;
        }
        self.selection = Some(Selection::Focus(index));
        true
    }

    pub fn select_move(&mut self, mut indices: Vec<usize>) -> bool {
        if self.destination.is_none()
            || indices.is_empty()
            || indices.iter().any(|&index| index >= self.windows.len())
        {
            return false;
        }
        indices.sort_unstable();
        indices.dedup();
        self.selection = Some(Selection::Move(indices));
        true
    }

    pub fn prepare_selection(&mut self) -> io::Result<()> {
        if matches!(self.selection, Some(Selection::Move(_))) {
            // Read the actual picker location before its surface is destroyed.
            // It may have moved since the last event refresh.
            self.destination = snapshot(&self.socket)?.destination;
            if self.destination.is_none() {
                return Err(io::Error::other(
                    "The window picker is no longer on a regular workspace",
                ));
            }
        }
        Ok(())
    }

    pub fn apply_selection(&self) -> Result<(), Box<dyn std::error::Error>> {
        let Some(selection) = &self.selection else {
            return Ok(());
        };
        let current = snapshot(&self.socket)?.windows;
        match selection {
            Selection::Focus(index) => {
                let target = find_window(&self.windows[*index].identity, &current)?;
                dispatch(&self.socket, &focus_request(&target.identity))?;
                eprintln!("Hyprland accepted window focus");
            }
            Selection::Move(indices) => move_windows(
                &self.socket,
                self.destination.as_ref().expect("move has a destination"),
                indices.iter().map(|&index| &self.windows[index].identity),
                &current,
            )?,
        }
        Ok(())
    }
}

fn dispatch(socket: &Path, request: &str) -> io::Result<()> {
    let response = send(socket, request.as_bytes(), 4096)?;
    if response.trim() == "ok" {
        Ok(())
    } else {
        Err(io::Error::other("Hyprland rejected the window request"))
    }
}

fn move_windows<'a>(
    socket: &Path,
    destination: &Destination,
    identities: impl ExactSizeIterator<Item = &'a Identity>,
    current: &[Window],
) -> io::Result<()> {
    let workspaces = snapshot_at(socket, Query::Workspaces)?;
    check_destination(destination, &workspaces)?;
    let selected_count = identities.len();
    let mut candidates = Vec::new();
    for identity in identities {
        let Ok(window) = find_window(identity, current) else {
            eprintln!("Skipping a selected window that closed or changed identity");
            continue;
        };
        let already_here = on_workspace(window, destination);
        if !already_here && let Err(error) = dispatch(socket, &move_request(identity, destination))
        {
            eprintln!("Window move failed: {error}");
            continue;
        }
        candidates.push((identity, already_here));
    }

    // Resolve the result from the compositor, including partial success.
    // Focus once, after all moves, so the group does not change focus while moving.
    let updated = all_clients(&snapshot_at(socket, Query::Clients)?)?.windows;
    let mut moved = 0;
    let mut already_here = 0;
    let mut last = None;
    for (identity, was_here) in candidates {
        if find_window(identity, &updated).is_ok_and(|window| on_workspace(window, destination)) {
            if was_here {
                already_here += 1;
            } else {
                moved += 1;
            }
            last = Some(identity);
        }
    }
    let failed = selected_count - moved - already_here;
    eprintln!("Hyprland confirmed {moved} moved, {already_here} already here, {failed} not moved");
    let Some(identity) = last else {
        return Err(io::Error::other(
            "No selected windows reached the destination",
        ));
    };
    dispatch(socket, &focus_request(identity))?;
    if failed > 0 {
        return Err(io::Error::other("Some selected windows could not be moved"));
    }
    Ok(())
}

fn reconcile(previous: &[Window], next: Vec<Window>) -> (Vec<Window>, Vec<Option<usize>>) {
    let mut positions: HashMap<_, _> = next
        .iter()
        .enumerate()
        .map(|(index, window)| (window.identity.clone(), index))
        .collect();
    let mut pending: Vec<_> = next.into_iter().map(Some).collect();
    let mut windows = Vec::with_capacity(pending.len());
    let previous_indices = previous
        .iter()
        .map(|old| {
            let index = positions.remove(&old.identity)?;
            let updated = pending[index].take()?;
            let row = windows.len();
            windows.push(updated);
            Some(row)
        })
        .collect();
    windows.extend(pending.into_iter().flatten());
    (windows, previous_indices)
}

fn on_workspace(window: &Window, destination: &Destination) -> bool {
    window
        .workspace
        .as_ref()
        .is_some_and(|workspace| destination.matches(workspace))
}

fn find_window<'a>(identity: &Identity, current: &'a [Window]) -> io::Result<&'a Window> {
    current
        .iter()
        .find(|window| &window.identity == identity)
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "The selected window is no longer available",
            )
        })
}

fn focus_request(identity: &Identity) -> String {
    // Only a parsed integer reaches the fixed dispatcher expression.
    format!(
        "/dispatch hl.dsp.focus({{ window = \"address:0x{:x}\" }})",
        identity.address
    )
}

/// Prefer an existing, focusable window with the exact desktop-entry class.
/// A missing compositor connection leaves ordinary desktop activation available.
pub fn focus_application(desktop_id: &str, startup_class: Option<&str>) -> io::Result<bool> {
    let Ok(socket) = command_socket() else {
        return Ok(false);
    };
    let snapshot = match snapshot(&socket) {
        Ok(snapshot) => snapshot,
        Err(error) => {
            eprintln!("Could not check open application windows: {error}");
            return Ok(false);
        }
    };
    let Some(target) = match_application(&snapshot.windows, desktop_id, startup_class) else {
        return Ok(false);
    };
    let request = focus_request(&target.identity);
    if send(&socket, request.as_bytes(), 4096)?.trim() != "ok" {
        return Err(io::Error::other(
            "Hyprland rejected focus for the existing application window",
        ));
    }
    Ok(true)
}

/// Keep compositor requests off the GUI thread and coalesce repeated
/// requests while the worker is waiting on Hyprland.
#[derive(Default)]
pub(crate) struct WindowRequests {
    shared: std::sync::Arc<std::sync::Mutex<RequestState>>,
}
#[derive(Default)]
struct RequestState {
    running: bool,
    pending: HashMap<String, (i32, i32)>,
    reopen: HashSet<String>,
}
impl WindowRequests {
    pub fn request(&self, windows: Vec<(String, (i32, i32))>) {
        if windows.is_empty() {
            return;
        }
        let mut state = crate::events::lock_exchange(&self.shared);
        state.pending.extend(windows);
        self.start(&mut state);
    }

    pub fn reopen(&self, app_id: String) {
        let mut state = crate::events::lock_exchange(&self.shared);
        state.reopen.insert(app_id);
        self.start(&mut state);
    }

    fn start(&self, state: &mut RequestState) {
        if state.running {
            return;
        }
        state.running = true;
        let shared = self.shared.clone();
        if let Err(error) = std::thread::Builder::new()
            .name("window-requests".into())
            .spawn(move || {
                loop {
                    let (requests, reopen) = {
                        let mut state = crate::events::lock_exchange(&shared);
                        if state.pending.is_empty() && state.reopen.is_empty() {
                            state.running = false;
                            break;
                        }
                        (
                            std::mem::take(&mut state.pending),
                            std::mem::take(&mut state.reopen),
                        )
                    };
                    for app_id in reopen {
                        if let Err(error) = bring_own_window(&app_id) {
                            eprintln!("Reopening {app_id}: {error}");
                        }
                    }
                    if !requests.is_empty()
                        && let Err(error) = resize_own_windows(requests)
                    {
                        eprintln!("Window scale resize: {error}");
                    }
                }
            })
        {
            state.running = false;
            eprintln!("Window worker unavailable: {error}");
        }
    }
}

fn resize_own_windows(requests: HashMap<String, (i32, i32)>) -> io::Result<()> {
    let Ok(socket) = command_socket() else {
        return Ok(());
    };
    #[derive(Deserialize)]
    struct ResizeClient {
        address: String,
        pid: i64,
        class: String,
        mapped: bool,
        hidden: bool,
        floating: bool,
        fullscreen: i32,
    }
    let clients: Vec<ResizeClient> = serde_json::from_str(&snapshot_at(&socket, Query::Clients)?)?;
    let pid = i64::from(std::process::id());
    for client in clients {
        if !client.mapped
            || client.hidden
            || !client.floating
            || client.fullscreen != 0
            || client.pid != pid
        {
            continue;
        }
        let Some(&(width, height)) = requests.get(&client.class) else {
            continue;
        };
        let Some(address) = client
            .address
            .strip_prefix("0x")
            .and_then(|value| u64::from_str_radix(value, 16).ok())
            .filter(|value| *value != 0)
        else {
            continue;
        };
        if let Err(error) = dispatch(
            &socket,
            &format!(
                "/dispatch hl.dsp.window.resize({{ x = {width}, y = {height}, relative = false, window = \"address:0x{address:x}\" }})"
            ),
        ) {
            eprintln!("Could not resize {}: {error}", client.class);
        }
    }
    Ok(())
}

/// Reopen the owner's window on the focused regular workspace.
fn bring_own_window(app_id: &str) -> io::Result<()> {
    let Ok(socket) = command_socket() else {
        return Ok(());
    };
    let monitors = snapshot_at(&socket, Query::Monitors)?;
    let windows = all_clients(&snapshot_at(&socket, Query::Clients)?)?.windows;
    let Some(window) = windows.iter().find(|window| {
        window.identity.pid == i64::from(std::process::id()) && window.class == app_id
    }) else {
        // During startup the original window may still be mapping.
        return Ok(());
    };
    if let Some(destination) = Destination::focused(&monitors).map_err(io::Error::other)?
        && !on_workspace(window, &destination)
    {
        move_windows(
            &socket,
            &destination,
            std::iter::once(&window.identity),
            &windows,
        )?;
    } else {
        dispatch(&socket, &focus_request(&window.identity))?;
    }
    Ok(())
}

pub struct ApplicationMove {
    socket: PathBuf,
    destination: Destination,
    target: Identity,
}

impl ApplicationMove {
    pub fn prepare(desktop_id: &str, startup_class: Option<&str>) -> io::Result<Self> {
        let socket = command_socket()?;
        let snapshot = picker_snapshot(&socket, crate::desktop::APP_ID)?;
        let destination = snapshot.destination.ok_or_else(|| {
            io::Error::other("The application launcher is no longer on a regular workspace")
        })?;
        let target = match_application(&snapshot.windows, desktop_id, startup_class)
            .ok_or_else(|| {
                io::Error::new(io::ErrorKind::NotFound, "No matching open window to move")
            })?
            .identity
            .clone();
        Ok(Self {
            socket,
            destination,
            target,
        })
    }

    pub fn apply(self) -> io::Result<()> {
        let current = snapshot(&self.socket)?.windows;
        move_windows(
            &self.socket,
            &self.destination,
            std::iter::once(&self.target),
            &current,
        )
    }
}

fn match_application<'a>(
    windows: &'a [Window],
    desktop_id: &str,
    startup_class: Option<&str>,
) -> Option<&'a Window> {
    let stem = desktop_id.strip_suffix(".desktop").unwrap_or(desktop_id);
    let matches = |window: &&Window, class: &str| {
        window.class.eq_ignore_ascii_case(class) || window.initial_class.eq_ignore_ascii_case(class)
    };
    // Prefer an explicit desktop-entry class to a desktop ID fallback.
    startup_class
        .filter(|class| !class.is_empty())
        .and_then(|class| windows.iter().find(|window| matches(window, class)))
        .or_else(|| {
            (!stem.is_empty())
                .then(|| windows.iter().find(|window| matches(window, stem)))
                .flatten()
        })
}

fn check_destination(destination: &Destination, workspaces: &str) -> io::Result<()> {
    if !destination
        .still_exists(workspaces)
        .map_err(io::Error::other)?
    {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "The picker workspace is no longer available",
        ));
    }
    Ok(())
}

fn move_request(identity: &Identity, destination: &Destination) -> String {
    let workspace = lua_string_value(destination.lua_value());
    format!(
        "/dispatch hl.dsp.window.move({{ window = \"address:0x{:x}\", workspace = \"{workspace}\", follow = false }})",
        identity.address
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode(payload: &str) -> serde_json::Result<Vec<Window>> {
        Ok(client_snapshot(payload, -9, APP_ID)?.windows)
    }

    #[test]
    fn installed_apps_reuse_exact_classes_with_startup_class_precedence() {
        let windows = decode(r#"[
          {"address":"0x1","mapped":true,"hidden":false,"pid":101,"class":"kitty-preview","title":"Preview","focusHistoryID":0},
          {"address":"0x2","mapped":true,"hidden":false,"pid":102,"class":"org.demo.Kitty","title":"Fallback","focusHistoryID":1},
          {"address":"0x3","mapped":true,"hidden":false,"pid":103,"class":"custom","initialClass":"kitty","title":"Terminal","focusHistoryID":2}
        ]"#).unwrap();
        assert_eq!(
            match_application(&windows, "org.demo.Kitty.desktop", Some("Kitty"))
                .unwrap()
                .identity
                .address,
            3
        );
        assert_eq!(
            match_application(&windows, "org.demo.Kitty.desktop", None)
                .unwrap()
                .identity
                .address,
            2
        );
        assert!(match_application(&windows, "unrelated.desktop", Some("kit")).is_none());
    }

    #[test]
    fn installed_launcher_destination_follows_its_own_window() {
        let clients = r#"[
          {"address":"0x1","mapped":true,"hidden":false,"pid":11,"class":"hyprshell.applications","title":"Other launcher","workspace":{"id":1,"name":"1"}},
          {"address":"0x2","mapped":true,"hidden":false,"pid":12,"class":"hyprshell.applications","title":"Launcher","workspace":{"id":3,"name":"3"}},
          {"address":"0x3","mapped":true,"hidden":false,"pid":13,"class":"fixture","title":"App","workspace":{"id":2,"name":"2"}}
        ]"#;
        let snapshot = client_snapshot(clients, 12, crate::desktop::APP_ID).unwrap();
        let destination = snapshot.destination.unwrap();
        let target = match_application(&snapshot.windows, "fixture.desktop", None).unwrap();
        assert_eq!(snapshot.windows.len(), 1);
        assert_eq!(destination.name(), "3");
        assert!(!on_workspace(target, &destination));
        assert_eq!(
            move_request(&target.identity, &destination),
            r#"/dispatch hl.dsp.window.move({ window = "address:0x3", workspace = "\051", follow = false })"#
        );
        let moved = clients.replace(r#""id":3,"name":"3""#, r#""id":4,"name":"4""#);
        let snapshot = client_snapshot(&moved, 12, crate::desktop::APP_ID).unwrap();
        assert_eq!(snapshot.destination.unwrap().name(), "4");
    }

    #[test]
    fn switcher_filters_nonfocusable_windows_and_sorts_by_recency() {
        let windows = decode(r#"[
          {"address":"0x1","mapped":true,"hidden":false,"pid":-1,"class":"term","title":"","focusHistoryID":3},
          {"address":"0x2","mapped":true,"hidden":false,"pid":-1,"class":"editor","title":"Notes","focusHistoryID":0},
          {"address":"0x3","mapped":true,"hidden":false,"acceptsInput":false,"pid":-1,"class":"","title":""},
          {"address":"0x4","mapped":true,"hidden":true,"pid":-1,"class":"","title":""},
          {"address":"0x5","mapped":false,"hidden":false,"pid":-1,"class":"","title":""},
          {"address":"0x6","mapped":true,"hidden":false,"pid":-1,"class":"hyprshell.windows","title":""},
          {"address":"0x7;dispatch","mapped":true,"hidden":false,"pid":-1,"class":"","title":""}
        ]"#).unwrap();
        assert_eq!(windows.len(), 2);
        assert_eq!(windows[0].title, "Notes");
        assert_eq!(windows[1].title, "term");
    }

    #[test]
    fn switcher_rejects_a_recycled_address_and_formats_only_the_validated_address() {
        let original = decode(r#"[
          {"address":"0xFf","mapped":true,"hidden":false,"pid":-1,"class":"","title":"old","stableId":"first"}
        ]"#).unwrap();
        let recycled = decode(r#"[
          {"address":"0xff","mapped":true,"hidden":false,"pid":-1,"class":"","title":"new","stableId":"second"}
        ]"#).unwrap();
        let target = &original[0].identity;
        assert_eq!(
            focus_request(&find_window(target, &original).unwrap().identity),
            r#"/dispatch hl.dsp.focus({ window = "address:0xff" })"#
        );
        assert_eq!(
            find_window(target, &recycled).err().unwrap().kind(),
            io::ErrorKind::NotFound
        );
    }

    #[test]
    fn refresh_preserves_existing_order_and_rejects_reused_row_identities() {
        let old = decode(r#"[
          {"address":"0x1","mapped":true,"hidden":false,"pid":-1,"class":"app","title":"first","stableId":"a"},
          {"address":"0x2","mapped":true,"hidden":false,"pid":-1,"class":"app","title":"second","stableId":"b"},
          {"address":"0x3","mapped":true,"hidden":false,"pid":-1,"class":"app","title":"third","stableId":"c"}
        ]"#).unwrap();
        let fresh = decode(r#"[
          {"address":"0x3","mapped":true,"hidden":false,"pid":-1,"class":"app","title":"renamed","stableId":"c"},
          {"address":"0x2","mapped":true,"hidden":false,"pid":-1,"class":"app","title":"replacement","stableId":"d"},
          {"address":"0x1","mapped":true,"hidden":false,"pid":-1,"class":"app","title":"first","stableId":"a"}
        ]"#).unwrap();
        let (rows, remap) = reconcile(&old, fresh);
        assert_eq!(remap, [Some(0), None, Some(1)]);
        assert_eq!(
            rows.iter()
                .map(|window| window.title.as_str())
                .collect::<Vec<_>>(),
            ["first", "renamed", "replacement"]
        );
    }

    #[test]
    fn picker_target_and_duplicate_window_labels_follow_client_workspaces() {
        let original = r#"[
            {"address":"0x1","mapped":true,"hidden":false,"pid":101,"class":"hyprshell.windows","title":"Picker","workspace":{"id":1,"name":"1"}},
            {"address":"0x2","mapped":true,"hidden":false,"pid":102,"class":"kitty","title":"Shell","workspace":{"id":2,"name":"2"}},
            {"address":"0x3","mapped":true,"hidden":false,"pid":103,"class":"kitty","title":"Shell","workspace":{"id":3,"name":"3"}},
            {"address":"0x4","mapped":true,"hidden":false,"pid":104,"class":"hyprshell.windows","title":"Other picker","workspace":{"id":4,"name":"4"}}
        ]"#;
        let current = client_snapshot(original, 101, APP_ID).unwrap();
        assert_eq!(current.destination.as_ref().unwrap().name(), "1");
        assert_eq!(current.windows.len(), 2);
        assert_eq!(current.windows[0].detail(), "WS 2\nkitty");
        assert_eq!(current.windows[1].detail(), "WS 3\nkitty");
        let mut model = crate::mock::MockProvider::default();
        model.set_open_windows(
            current
                .windows
                .iter()
                .map(|window| (window.title.clone(), window.detail()))
                .collect(),
            Some("1".into()),
        );
        let frame = crate::ui::View {
            config: &crate::config::Config::fixture(),
            model: model.snapshot(),
            hover: None,
            pressed: None,
        }
        .preview(0, 460., 400.);
        for workspace in ["WS 2", "WS 3"] {
            assert!(frame.paint.iter().any(|command| matches!(
                command,
                crate::widgets::Paint::Flow(_, text, ..) if text == workspace
            )));
        }

        let moved = original.replace(
            r#""title":"Picker","workspace":{"id":1,"name":"1"}"#,
            r#""title":"Picker","workspace":{"id":3,"name":"3"}"#,
        );
        let current = client_snapshot(&moved, 101, APP_ID).unwrap();
        assert_eq!(current.destination.unwrap().name(), "3");
        let gone = client_snapshot(original, 999, APP_ID).unwrap();
        assert!(gone.destination.is_none());
    }

    #[test]
    fn move_request_checks_the_original_workspace_and_encodes_its_selector() {
        let workspace =
            serde_json::from_str(r#"{"address":"Web","type":"named","name":"Work"}"#).unwrap();
        let destination = Destination::for_workspace(&workspace).unwrap();
        let identity = Identity {
            address: 255,
            pid: 1,
            stable_id: None,
        };
        let workspaces = r#"[{"address":"Web","name":"Work","monitor":"DP-1"}]"#;
        check_destination(&destination, workspaces).unwrap();
        assert_eq!(
            move_request(&identity, &destination),
            r#"/dispatch hl.dsp.window.move({ window = "address:0xff", workspace = "\087\101\098", follow = false })"#
        );
        assert_eq!(
            check_destination(&destination, "[]").unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
        let special =
            serde_json::from_str(r#"{"address":"special:music","type":"special","name":"music"}"#)
                .unwrap();
        assert!(Destination::for_workspace(&special).is_none());
    }
}

#[test]
fn switcher_searches_titles_and_classes_without_changing_demo_search() {
    use crate::{input::Key, mock::MockProvider, state::Action};

    let mut model = MockProvider::default();
    model.set_open_windows(
        vec![
            ("Notes".into(), "editor".into()),
            ("Documentation".into(), "browser".into()),
        ],
        Some("1".into()),
    );
    model.activate(Action::Toggle(0), 0);
    model.focus_search(true);
    model.search_key(Key::Text('b'), 6);
    assert_eq!(model.search_key(Key::Enter, 6), Some(Action::Choose(0, 1)));
    assert_eq!(
        model.search_key(Key::ControlEnter, 6),
        Some(Action::MoveWindow(1))
    );

    let mut demo = MockProvider::default();
    demo.activate(Action::Toggle(0), 0);
    demo.focus_search(true);
    for character in "utility".chars() {
        demo.search_key(Key::Text(character), 6);
    }
    assert_eq!(demo.search_key(Key::Enter, 6), None);
    assert_eq!(demo.search_key(Key::ControlEnter, 6), None);
}

#[test]
fn switcher_modified_clicks_mark_stable_rows_for_a_group_move() {
    use crate::{
        input::{Key, window_row_click},
        mock::MockProvider,
        state::Action,
    };

    let mut model = MockProvider::default();
    model.set_open_windows(
        vec![
            ("Notes".into(), "editor".into()),
            ("Docs".into(), "browser".into()),
            ("Terminal".into(), "terminal".into()),
        ],
        Some("1".into()),
    );
    model.activate(Action::Toggle(0), 0);
    model.focus_search(true);
    let first = Action::Choose(0, 0);
    let third = Action::Choose(0, 2);
    assert_eq!(window_row_click(first, false, false), first);
    assert_eq!(window_row_click(first, true, false), Action::MoveWindow(0));
    model.activate(window_row_click(first, false, true), 0);
    model.activate(window_row_click(third, false, true), 0);
    assert_eq!(model.windows_to_move(1), [0, 2]);
    assert_eq!(
        model
            .snapshot()
            .marked_windows
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        [0, 2]
    );
    model.search_key(Key::Text('d'), 6);
    assert_eq!(
        model.search_key(Key::ControlEnter, 6),
        Some(Action::MoveWindow(0))
    );
    model.activate(window_row_click(first, false, true), 0);
    assert_eq!(
        model.search_key(Key::ControlEnter, 6),
        Some(Action::MoveWindow(2))
    );
}
