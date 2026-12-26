//! Linux event wait. Own the inotify fd, borrow the Wayland fd only during poll.
use std::{
    fs::File,
    io::{self, Read},
    os::fd::{AsRawFd, FromRawFd},
    time::{Duration, Instant},
};
use wayland_client::Connection;

/// The launcher catalog can outlive its window while blocked in SQLite.
/// Ask the timeout supervisor to terminate its child if the owner exits.
pub fn terminate_supervisor_with_parent(command: &mut std::process::Command) {
    use std::os::unix::process::CommandExt;
    let parent = std::process::id() as libc::pid_t;
    // SAFETY: the post-fork hook captures only the PID. It uses Linux syscalls
    // and allocation-free errors, with no locks or access to shared state.
    unsafe {
        command.pre_exec(move || {
            if libc::prctl(
                libc::PR_SET_PDEATHSIG,
                libc::SIGTERM as libc::c_ulong,
                0,
                0,
                0,
            ) != 0
            {
                return Err(io::Error::last_os_error());
            }
            if libc::getppid() != parent {
                return Err(io::Error::from_raw_os_error(libc::ESRCH));
            }
            Ok(())
        });
    }
}

/// Wait for compositor events, a GUI request, or a snapshot deadline.
/// Return false when the GUI end disconnects.
pub fn wait_ipc_event(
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

pub struct SourceFds {
    pub images: i32,
    pub desktop: i32,
    pub clock: i32,
    pub media: i32,
    pub notifications: i32,
    pub tray: i32,
    pub wallpaper: i32,
    pub power: i32,
    pub audio: i32,
    pub timer: i32,
    pub music: i32,
    pub music_playback: i32,
    pub instance: i32,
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
        sources: SourceFds,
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
                fd: sources.images,
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: sources.desktop,
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: sources.clock,
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: sources.media,
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: sources.notifications,
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: sources.audio,
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: sources.power,
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: sources.wallpaper,
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: sources.music,
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: sources.music_playback,
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: sources.instance,
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: sources.timer,
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: sources.tray,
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
    (1..=48 * 60)
        .map(|i| start + i * 60)
        .find(|&t| local_time(t).is_ok_and(|local| local.tm_hour * 60 + local.tm_min == minutes))
}

pub fn local_time(seconds: i64) -> io::Result<libc::tm> {
    let mut local = std::mem::MaybeUninit::<libc::tm>::uninit();
    // SAFETY: localtime_r writes into caller-owned storage on success.
    unsafe {
        if libc::localtime_r(&seconds, local.as_mut_ptr()).is_null() {
            return Err(io::Error::last_os_error());
        }
        Ok(local.assume_init())
    }
}
pub fn wall_seconds() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

fn alarm_file(at: i64) -> io::Result<File> {
    let file = realtime_timer()?;
    arm_realtime(&file, at, libc::TFD_TIMER_ABSTIME)?;
    Ok(file)
}

fn realtime_timer() -> io::Result<File> {
    // SAFETY: File only takes ownership of a successfully created descriptor.
    unsafe {
        let fd = libc::timerfd_create(libc::CLOCK_REALTIME, libc::TFD_NONBLOCK | libc::TFD_CLOEXEC);
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(File::from_raw_fd(fd))
    }
}

fn arm_realtime(file: &File, at: i64, flags: i32) -> io::Result<()> {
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
    // SAFETY: the owned descriptor stays open and the kernel copies the spec.
    if unsafe { libc::timerfd_settime(file.as_raw_fd(), flags, &spec, std::ptr::null_mut()) } < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

pub struct MinuteTimer(File);

impl MinuteTimer {
    pub fn start() -> io::Result<Self> {
        let timer = Self(realtime_timer()?);
        timer.rearm(wall_seconds())?;
        Ok(timer)
    }

    pub fn fd(&self) -> i32 {
        self.0.as_raw_fd()
    }

    pub fn take(&mut self) -> io::Result<Option<i64>> {
        let mut expirations = [0; 8];
        match self.0.read(&mut expirations) {
            Ok(_) => (),
            Err(error) if error.raw_os_error() == Some(libc::ECANCELED) => (),
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ) =>
            {
                return Ok(None);
            }
            Err(error) => return Err(error),
        }
        let now = wall_seconds();
        self.rearm(now)?;
        Ok(Some(now))
    }

    fn rearm(&self, now: i64) -> io::Result<()> {
        let at = next_minute(now);
        match arm_realtime(
            &self.0,
            at,
            libc::TFD_TIMER_ABSTIME | libc::TFD_TIMER_CANCEL_ON_SET,
        ) {
            // A clock adjustment can race with rearming. The kernel still
            // arms the new deadline when timerfd_settime returns ECANCELED.
            Err(error) if error.raw_os_error() == Some(libc::ECANCELED) => Ok(()),
            result => result,
        }
    }
}

fn next_minute(now: i64) -> i64 {
    now + (60 - now.rem_euclid(60))
}

#[test]
fn wall_clock_deadline_aligns_to_the_next_wall_minute() {
    assert_eq!(next_minute(119), 120);
    assert_eq!(next_minute(120), 180);
    assert_eq!(next_minute(121), 180);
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

// Snapshot and intent slots contain owned, replaceable data. Discard an
// interrupted exchange and allow subsequent publications to repopulate it.
pub fn lock_exchange<T: Default>(slot: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    match slot.lock() {
        Ok(guard) => guard,
        Err(poisoned) => {
            let mut guard = poisoned.into_inner();
            *guard = T::default();
            slot.clear_poison();
            guard
        }
    }
}

#[test]
fn poisoned_exchange_discards_stale_data_and_accepts_updates() {
    let slot = std::sync::Mutex::new(Some(42));
    let _ = std::panic::catch_unwind(|| {
        let _guard = slot.lock().unwrap();
        panic!("simulated producer failure");
    });
    assert_eq!(*lock_exchange(&slot), None);
    *lock_exchange(&slot) = Some(7);
    assert_eq!(*slot.lock().unwrap(), Some(7));
}
