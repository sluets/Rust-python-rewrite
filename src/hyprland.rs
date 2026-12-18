//! Bounded Hyprland IPC. The GUI worker owns workspace focus requests.
#![forbid(unsafe_code)]

pub mod windows;
pub mod workspaces;

use std::{
    env,
    fmt::Write as _,
    io::{self, Read, Write},
    os::unix::net::UnixStream,
    path::{Component, Path, PathBuf},
    time::{Duration, Instant},
};

const RESPONSE_LIMIT: usize = 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(2);
const MAX_EVENT: usize = 16 * 1024;

/// Socket2 delivers a byte stream. Discard incomplete oversized lines before
/// matching event names so refresh listeners cannot grow without bound.
#[derive(Default)]
struct EventLines {
    line: Vec<u8>,
    overflow: bool,
}

impl EventLines {
    fn push(&mut self, bytes: &[u8], relevant_event: impl Fn(&[u8]) -> bool) -> bool {
        let mut relevant = false;
        for &byte in bytes {
            if byte == b'\n' {
                relevant |= !self.overflow && relevant_event(&self.line);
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

fn lua_string_value(value: &str) -> String {
    let mut escaped = String::new();
    // Encode every byte so compositor data cannot become Lua syntax.
    for byte in value.bytes() {
        write!(&mut escaped, "\\{byte:03}").expect("write to String");
    }
    escaped
}

#[derive(Clone, Copy)]
pub enum Query {
    Monitors,
    Workspaces,
    Clients,
}

impl Query {
    fn request(self) -> &'static [u8] {
        match self {
            Self::Monitors => b"j/monitors",
            Self::Workspaces => b"j/workspaces",
            Self::Clients => b"j/clients",
        }
    }
}

fn socket_path(runtime: &Path, instance: &Path) -> io::Result<PathBuf> {
    let mut parts = instance.components();
    if !runtime.is_absolute()
        || !matches!(parts.next(), Some(Component::Normal(_)))
        || parts.next().is_some()
        || instance.file_name() != Some(instance.as_os_str())
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Invalid Hyprland runtime directory or instance signature",
        ));
    }
    Ok(runtime.join("hypr").join(instance).join(".socket.sock"))
}

/// Execute a fixed Lua request through the compositor command socket.
pub fn eval(script: &str) -> io::Result<()> {
    let response = send(
        &command_socket()?,
        format!("/eval {script}").as_bytes(),
        4096,
    )?;
    if response.trim() == "ok" {
        Ok(())
    } else {
        Err(io::Error::other(response))
    }
}

pub fn snapshot(query: Query) -> io::Result<String> {
    snapshot_at(&command_socket()?, query)
}

/// Resolve the focused display once, when the user requests a bar toggle.
pub fn focused_output() -> io::Result<String> {
    focused_output_from(&snapshot(Query::Monitors)?)
}

fn focused_output_from(monitors: &str) -> io::Result<String> {
    #[derive(serde::Deserialize)]
    struct Monitor {
        name: String,
        #[serde(default)]
        focused: bool,
    }
    let monitors: Vec<Monitor> = serde_json::from_str(monitors)?;
    monitors
        .into_iter()
        .find(|monitor| monitor.focused)
        .map(|monitor| monitor.name)
        .filter(|name| !name.is_empty() && name.len() <= 256 && !name.chars().any(char::is_control))
        .ok_or_else(|| io::Error::other("No focused Hyprland output"))
}

#[test]
fn bar_toggle_targets_the_focused_output() {
    assert_eq!(
        focused_output_from(
            r#"[{"name":"DP-1","focused":false},{"name":"HDMI-A-1","focused":true}]"#
        )
        .unwrap(),
        "HDMI-A-1"
    );
    assert!(focused_output_from(r#"[{"name":"DP-1","focused":false}]"#).is_err());
    assert!(focused_output_from("[]").is_err());
}

/// One explicit pointer action may need global coordinates for an external
/// StatusNotifierItem menu. This query runs on the tray worker, never idle.
pub fn cursor_position() -> io::Result<(i32, i32)> {
    #[derive(serde::Deserialize)]
    struct Position {
        x: f64,
        y: f64,
    }
    let response = send(&command_socket()?, b"j/cursorpos", 4096)?;
    let position: Position = serde_json::from_str(&response).map_err(io::Error::other)?;
    Ok((position.x.round() as i32, position.y.round() as i32))
}

fn command_socket() -> io::Result<PathBuf> {
    let runtime = env::var_os("XDG_RUNTIME_DIR")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "XDG_RUNTIME_DIR is unset"))?;
    let instance = env::var_os("HYPRLAND_INSTANCE_SIGNATURE").ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "HYPRLAND_INSTANCE_SIGNATURE is unset. Run from a Hyprland session.",
        )
    })?;
    socket_path(Path::new(&runtime), Path::new(&instance))
}

fn snapshot_at(path: &Path, query: Query) -> io::Result<String> {
    let response = send(path, query.request(), RESPONSE_LIMIT)?;
    validate_snapshot(&response)?;
    Ok(response)
}

fn send(path: &Path, request: &[u8], limit: usize) -> io::Result<String> {
    let socket = UnixStream::connect(path)
        .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", path.display())))?;
    exchange(socket, request, limit)
}

fn exchange(mut socket: UnixStream, request: &[u8], limit: usize) -> io::Result<String> {
    let deadline = Instant::now() + TIMEOUT;
    socket.set_write_timeout(Some(TIMEOUT))?;
    socket.write_all(request)?;
    let mut response = Vec::new();
    let mut buffer = [0; 8192];
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "Hyprland response timed out",
            ));
        }
        socket.set_read_timeout(Some(remaining))?;
        let received = socket.read(&mut buffer)?;
        if received == 0 {
            break;
        }
        if received > limit.saturating_sub(response.len()) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Hyprland response exceeded the size limit",
            ));
        }
        response.extend_from_slice(&buffer[..received]);
    }
    String::from_utf8(response).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

fn validate_snapshot(response: &str) -> io::Result<()> {
    let body = response.trim();
    if !body.starts_with('[') || !body.ends_with(']') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Hyprland did not return a JSON array",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reply(query: Query, response: &[u8], limit: usize) -> io::Result<String> {
        let (client, mut server) = UnixStream::pair()?;
        std::thread::scope(|scope| {
            scope.spawn(move || {
                let mut command = vec![0; query.request().len()];
                server.read_exact(&mut command).unwrap();
                assert_eq!(command, query.request());
                server.write_all(response).unwrap();
            });
            let response = exchange(client, query.request(), limit)?;
            validate_snapshot(&response)?;
            Ok(response)
        })
    }

    #[test]
    fn accepts_empty_monitor_snapshot_and_workspace_data() {
        assert_eq!(reply(Query::Monitors, b"[]\n", 16).unwrap(), "[]\n");
        let workspaces = r#"[{"id":-99,"name":"special:demo"}]"#;
        assert_eq!(
            reply(Query::Workspaces, workspaces.as_bytes(), 128).unwrap(),
            workspaces
        );
    }

    #[test]
    fn rejects_failed_and_oversized_snapshots() {
        for (response, limit) in [(b"unknown request".as_slice(), 128), (b"[   ]", 4)] {
            assert_eq!(
                reply(Query::Monitors, response, limit).unwrap_err().kind(),
                io::ErrorKind::InvalidData
            );
        }
    }

    #[test]
    fn instance_is_a_single_path_component() {
        let runtime = Path::new("/run/user/1000");
        assert_eq!(
            socket_path(runtime, Path::new("example")).unwrap(),
            runtime.join("hypr/example/.socket.sock")
        );
        for invalid in ["", "../elsewhere", "/absolute", "a/b", "a/", "."] {
            assert!(socket_path(runtime, Path::new(invalid)).is_err());
        }
    }
}
