//! One owner per utility and Wayland session, including during startup.
#![forbid(unsafe_code)]

use std::{
    hash::{DefaultHasher, Hash, Hasher},
    io,
    os::{
        fd::AsRawFd,
        linux::net::SocketAddrExt,
        unix::net::{SocketAddr, UnixDatagram},
    },
};

pub(super) fn address(mode: &str) -> io::Result<SocketAddr> {
    let mut hash = DefaultHasher::new();
    for key in [
        "XDG_RUNTIME_DIR",
        "WAYLAND_DISPLAY",
        "HYPRLAND_INSTANCE_SIGNATURE",
    ] {
        std::env::var_os(key).hash(&mut hash);
    }
    SocketAddr::from_abstract_name(format!("hyprshell-{mode}-{:016x}", hash.finish()))
}

pub(super) struct Instance(UnixDatagram);

impl Instance {
    /// Bind before discovery or Wayland setup. A concurrent launch can queue
    /// an open request even before the first window has been mapped.
    pub fn claim(mode: &str) -> io::Result<Option<Self>> {
        Self::bind(&address(mode)?)
    }

    fn bind(address: &SocketAddr) -> io::Result<Option<Self>> {
        for _ in 0..2 {
            match UnixDatagram::bind_addr(address) {
                Ok(socket) => {
                    socket.set_nonblocking(true)?;
                    return Ok(Some(Self(socket)));
                }
                Err(error) if error.kind() == io::ErrorKind::AddrInUse => {
                    if Self::forward(address)? {
                        return Ok(None);
                    }
                    // The owner exited between bind and send. Try to claim again.
                }
                Err(error) => return Err(error),
            }
        }
        Err(io::Error::new(
            io::ErrorKind::AddrInUse,
            "Utility is changing owners",
        ))
    }

    pub fn request_existing(mode: &str) -> io::Result<bool> {
        Self::forward(&address(mode)?)
    }

    fn forward(address: &SocketAddr) -> io::Result<bool> {
        let sender = UnixDatagram::unbound()?;
        sender.set_nonblocking(true)?;
        match sender.send_to_addr(b"open", address) {
            Ok(_) => Ok(true),
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::ConnectionRefused | io::ErrorKind::NotFound
                ) =>
            {
                Ok(false)
            }
            Err(error) => Err(error),
        }
    }

    pub fn fd(&self) -> i32 {
        self.0.as_raw_fd()
    }

    pub fn take_open(&self) -> bool {
        let mut open = false;
        let mut bytes = [0; 16];
        while let Ok(count) = self.0.recv(&mut bytes) {
            open |= &bytes[..count] == b"open";
        }
        open
    }
}

#[test]
fn concurrent_open_requests_share_the_starting_owner_and_rebind_after_exit() {
    let address = address(&format!("test-{}", std::process::id())).unwrap();
    let owner = Instance::bind(&address).unwrap().unwrap();
    std::thread::scope(|scope| {
        for _ in 0..6 {
            scope.spawn(|| assert!(Instance::bind(&address).unwrap().is_none()));
        }
    });
    assert!(owner.take_open());
    assert!(!owner.take_open());
    drop(owner);
    assert!(Instance::bind(&address).unwrap().is_some());
}
