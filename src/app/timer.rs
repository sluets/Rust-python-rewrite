//! Session-local commands for the resident time tools.
use super::*;
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    io,
    os::{
        fd::AsRawFd,
        linux::net::SocketAddrExt,
        unix::net::{SocketAddr, UnixDatagram},
    },
    sync::mpsc,
};

type Notice = (&'static str, String);

fn address() -> io::Result<SocketAddr> {
    let mut hash = DefaultHasher::new();
    std::env::current_dir()?.hash(&mut hash);
    for key in [
        "XDG_RUNTIME_DIR",
        "WAYLAND_DISPLAY",
        "HYPRLAND_INSTANCE_SIGNATURE",
    ] {
        std::env::var_os(key).hash(&mut hash);
    }
    // Linux abstract sockets are released by the kernel when the bar exits.
    SocketAddr::from_abstract_name(format!("hyprshell-timer-{:016x}", hash.finish()))
}

pub(super) fn request_open() -> io::Result<()> {
    let socket = UnixDatagram::unbound()?;
    socket.set_nonblocking(true)?;
    socket.send_to_addr(b"open", &address()?)?;
    Ok(())
}

pub(super) struct Control {
    socket: UnixDatagram,
    address: SocketAddr,
    failed: mpsc::Receiver<(u64, Notice)>,
    failures: mpsc::Sender<(u64, Notice)>,
}

impl Control {
    pub fn start() -> io::Result<Self> {
        Self::bind(address()?)
    }

    fn bind(address: SocketAddr) -> io::Result<Self> {
        let socket = UnixDatagram::bind_addr(&address)?;
        socket.set_nonblocking(true)?;
        let (failures, failed) = mpsc::channel();
        Ok(Self {
            socket,
            address,
            failed,
            failures,
        })
    }

    pub fn fd(&self) -> i32 {
        self.socket.as_raw_fd()
    }

    pub fn take_open(&self) -> bool {
        let mut open = false;
        let mut bytes = [0; 32];
        loop {
            match self.socket.recv(&mut bytes) {
                Ok(count) => open |= &bytes[..count] == b"open",
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) => {
                    eprintln!("Timer command socket: {error}");
                    break;
                }
            }
        }
        open
    }

    pub fn failed_notice(&self, revision: u64) -> Option<Notice> {
        self.failed
            .try_iter()
            .filter_map(|(id, notice)| (id == revision).then_some(notice))
            .last()
    }

    pub fn notify(&self, revision: u64, notice: Notice) -> io::Result<()> {
        let failures = self.failures.clone();
        let address = self.address.clone();
        let wake = UnixDatagram::unbound()?;
        wake.set_nonblocking(true)?;
        std::thread::Builder::new()
            .name("timer-notification".into())
            .spawn(move || {
                if let Err(error) = crate::notifications::send_timer_notice(notice.0, &notice.1) {
                    eprintln!("Timer notification delivery: {error}");
                    if failures.send((revision, notice)).is_ok() {
                        let _ = wake.send_to_addr(b"notice-failed", &address);
                    }
                }
            })?;
        Ok(())
    }
}

impl App {
    pub(super) fn open_timer(&mut self) {
        if !self.model.snapshot().open[9] {
            self.dispatch(Action::Toggle(9));
        } else if self.surfaces.contains_key(&(PREVIEW + 9)) {
            let class = self.config.views[9]
                .0
                .app_id
                .clone()
                .unwrap_or_else(|| "hyprshell.timer".into());
            // Focus an already mapped resident window without blocking rendering.
            if let Err(error) = std::thread::Builder::new()
                .name("timer-focus".into())
                .spawn(move || {
                    if let Err(error) = crate::hyprland::windows::focus_own_window(&class) {
                        eprintln!("Timer focus: {error}");
                    }
                })
            {
                eprintln!("Timer focus worker: {error}");
            }
        }
    }
}

#[test]
fn resident_timer_requests_are_one_shot_and_socket_can_rebind() {
    let address =
        SocketAddr::from_abstract_name(format!("hyprshell-timer-test-{}", std::process::id()))
            .unwrap();
    let control = Control::bind(address.clone()).unwrap();
    let sender = UnixDatagram::unbound().unwrap();
    assert!(!control.take_open());
    sender.send_to_addr(b"invalid", &address).unwrap();
    assert!(!control.take_open());
    sender.send_to_addr(b"open", &address).unwrap();
    sender.send_to_addr(b"open", &address).unwrap();
    assert!(control.take_open());
    assert!(!control.take_open());
    drop(control);
    assert!(Control::bind(address).is_ok());
}
