//! Opt-in MPRIS client. All D-Bus round trips run off the GUI thread.
mod gio;
mod title;
use std::{
    io::{Read, Write},
    os::{fd::AsRawFd, unix::net::UnixStream},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};
pub use title::TitleAnimation;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reading {
    pub owner: String,
    pub title: String,
    pub artist: String,
    pub playing: bool,
    pub toggle: bool,
    pub next: bool,
    pub previous: bool,
}

pub struct Feed {
    receiver: UnixStream,
    latest: Arc<Mutex<Option<Reading>>>,
    requests: mpsc::SyncSender<(Reading, crate::state::Action)>,
    context: Option<Arc<gio::Context>>,
    stopped: Arc<AtomicBool>,
    disconnected: bool,
}

impl Feed {
    pub fn start() -> std::io::Result<Self> {
        let (receiver, mut wake) = UnixStream::pair()?;
        receiver.set_nonblocking(true)?;
        wake.set_nonblocking(true)?;
        let latest = Arc::new(Mutex::new(None));
        let pending = latest.clone();
        let (requests, actions) = mpsc::sync_channel(1);
        let context = gio::Context::new().map(Arc::new);
        let stopped = Arc::new(AtomicBool::new(false));
        if let Some(context) = context.clone() {
            let stop = stopped.clone();
            std::thread::Builder::new()
                .name("mpris".into())
                .spawn(move || {
                    let _guard = context.enter();
                    let Some(mut players) = gio::Players::connect() else {
                        eprintln!("MPRIS session bus unavailable");
                        return;
                    };
                    let mut current = Reading::default();
                    loop {
                        if stop.load(Ordering::Relaxed) {
                            break;
                        }
                        players.refresh_names();
                        let reading = players.reading(&current);
                        if current != reading {
                            current = reading.clone();
                            *pending.lock().unwrap() = Some(reading);
                            if wake
                                .write(&[1])
                                .is_err_and(|e| e.kind() != std::io::ErrorKind::WouldBlock)
                            {
                                break;
                            }
                        }
                        while let Ok((reading, action)) = actions.try_recv() {
                            if stop.load(Ordering::Relaxed) {
                                return;
                            }
                            players.control(&reading, action);
                        }
                        if players.closed() {
                            *pending.lock().unwrap() = Some(Reading::default());
                            let _ = wake.write(&[1]);
                            break;
                        }
                        // GLib dispatches D-Bus signals; a GUI action or shutdown
                        // explicitly wakes the context. There is no refresh timer.
                        context.iterate();
                    }
                })?;
        }
        Ok(Self {
            receiver,
            latest,
            requests,
            context,
            stopped,
            disconnected: false,
        })
    }

    pub fn fd(&self) -> i32 {
        if self.disconnected {
            -1
        } else {
            self.receiver.as_raw_fd()
        }
    }

    pub fn take(&mut self) -> Option<Reading> {
        let mut bytes = [0; 64];
        loop {
            match self.receiver.read(&mut bytes) {
                Ok(0) => {
                    self.disconnected = true;
                    break;
                }
                Ok(_) => {}
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(_) => break,
            }
        }
        self.latest.lock().unwrap().take()
    }

    pub fn request(&self, reading: &Reading, action: crate::state::Action) {
        if self.requests.try_send((reading.clone(), action)).is_ok()
            && let Some(context) = &self.context
        {
            context.wake();
        }
    }
}

impl Drop for Feed {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::Relaxed);
        if let Some(context) = &self.context {
            context.wake();
        }
    }
}

#[test]
#[ignore = "requires the private MPRIS fixture"]
fn private_player_round_trip() {
    use crate::state::Action;
    let mut feed = Feed::start().unwrap();
    let mut reading = next_reading(&mut feed);
    assert_eq!(reading.title, "First Song");
    assert_eq!(reading.artist, "Test Artist");
    assert!(!reading.playing);
    for (action, playing, title) in [
        (Action::Media, true, "First Song"),
        (Action::Track(1), true, "Café 月"),
        (Action::Track(-1), true, "First Song"),
        (Action::Media, false, "First Song"),
    ] {
        feed.request(&reading, action);
        reading = next_reading(&mut feed);
        assert_eq!(reading.playing, playing);
        assert_eq!(reading.title, title);
    }
    // This separate D-Bus connection models a click in Tauon or another bar.
    let external = gio::Players::connect().unwrap();
    external.control(&reading, Action::Track(1));
    reading = next_reading(&mut feed);
    assert_eq!(reading.title, "Café 月");
    external.control(&reading, Action::Track(-1));
    reading = next_reading(&mut feed);
    assert_eq!(reading.title, "First Song");
    // Stay idle longer than the former polling interval. The fixture counts
    // initial GetAll calls and rejects any repeated property fetch.
    let mut event = libc::pollfd {
        fd: feed.fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    assert_eq!(unsafe { libc::poll(&mut event, 1, 2200) }, 0);
}

#[cfg(test)]
fn next_reading(feed: &mut Feed) -> Reading {
    let mut event = libc::pollfd {
        fd: feed.fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    // SAFETY: one valid borrowed poll descriptor lives for the call.
    assert_eq!(
        unsafe { libc::poll(&mut event, 1, 1000) },
        1,
        "Media signal did not arrive within one second"
    );
    feed.take().expect("media update")
}

#[test]
#[ignore = "requires the private MPRIS fixture"]
fn private_player_lifecycle() {
    let mut feed = Feed::start().unwrap();
    let reading = next_reading(&mut feed);
    let external = gio::Players::connect().unwrap();
    external.fixture_name(&reading.owner, c"RemovePlayer");
    assert_eq!(next_reading(&mut feed), Reading::default());
    external.fixture_name(&reading.owner, c"RestorePlayer");
    assert_eq!(next_reading(&mut feed), reading);
}
