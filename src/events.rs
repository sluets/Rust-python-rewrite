//! Linux event wait. Own the inotify fd, borrow the Wayland fd only during poll.
use std::{
    fs::File,
    io::{self, Read},
    os::fd::{AsRawFd, FromRawFd},
    time::{Duration, Instant},
};
use wayland_client::Connection;

/// Wait for compositor events, a GUI request, or a snapshot deadline.
/// Return false when the GUI end disconnects.
pub fn wait_workspace_event(
    events: &impl AsRawFd,
    gui: &impl AsRawFd,
    deadline: Option<Instant>,
) -> io::Result<bool> {
    let mut fds = [
        libc::pollfd {
            fd: events.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        },
        libc::pollfd {
            fd: gui.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        },
    ];
    let timeout = deadline.map_or(-1, |due| {
        let millis = due.saturating_duration_since(Instant::now()).as_millis();
        (millis + 1).min(i32::MAX as u128) as i32
    });
    // SAFETY: both descriptors are borrowed for the whole call and fds is
    // writable storage for exactly the number of supplied pollfd entries.
    if unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as _, timeout) } < 0 {
        let error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::Interrupted {
            return Err(error);
        }
    }
    Ok(fds[1].revents & (libc::POLLHUP | libc::POLLERR | libc::POLLNVAL) == 0)
}

pub struct Watch {
    palettes: std::ffi::CString,
    alarm: Option<(i64, File)>,
    file: File,
    deadline: Option<Instant>,
}
impl Watch {
    pub fn new() -> io::Result<Self> {
        Self::directory(c"config")
    }
    fn directory(path: &std::ffi::CStr) -> io::Result<Self> {
        let mut nested = path.to_bytes().to_vec();
        nested.extend_from_slice(b"/themes");
        let palettes = std::ffi::CString::new(nested).expect("CStr contains no interior nul");
        unsafe {
            let fd = libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC);
            if fd < 0 {
                return Err(io::Error::last_os_error());
            }
            let file = File::from_raw_fd(fd);
            if libc::inotify_add_watch(
                fd,
                path.as_ptr(),
                libc::IN_CLOSE_WRITE
                    | libc::IN_MOVED_TO
                    | libc::IN_MOVED_FROM
                    | libc::IN_CREATE
                    | libc::IN_DELETE,
            ) < 0
            {
                return Err(io::Error::last_os_error());
            }
            let watch = Self {
                palettes,
                alarm: None,
                file,
                deadline: None,
            };
            watch.watch_palettes()?;
            Ok(watch)
        }
    }
    // inotify watches are not recursive. Re-register after directory swaps.
    // Re-adding the same directory updates its mask without duplicating it.
    fn watch_palettes(&self) -> io::Result<()> {
        // SAFETY: both the file and the NUL-terminated pathname outlive the call.
        let wd = unsafe {
            libc::inotify_add_watch(
                self.file.as_raw_fd(),
                self.palettes.as_ptr(),
                libc::IN_ONLYDIR
                    | libc::IN_CLOSE_WRITE
                    | libc::IN_MOVED_TO
                    | libc::IN_MOVED_FROM
                    | libc::IN_DELETE,
            )
        };
        if wd < 0 {
            let e = io::Error::last_os_error();
            if e.kind() != io::ErrorKind::NotFound {
                return Err(e);
            }
        }
        Ok(())
    }
    pub fn wait(
        &mut self,
        conn: &Connection,
        repeat: Option<Instant>,
        image_fd: i32,
        workspace_fd: i32,
        alarm: Option<i64>,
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
        if self.alarm.as_ref().map(|v| v.0) != alarm {
            self.alarm = match alarm {
                Some(t) => Some((t, alarm_file(t)?)),
                None => None,
            };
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
                fd: self.alarm.as_ref().map_or(-1, |v| v.1.as_raw_fd()),
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: image_fd,
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: workspace_fd,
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
            if let Err(err) = self.watch_palettes() {
                eprintln!("Palette watch: {err}");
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

// Resolve the next occurrence in the process's local time zone. Searching
// real minutes skips nonexistent DST times and includes both repeated hours.
pub fn next_alarm(minutes: i32, now: i64) -> Option<i64> {
    let start = now.div_euclid(60) * 60;
    (1..=48 * 60).map(|i| start + i * 60).find(|t| {
        let mut local = std::mem::MaybeUninit::<libc::tm>::uninit();
        // SAFETY: localtime_r writes into caller-owned storage and returns null on failure.
        unsafe {
            if libc::localtime_r(t, local.as_mut_ptr()).is_null() {
                return false;
            }
            let local = local.assume_init();
            local.tm_hour * 60 + local.tm_min == minutes
        }
    })
}
pub fn wall_seconds() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

fn alarm_file(at: i64) -> io::Result<File> {
    // SAFETY: take ownership of a new descriptor only after success. The kernel
    // copies the spec during the call. File closes the descriptor on every exit.
    unsafe {
        let fd = libc::timerfd_create(libc::CLOCK_REALTIME, libc::TFD_NONBLOCK | libc::TFD_CLOEXEC);
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        let file = File::from_raw_fd(fd);
        let spec = libc::itimerspec {
            it_interval: libc::timespec {
                tv_sec: 0,
                tv_nsec: 0,
            },
            it_value: libc::timespec {
                tv_sec: at,
                tv_nsec: 0,
            },
        };
        if libc::timerfd_settime(fd, libc::TFD_TIMER_ABSTIME, &spec, std::ptr::null_mut()) < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(file)
    }
}

#[test]
fn local_alarm_deadline_and_one_shot_fd() {
    let first = next_alarm(210, wall_seconds()).unwrap();
    assert_eq!(next_alarm(210, first - 1), Some(first));
    assert!(next_alarm(210, first).unwrap() > first);
    let mut fd = alarm_file(wall_seconds() - 1).unwrap();
    let mut bytes = [0; 8];
    fd.read_exact(&mut bytes).unwrap();
    assert_eq!(u64::from_ne_bytes(bytes), 1);
    assert_eq!(
        fd.read(&mut bytes).unwrap_err().kind(),
        io::ErrorKind::WouldBlock
    );
}

#[test]
fn palette_writes_and_renames_wake_the_config_watch() {
    use std::{ffi::CString, fs, os::unix::ffi::OsStrExt};
    let root = std::env::temp_dir().join(format!("palette-test-{}", std::process::id()));
    let folder = root.join("themes");
    fs::create_dir_all(&folder).unwrap();
    let mut watch = Watch::directory(&CString::new(root.as_os_str().as_bytes()).unwrap()).unwrap();
    let palette = folder.join("nord.toml");
    let mut buf = [0; 8192];
    for replace in [false, true] {
        if replace {
            let temp = folder.join("temp");
            fs::write(&temp, "new").unwrap();
            fs::rename(temp, &palette).unwrap();
        } else {
            fs::write(&palette, "initial").unwrap();
        }
        let count = watch.file.read(&mut buf).unwrap();
        assert!(buf[..count].windows(9).any(|s| s == b"nord.toml"));
    }
    fs::remove_dir_all(root).unwrap();
}
