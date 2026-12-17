//! Hyprland workspace snapshots and a socket worker for the optional live bar.
use super::{Query, command_socket, lua_string_value, send, snapshot_at};
use crate::state::WorkspaceKey;
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    hash::{DefaultHasher, Hash, Hasher},
    io::{self, Read, Write},
    os::{fd::AsRawFd, unix::net::UnixStream},
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Label {
    pub key: WorkspaceKey,
    pub name: String,
    pub active: bool,
    selector: Option<String>,
}

impl Label {
    #[cfg(test)]
    pub fn fixture(key: WorkspaceKey, name: &str, active: bool, focusable: bool) -> Self {
        Self {
            key,
            name: name.into(),
            active,
            selector: focusable.then(|| name.into()),
        }
    }

    pub fn can_focus(&self) -> bool {
        self.selector.is_some()
    }

    fn focus_request(&self) -> Option<String> {
        let selector = self.selector.as_ref()?;
        let escaped = lua_string_value(selector);
        Some(format!(
            "/dispatch hl.dsp.focus({{ workspace = \"{escaped}\" }})"
        ))
    }
}

fn is_special(name: &str) -> bool {
    name == "special" || name.starts_with("special:")
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snapshot(BTreeMap<String, Vec<Label>>);

impl Snapshot {
    pub fn labels(&self, output: &str) -> Option<&[Label]> {
        self.0.get(output).map(Vec::as_slice)
    }
}

#[derive(Deserialize)]
pub(super) struct WorkspaceRef {
    #[serde(default)]
    id: i64,
    #[serde(default)]
    address: String,
    name: String,
    #[serde(default, rename = "type")]
    kind: String,
}

impl WorkspaceRef {
    fn key(&self) -> Option<WorkspaceKey> {
        if self.id != 0 {
            return Some(WorkspaceKey::Id(self.id));
        }
        if self.address.is_empty() {
            return None;
        }
        let mut hasher = DefaultHasher::new();
        self.address.hash(&mut hasher);
        Some(WorkspaceKey::Address(hasher.finish()))
    }

    fn is_special(&self) -> bool {
        self.kind == "special" || is_special(&self.name) || is_special(&self.address)
    }

    fn label(&self, active: bool, special: bool) -> Option<Label> {
        let key = self.key()?;
        let selector = if special || self.is_special() {
            None
        } else if !self.address.is_empty() {
            Some(self.address.clone())
        } else if self.id > 0 {
            Some(self.id.to_string())
        } else if self.name.is_empty() {
            None
        } else {
            Some(format!("name:{}", self.name))
        };
        Some(Label {
            key,
            name: self.name.clone(),
            active,
            selector: selector
                .filter(|value| value.len() <= 256 && !value.chars().any(char::is_control)),
        })
    }
}

#[derive(Deserialize)]
struct Monitor {
    name: String,
    #[serde(default)]
    focused: bool,
    #[serde(rename = "activeWorkspace")]
    active: WorkspaceRef,
    #[serde(rename = "specialWorkspace")]
    special: Option<WorkspaceRef>,
}

#[derive(Deserialize)]
struct Workspace {
    #[serde(flatten)]
    reference: WorkspaceRef,
    monitor: String,
}

pub(super) struct Destination {
    monitor: String,
    label: Label,
}

impl Destination {
    pub fn at_picker_open(monitors: &str) -> serde_json::Result<Option<Self>> {
        let monitors: Vec<Monitor> = serde_json::from_str(monitors)?;
        Ok(monitors
            .into_iter()
            .find(|monitor| monitor.focused)
            .and_then(|monitor| {
                if monitor
                    .special
                    .as_ref()
                    .and_then(WorkspaceRef::key)
                    .is_some()
                {
                    return None;
                }
                let label = monitor.active.label(true, false).filter(Label::can_focus)?;
                Some(Self {
                    monitor: monitor.name,
                    label,
                })
            }))
    }

    pub fn name(&self) -> &str {
        &self.label.name
    }

    pub fn still_exists(&self, workspaces: &str) -> serde_json::Result<bool> {
        let workspaces: Vec<Workspace> = serde_json::from_str(workspaces)?;
        Ok(workspaces.iter().any(|workspace| {
            workspace.monitor == self.monitor && self.matches(&workspace.reference)
        }))
    }

    pub fn matches(&self, workspace: &WorkspaceRef) -> bool {
        workspace.label(false, false).is_some_and(|label| {
            label.key == self.label.key && label.selector == self.label.selector
        })
    }

    pub fn lua_value(&self) -> &str {
        self.label
            .selector
            .as_deref()
            .expect("validated destination selector")
    }
}

fn decode(monitors: &str, workspaces: &str) -> serde_json::Result<Snapshot> {
    let monitors: Vec<Monitor> = serde_json::from_str(monitors)?;
    let workspaces: Vec<Workspace> = serde_json::from_str(workspaces)?;
    let mut outputs = BTreeMap::new();
    for monitor in monitors {
        let special = monitor
            .special
            .filter(|workspace| workspace.key().is_some());
        let active = special.as_ref().unwrap_or(&monitor.active).key();
        let mut entries = BTreeMap::new();
        for workspace in workspaces
            .iter()
            .filter(|entry| entry.monitor == monitor.name)
        {
            let reference = &workspace.reference;
            if (!reference.is_special() || reference.key() == active)
                && let Some(label) = reference.label(reference.key() == active, false)
            {
                entries.insert(ref_identity(reference), label);
            }
        }
        // Queries are independent. Fall back to the monitor record if the
        // current workspace was missing from the workspace listing.
        if let Some(label) = monitor.active.label(monitor.active.key() == active, false) {
            entries.insert(ref_identity(&monitor.active), label);
        }
        if let Some(workspace) = special
            && let Some(label) = workspace.label(true, true)
        {
            entries.insert(ref_identity(&workspace), label);
        }
        outputs.insert(monitor.name, entries.into_values().collect());
    }
    Ok(Snapshot(outputs))
}

fn ref_identity(reference: &WorkspaceRef) -> (i64, String) {
    if reference.id != 0 {
        (reference.id, String::new())
    } else {
        (0, reference.address.clone())
    }
}

fn read_snapshot(path: &Path) -> Result<Snapshot, Box<dyn std::error::Error>> {
    let monitors = snapshot_at(path, Query::Monitors)?;
    let workspaces = snapshot_at(path, Query::Workspaces)?;
    Ok(decode(&monitors, &workspaces)?)
}

#[derive(Default)]
struct Shared {
    latest: Mutex<Option<Snapshot>>,
    focus: Mutex<Option<Focus>>,
    stopped: AtomicBool,
}

struct Focus {
    output: String,
    key: WorkspaceKey,
    sent_at: Instant,
}

pub struct Feed {
    signal: UnixStream,
    shared: Arc<Shared>,
}

impl Feed {
    pub fn start() -> io::Result<Self> {
        let path = command_socket()?;
        let (signal, sender) = UnixStream::pair()?;
        signal.set_nonblocking(true)?;
        sender.set_nonblocking(true)?;
        let shared = Arc::new(Shared::default());
        let worker = Arc::clone(&shared);
        thread::Builder::new()
            .name("hyprland-workspaces".into())
            .spawn(move || run(&path, sender, &worker))?;
        Ok(Self { signal, shared })
    }

    pub fn fd(&self) -> i32 {
        self.signal.as_raw_fd()
    }

    pub fn take(&mut self) -> Option<Snapshot> {
        let mut signal = [0; 256];
        while matches!(self.signal.read(&mut signal), Ok(n) if n > 0) {}
        self.shared.latest.lock().expect("workspace state").take()
    }

    pub fn focus(&mut self, output: &str, key: WorkspaceKey) {
        *self.shared.focus.lock().expect("workspace request") = Some(Focus {
            output: output.into(),
            key,
            sent_at: Instant::now(),
        });
        if let Err(error) = self.signal.write_all(&[1])
            && error.kind() != io::ErrorKind::WouldBlock
        {
            eprintln!("Workspace request could not reach the IPC worker: {error}");
        }
    }
}

impl Drop for Feed {
    fn drop(&mut self) {
        self.shared.stopped.store(true, Ordering::Relaxed);
    }
}

const RETRY: Duration = Duration::from_secs(1);
const COALESCE: Duration = Duration::from_millis(35);
const MAX_EVENT: usize = 16 * 1024;
const FOCUS_LIMIT: usize = 4096;

fn apply_focus(path: &Path, snapshot: &Snapshot, intent: Focus) {
    if intent.sent_at.elapsed() > RETRY {
        return;
    }
    let Some(labels) = snapshot.labels(&intent.output) else {
        return;
    };
    let mut matches = labels.iter().filter(|label| label.key == intent.key);
    let Some(request) = matches.next().and_then(Label::focus_request) else {
        return;
    };
    // Treat an ambiguous token as stale rather than selecting either workspace.
    if matches.next().is_some() {
        return;
    }
    match send(path, request.as_bytes(), FOCUS_LIMIT) {
        Ok(response) if response.trim() == "ok" => {
            if std::env::var_os("SHELL_LAB_TRACE").is_some() {
                eprintln!("Hyprland accepted workspace focus for {:?}", intent.key);
            }
        }
        Ok(response) => eprintln!("Hyprland workspace focus rejected: {}", response.trim()),
        Err(error) => eprintln!("Hyprland workspace focus failed: {error}"),
    }
}

fn workspace_event(line: &[u8]) -> bool {
    let name = line.split(|&ch| ch == b'>').next().unwrap_or_default();
    matches!(
        name,
        b"workspace"
            | b"workspacev2"
            | b"focusedmon"
            | b"focusedmonv2"
            | b"monitoradded"
            | b"monitoraddedv2"
            | b"monitorremoved"
            | b"monitorremovedv2"
            | b"createworkspace"
            | b"createworkspacev2"
            | b"destroyworkspace"
            | b"destroyworkspacev2"
            | b"moveworkspace"
            | b"moveworkspacev2"
            | b"renameworkspace"
            | b"changeworkspaceid"
            | b"activespecial"
            | b"activespecialv2"
            | b"configreloaded"
    )
}

#[derive(Default)]
struct Events {
    line: Vec<u8>,
    overflow: bool,
}

impl Events {
    fn push(&mut self, bytes: &[u8]) -> bool {
        let mut relevant = false;
        for &byte in bytes {
            if byte == b'\n' {
                relevant |= !self.overflow && workspace_event(&self.line);
                self.line.clear();
                self.overflow = false;
            } else if self.line.len() == MAX_EVENT {
                self.overflow = true;
            } else if !self.overflow {
                self.line.push(byte);
            }
        }
        relevant
    }
}

fn run(path: &Path, mut sender: UnixStream, shared: &Shared) {
    let event_path = path.with_file_name(".socket2.sock");
    let mut error_reported = false;
    'reconnect: while !shared.stopped.load(Ordering::Relaxed) {
        let mut events = match UnixStream::connect(&event_path).and_then(|stream| {
            stream.set_nonblocking(true)?;
            Ok(stream)
        }) {
            Ok(events) => events,
            Err(error) => {
                if !error_reported {
                    eprintln!("Hyprland workspace events unavailable: {error}");
                    error_reported = true;
                }
                thread::sleep(RETRY);
                continue;
            }
        };
        // Subscribe before querying so changes during startup are queued.
        let mut refresh = Some(Instant::now());
        let mut current = Snapshot::default();
        let mut parser = Events::default();
        let mut chunk = [0; 4096];
        while !shared.stopped.load(Ordering::Relaxed) {
            if refresh.is_some_and(|due| Instant::now() >= due) {
                match read_snapshot(path) {
                    Ok(snapshot) => {
                        *shared.latest.lock().expect("workspace state") = Some(snapshot.clone());
                        current = snapshot;
                        if let Err(error) = sender.write_all(&[1])
                            && error.kind() != io::ErrorKind::WouldBlock
                        {
                            return;
                        }
                        refresh = None;
                        error_reported = false;
                    }
                    Err(error) => {
                        if !error_reported {
                            eprintln!("Hyprland workspace snapshot unavailable: {error}");
                            error_reported = true;
                        }
                        refresh = Some(Instant::now() + RETRY);
                    }
                }
            }
            match crate::events::wait_workspace_event(&events, &sender, refresh) {
                Ok(true) => (),
                Ok(false) => return,
                Err(error) => {
                    eprintln!("Hyprland workspace wait failed: {error}");
                    thread::sleep(RETRY);
                    continue 'reconnect;
                }
            }
            let mut requests = [0; 32];
            while matches!(sender.read(&mut requests), Ok(count) if count > 0) {}
            let focus = shared.focus.lock().expect("workspace request").take();
            if let Some(intent) = focus {
                // Refresh through Hyprland's event stream after a successful
                // command. The bar never highlights optimistically.
                apply_focus(path, &current, intent);
            }
            match events.read(&mut chunk) {
                Ok(0) => {
                    thread::sleep(RETRY);
                    continue 'reconnect;
                }
                Ok(count) if parser.push(&chunk[..count]) => {
                    refresh.get_or_insert_with(|| Instant::now() + COALESCE);
                }
                Ok(_) => {}
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::WouldBlock
                            | io::ErrorKind::TimedOut
                            | io::ErrorKind::Interrupted
                    ) => {}
                Err(error) => {
                    eprintln!("Hyprland workspace event stream disconnected: {error}");
                    thread::sleep(RETRY);
                    continue 'reconnect;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workspaces_follow_output_names_and_signed_ids() {
        let snapshot = decode(
            r#"[{"name":"DP-1","activeWorkspace":{"id":-1337,"name":"web"},
                 "specialWorkspace":{"address":"","type":"","name":""}},
                {"name":"HDMI-A-1","activeWorkspace":{"id":2,"name":"2"},
                 "specialWorkspace":{"id":-99,"name":"special:tools"}}]"#,
            r#"[{"id":2,"name":"2","monitor":"HDMI-A-1"},
                {"id":3,"name":"3","monitor":"DP-1"},
                {"id":-98,"name":"special:other","monitor":"HDMI-A-1"}]"#,
        )
        .unwrap();
        let labels = snapshot.labels("DP-1").unwrap();
        assert_eq!(
            labels.iter().map(|v| v.name.as_str()).collect::<Vec<_>>(),
            ["web", "3"]
        );
        assert!(labels[0].active);
        let labels = snapshot.labels("HDMI-A-1").unwrap();
        assert_eq!(labels.len(), 2);
        assert_eq!(labels[0].name, "special:tools");
        assert!(labels[0].active);
        assert!(!labels[1].active);
        assert_eq!(snapshot.labels("missing"), None);
        assert_eq!(decode("[]", "[]").unwrap(), Snapshot::default());
        assert!(decode("[]", "[invalid]").is_err());
    }

    #[test]
    fn workspace_events_survive_fragmentation_and_ignore_oversized_lines() {
        let mut events = Events::default();
        assert!(!events.push(b"activewindow>>ignored\nwork"));
        assert!(events.push(b"spacev2>>2,name\n"));
        assert!(!events.push(&vec![b'x'; MAX_EVENT + 1]));
        assert!(!events.push(b"workspace>>ignored\n"));
        assert!(events.push(b"monitorremovedv2>>3,DP-1\n"));
    }

    #[test]
    fn workspace_addresses_are_encoded_as_a_fixed_dispatch_argument() {
        let snapshot = decode(
            r#"[{"name":"DP-1","activeWorkspace":{"address":"Web","type":"named","name":"Work"}}]"#,
            r#"[{"address":"Web","type":"named","name":"Work","monitor":"DP-1"}]"#,
        )
        .unwrap();
        let labels = snapshot.labels("DP-1").unwrap();
        assert_eq!(labels.len(), 1);
        assert!(labels[0].active);
        assert_eq!(
            labels[0].focus_request().unwrap(),
            r#"/dispatch hl.dsp.focus({ workspace = "\087\101\098" })"#
        );
        let suspicious = Label::fixture(WorkspaceKey::Address(0), "a\";", false, true);
        assert_eq!(
            suspicious.focus_request().unwrap(),
            r#"/dispatch hl.dsp.focus({ workspace = "\097\034\059" })"#
        );
    }
}
