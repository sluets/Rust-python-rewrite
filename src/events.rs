//! Linux event wait. Own the inotify fd, borrow the Wayland fd only during poll.
use std::{
    fs::File,
    io::{self, Read},
    os::fd::{AsRawFd, FromRawFd},
    time::{Duration, Instant},
};
use wayland_client::Connection;
pub struct Watch {
    file: File,
    deadline: Option<Instant>,
}
impl Watch {
    pub fn new() -> io::Result<Self> {
        Self::directory(c"config")
    }
    fn directory(path: &std::ffi::CStr) -> io::Result<Self> {
        unsafe {
            let fd = libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC);
            if fd < 0 {
                return Err(io::Error::last_os_error());
            }
            let file = File::from_raw_fd(fd);
            if libc::inotify_add_watch(
                fd,
                path.as_ptr(),
                libc::IN_CLOSE_WRITE | libc::IN_MOVED_TO | libc::IN_DELETE,
            ) < 0
            {
                return Err(io::Error::last_os_error());
            }
            Ok(Self {
                file,
                deadline: None,
            })
        }
    }
    pub fn wait(
        &mut self,
        conn: &Connection,
        repeat: Option<Instant>,
        image_fd: i32,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let Some(guard) = conn.prepare_read() else {
            return Ok(false);
        };
        let mut flags = libc::POLLIN;
        match conn.flush() {
            Ok(()) => (),
            Err(wayland_client::backend::WaylandError::Io(e))
                if e.kind() == io::ErrorKind::WouldBlock =>
            {
                flags |= libc::POLLOUT
            }
            Err(e) => return Err(e.into()),
        }
        let mut fds = [
            libc::pollfd {
                fd: guard.connection_fd().as_raw_fd(),
                events: flags,
                revents: 0,
            },
            libc::pollfd {
                fd: self.file.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: image_fd,
                events: libc::POLLIN,
                revents: 0,
            },
        ];
        let timeout = self
            .deadline
            .into_iter()
            .chain(repeat)
            .min()
            .map_or(-1, |d| {
                d.saturating_duration_since(Instant::now()).as_millis() as i32 + 1
            });
        if unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as _, timeout) } < 0 {
            let e = io::Error::last_os_error();
            if e.kind() == io::ErrorKind::Interrupted {
                return Ok(false);
            }
            return Err(e.into());
        }
        if fds[0].revents & !libc::POLLOUT != 0 {
            match guard.read() {
                Err(wayland_client::backend::WaylandError::Io(e))
                    if e.kind() == io::ErrorKind::WouldBlock => {}
                res => {
                    res?;
                }
            }
        } else {
            drop(guard)
        }
        if fds[1].revents != 0 {
            let mut buf = [0; 8192];
            while let Ok(n) = self.file.read(&mut buf) {
                if n == 0 {
                    break;
                }
            }
            self.deadline = Some(Instant::now() + Duration::from_millis(120));
        }
        let ready = self.deadline.is_some_and(|d| Instant::now() >= d);
        if ready {
            self.deadline = None
        }
        Ok(ready)
    }
}

#[test]
fn editor_rename_is_visible() {
    use std::{ffi::CString, fs, os::unix::ffi::OsStrExt};
    let dir = std::env::temp_dir().join(format!("shell-lab-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let tmp = dir.join("tmp");
    fs::write(&tmp, "test").unwrap();
    let mut watch = Watch::directory(&CString::new(dir.as_os_str().as_bytes()).unwrap()).unwrap();
    let file = dir.join("theme.toml");
    fs::rename(tmp, &file).unwrap();
    let mut buf = [0; 1024];
    let count = watch.file.read(&mut buf).unwrap();
    fs::remove_file(file).unwrap();
    fs::remove_dir(dir).unwrap();
    assert!(buf[..count].windows(10).any(|w| w == b"theme.toml"));
}
