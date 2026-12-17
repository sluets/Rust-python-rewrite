//! Refresh open clients off the graphical event thread.
use super::{ClientSnapshot, snapshot};
use crate::{events::wait_ipc_event, hyprland::EventLines};
use std::{
    io::{self, Read, Write},
    os::{fd::AsRawFd, unix::net::UnixStream},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

const RETRY: Duration = Duration::from_secs(1);
const COALESCE: Duration = Duration::from_millis(45);

#[derive(Default)]
struct Shared {
    latest: Mutex<Option<ClientSnapshot>>,
    stopped: AtomicBool,
}

pub(super) struct Feed {
    signal: UnixStream,
    shared: Arc<Shared>,
}

impl Feed {
    pub fn start(path: PathBuf) -> io::Result<Self> {
        let (signal, sender) = UnixStream::pair()?;
        signal.set_nonblocking(true)?;
        sender.set_nonblocking(true)?;
        let shared = Arc::new(Shared::default());
        let worker = Arc::clone(&shared);
        thread::Builder::new()
            .name("hyprland-windows".into())
            .spawn(move || run(&path, sender, &worker))?;
        Ok(Self { signal, shared })
    }

    pub fn fd(&self) -> i32 {
        self.signal.as_raw_fd()
    }

    pub fn take(&mut self) -> Option<ClientSnapshot> {
        let mut buffer = [0; 256];
        while matches!(self.signal.read(&mut buffer), Ok(n) if n > 0) {}
        self.shared.latest.lock().expect("window snapshot").take()
    }
}

impl Drop for Feed {
    fn drop(&mut self) {
        self.shared.stopped.store(true, Ordering::Relaxed);
    }
}

fn window_event(line: &[u8]) -> bool {
    let name = line.split(|&byte| byte == b'>').next().unwrap_or_default();
    matches!(
        name,
        b"openwindow"
            | b"closewindow"
            | b"windowtitle"
            | b"windowtitlev2"
            | b"movewindow"
            | b"movewindowv2"
            | b"activewindowv2"
            | b"minimized"
            | b"togglegroup"
            | b"moveintogroup"
            | b"moveoutofgroup"
            | b"activespecial"
            | b"activespecialv2"
    )
}

fn run(path: &Path, mut sender: UnixStream, shared: &Shared) {
    let events_path = path.with_file_name(".socket2.sock");
    let mut last_error = false;
    while !shared.stopped.load(Ordering::Relaxed) {
        let result = UnixStream::connect(&events_path).and_then(|events| {
            events.set_nonblocking(true)?;
            stream(path, events, &mut sender, shared)
        });
        match result {
            Ok(()) => return,
            Err(error) => {
                if !last_error {
                    eprintln!("Window list refresh disconnected: {error}");
                    last_error = true;
                }
                thread::sleep(RETRY);
            }
        }
    }
}

fn stream(
    path: &Path,
    mut events: UnixStream,
    sender: &mut UnixStream,
    shared: &Shared,
) -> io::Result<()> {
    let mut deadline = Some(Instant::now());
    let mut buffer = [0; 4096];
    let mut lines = EventLines::default();
    let mut reported_error = false;
    while !shared.stopped.load(Ordering::Relaxed) {
        // The event subscription is established before the first query.
        if deadline.is_some_and(|due| Instant::now() >= due) {
            match snapshot(path) {
                Ok(windows) => {
                    *shared.latest.lock().expect("window snapshot") = Some(windows);
                    if let Err(error) = sender.write_all(&[1])
                        && error.kind() != io::ErrorKind::WouldBlock
                    {
                        return Err(error);
                    }
                    deadline = None;
                    reported_error = false;
                }
                Err(error) => {
                    if !reported_error {
                        eprintln!("Window snapshot unavailable: {error}");
                        reported_error = true;
                    }
                    deadline = Some(Instant::now() + RETRY);
                }
            }
        }
        if !wait_ipc_event(&events, sender, deadline)? {
            break;
        }
        match events.read(&mut buffer) {
            Ok(0) => {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "Hyprland event socket closed",
                ));
            }
            Ok(count) if lines.push(&buffer[..count], window_event) => {
                deadline.get_or_insert_with(|| Instant::now() + COALESCE);
            }
            Ok(_) => {}
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ) => {}
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

#[test]
fn window_events_refresh_on_complete_lines() {
    let mut lines = EventLines::default();
    assert!(!lines.push(b"workspace>>1\nopenwin", window_event));
    assert!(lines.push(b"dow>>123,1,app,title\n", window_event));
    assert!(lines.push(b"windowtitlev2>>123,new\nclosewindow>>123\n", window_event));
    assert!(!lines.push(b"pin>>123,0\n", window_event));
}
