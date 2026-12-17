//! Snapshot of focusable windows for the opt-in window switcher.
#![forbid(unsafe_code)]

use super::{
    Query, command_socket, lua_string_value, send, snapshot_at,
    workspaces::{Destination, WorkspaceRef},
};
use serde::Deserialize;
use std::{io, path::PathBuf};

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
    title: String,
    workspace: Option<WorkspaceRef>,
    #[serde(default, rename = "focusHistoryID")]
    focus_history: Option<i32>,
    #[serde(default)]
    stable_id: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
struct Identity {
    address: u64,
    pid: i64,
    stable_id: Option<String>,
}

struct Window {
    identity: Identity,
    title: String,
    class: String,
    recent: Option<i32>,
    workspace: Option<WorkspaceRef>,
}

fn decode(payload: &str) -> serde_json::Result<Vec<Window>> {
    let clients: Vec<Client> = serde_json::from_str(payload)?;
    let mut windows: Vec<_> = clients
        .into_iter()
        .filter_map(|client| {
            if !client.mapped
                || client.hidden
                || client.accepts_input == Some(false)
                || client.class == APP_ID
                || client.pid == i64::from(std::process::id())
            {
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
                recent: client.focus_history.filter(|&rank| rank >= 0),
                workspace: client.workspace,
            })
        })
        .collect();
    windows.sort_by_key(|window| window.recent.unwrap_or(i32::MAX));
    Ok(windows)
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
}

enum Selection {
    Focus(usize),
    Move(Vec<usize>),
}

impl Switcher {
    pub fn open() -> Result<Self, Box<dyn std::error::Error>> {
        let socket = command_socket()?;
        let windows = decode(&snapshot_at(&socket, Query::Clients)?)?;
        let destination = match snapshot_at(&socket, Query::Monitors)
            .and_then(|response| Destination::at_picker_open(&response).map_err(io::Error::other))
        {
            Ok(destination) => destination,
            Err(error) => {
                eprintln!("Move here unavailable: {error}");
                None
            }
        };
        Ok(Self {
            socket,
            windows,
            destination,
            selection: None,
        })
    }

    pub fn rows(&self) -> Vec<(String, String)> {
        self.windows
            .iter()
            .map(|window| (window.title.clone(), window.class.clone()))
            .collect()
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

    pub fn apply_selection(&self) -> Result<(), Box<dyn std::error::Error>> {
        let Some(selection) = &self.selection else {
            return Ok(());
        };
        let current = decode(&snapshot_at(&self.socket, Query::Clients)?)?;
        match selection {
            Selection::Focus(index) => {
                let target = find_window(&self.windows[*index].identity, &current)?;
                self.dispatch(&focus_request(&target.identity))?;
                eprintln!("Hyprland accepted window focus");
            }
            Selection::Move(indices) => self.move_windows(indices, &current)?,
        }
        Ok(())
    }

    fn dispatch(&self, request: &str) -> io::Result<()> {
        let response = send(&self.socket, request.as_bytes(), 4096)?;
        if response.trim() == "ok" {
            Ok(())
        } else {
            Err(io::Error::other("Hyprland rejected the window request"))
        }
    }

    fn move_windows(
        &self,
        indices: &[usize],
        current: &[Window],
    ) -> Result<(), Box<dyn std::error::Error>> {
        let destination = self.destination.as_ref().expect("move has a destination");
        let workspaces = snapshot_at(&self.socket, Query::Workspaces)?;
        check_destination(destination, &workspaces)?;
        let mut candidates = Vec::new();
        for &index in indices {
            let identity = &self.windows[index].identity;
            let Ok(window) = find_window(identity, current) else {
                eprintln!("Skipping a selected window that closed or changed identity");
                continue;
            };
            let already_here = on_workspace(window, destination);
            if !already_here && let Err(error) = self.dispatch(&move_request(identity, destination))
            {
                eprintln!("Window move failed: {error}");
                continue;
            }
            candidates.push((identity, already_here));
        }

        // Resolve the result from the compositor, including partial success.
        // Focus once, after all moves, so the group does not change focus while moving.
        let updated = decode(&snapshot_at(&self.socket, Query::Clients)?)?;
        let mut moved = 0;
        let mut already_here = 0;
        let mut last = None;
        for (identity, was_here) in candidates {
            if find_window(identity, &updated).is_ok_and(|window| on_workspace(window, destination))
            {
                if was_here {
                    already_here += 1;
                } else {
                    moved += 1;
                }
                last = Some(identity);
            }
        }
        let failed = indices.len() - moved - already_here;
        eprintln!(
            "Hyprland confirmed {moved} moved, {already_here} already here, {failed} not moved"
        );
        let Some(identity) = last else {
            return Err(io::Error::other("No selected windows reached the destination").into());
        };
        self.dispatch(&focus_request(identity))?;
        if failed > 0 {
            return Err(io::Error::other("Some selected windows could not be moved").into());
        }
        Ok(())
    }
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
    fn move_request_checks_the_original_workspace_and_encodes_its_selector() {
        let destination = Destination::at_picker_open(
            r#"[{
          "name":"DP-1","focused":true,
          "activeWorkspace":{"address":"Web","type":"named","name":"Work"},
          "specialWorkspace":{"address":"","type":"","name":""}
        }]"#,
        )
        .unwrap()
        .unwrap();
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
        let special = Destination::at_picker_open(
            r#"[{
          "name":"DP-1","focused":true,
          "activeWorkspace":{"id":1,"name":"1"},
          "specialWorkspace":{"address":"special:music","type":"special","name":"music"}
        }]"#,
        )
        .unwrap();
        assert!(special.is_none());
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
