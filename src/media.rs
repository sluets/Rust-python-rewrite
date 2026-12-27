//! Opt-in MPRIS client. All D-Bus round trips run off the GUI thread.
pub(crate) mod gio;
mod position;
mod spotify;
mod title;
pub use position::{Position, format_time};
pub(crate) use position::{SeekPreview, artwork_path};
use std::{
    io::{Read, Write},
    os::{fd::AsRawFd, unix::net::UnixStream},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reading {
    pub connection_generation: u64,
    pub owner: String,
    pub title: String,
    pub artist: String,
    pub playing: bool,
    pub toggle: bool,
    pub next: bool,
    pub previous: bool,
    pub stopped: bool,
    pub track_id: Option<String>,
    pub length_us: Option<u64>,
    pub artwork: Option<String>,
    pub spotify: bool,
    pub cover: Option<Arc<crate::images::Pixels>>,
    pub position: Option<Position>,
    pub rate_milli: u32,
    pub can_seek: bool,
    pub volume_percent: Option<u16>,
    pub can_quit: bool,
}

enum Request {
    Control(Box<Reading>, crate::state::Action),
    RefreshPosition,
}

pub struct Feed {
    receiver: UnixStream,
    latest: Arc<Mutex<Option<Reading>>>,
    requests: mpsc::SyncSender<Request>,
    volume: Arc<Mutex<Option<(Reading, u8)>>>,
    context: Option<Arc<gio::Context>>,
    stopped: Arc<AtomicBool>,
    worker: Option<std::thread::JoinHandle<()>>,
    disconnected: bool,
}

impl Feed {
    #[cfg(test)]
    pub fn start() -> std::io::Result<Self> {
        Self::start_with_notices(false)
    }

    pub fn start_bar() -> std::io::Result<Self> {
        Self::start_with_notices(true)
    }

    fn start_with_notices(notify: bool) -> std::io::Result<Self> {
        let (receiver, mut wake) = UnixStream::pair()?;
        receiver.set_nonblocking(true)?;
        wake.set_nonblocking(true)?;
        let latest = Arc::new(Mutex::new(None));
        let pending = latest.clone();
        let (requests, actions) = mpsc::sync_channel(1);
        let volume = Arc::new(Mutex::new(None::<(Reading, u8)>));
        let pending_volume = volume.clone();
        let context = gio::Context::new().map(Arc::new);
        let stopped = Arc::new(AtomicBool::new(false));
        let worker = if let Some(context) = context.clone() {
            let stop = stopped.clone();
            Some(
                std::thread::Builder::new()
                    .name("mpris".into())
                    .spawn(move || {
                        let _guard = context.enter();
                        let mut generation = 0u64;
                        let mut unavailable = false;
                        while !stop.load(Ordering::Acquire) {
                            if let Some(mut players) = gio::Players::connect() {
                                generation = generation.wrapping_add(1).max(1);
                                let mut current = Reading::default();
                                let mut spotify = spotify::Spotify::default();
                                let mut refresh_position = false;
                                while !stop.load(Ordering::Acquire) && !players.closed() {
                                    players.refresh_names();
                                    let mut reading = players.reading(&current, refresh_position);
                                    if !reading.owner.is_empty() {
                                        reading.connection_generation = generation;
                                    }
                                    refresh_position = false;
                                    if spotify.update(&mut reading, &context) && notify {
                                        players.notify_spotify(&reading);
                                    }
                                    if current != reading {
                                        current = reading.clone();
                                        *crate::events::lock_exchange(&pending) = Some(reading);
                                        if !wake_gui(&mut wake) {
                                            return;
                                        }
                                    }
                                    while let Ok(request) = actions.try_recv() {
                                        if stop.load(Ordering::Acquire) || players.closed() {
                                            break;
                                        }
                                        match request {
                                            Request::Control(reading, action)
                                                if reading.connection_generation == generation =>
                                            {
                                                refresh_position |=
                                                    players.control(&reading, action);
                                            }
                                            Request::RefreshPosition => refresh_position = true,
                                            Request::Control(..) => (),
                                        }
                                    }
                                    let volume =
                                        crate::events::lock_exchange(&pending_volume).take();
                                    if let Some((reading, percent)) = volume
                                        && reading.connection_generation == generation
                                        && !players.closed()
                                        && !stop.load(Ordering::Acquire)
                                    {
                                        players.control(
                                            &reading,
                                            crate::state::Action::MediaVolume(percent),
                                        );
                                    }
                                    // Healthy connections wait solely for events or GUI requests.
                                    if !refresh_position
                                        && !players.closed()
                                        && !stop.load(Ordering::Acquire)
                                    {
                                        context.iterate();
                                    }
                                }
                                if stop.load(Ordering::Acquire) {
                                    break;
                                }
                                *crate::events::lock_exchange(&pending) = Some(Reading::default());
                                if !wake_gui(&mut wake) {
                                    return;
                                }
                                eprintln!("MPRIS session bus disconnected; retrying");
                                unavailable = true;
                            } else if !unavailable {
                                eprintln!("MPRIS session bus unavailable; retrying");
                                unavailable = true;
                            }
                            // Discard queued requests from before discovery. Unique bus
                            // names can be reused after a bus restart.
                            for _ in actions.try_iter() {}
                            crate::events::lock_exchange(&pending_volume).take();
                            std::thread::park_timeout(std::time::Duration::from_secs(1));
                        }
                    })?,
            )
        } else {
            None
        };
        Ok(Self {
            receiver,
            latest,
            requests,
            volume,
            context,
            stopped,
            worker,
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
        crate::events::lock_exchange(&self.latest).take()
    }

    pub fn request(&self, reading: &Reading, action: crate::state::Action) -> bool {
        let queued = if let crate::state::Action::MediaVolume(percent) = action {
            *crate::events::lock_exchange(&self.volume) = Some((reading.clone(), percent));
            true
        } else {
            self.requests
                .try_send(Request::Control(Box::new(reading.clone()), action))
                .is_ok()
        };
        if queued && let Some(context) = &self.context {
            context.wake();
        }
        queued
    }
    pub fn refresh_position(&self) {
        if self.requests.try_send(Request::RefreshPosition).is_ok()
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
        if let Some(worker) = self.worker.take() {
            worker.thread().unpark();
            let _ = worker.join();
        }
    }
}

fn wake_gui(wake: &mut UnixStream) -> bool {
    loop {
        match wake.write(&[1]) {
            Ok(_) => return true,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => return error.kind() == std::io::ErrorKind::WouldBlock,
        }
    }
}

#[cfg(test)]
fn require_private_fixture() {
    assert_eq!(
        std::env::var("SHELL_LAB_PRIVATE_MPRIS").as_deref(),
        Ok("1"),
        "Run this control test through tests/mpris_fixture.py, which creates its own D-Bus session"
    );
}

#[test]
#[ignore = "requires the private bus recovery fixture"]
fn private_session_bus_recovery() {
    use crate::{notifications, state::Action, tray};
    use std::time::{Duration, Instant};
    assert_eq!(
        std::env::var("SHELL_LAB_PRIVATE_RECOVERY").as_deref(),
        Ok("1")
    );
    fn wait<T>(mut receive: impl FnMut() -> Option<T>) -> T {
        let deadline = Instant::now() + Duration::from_secs(6);
        loop {
            if let Some(value) = receive() {
                return value;
            }
            assert!(Instant::now() < deadline, "Recovery update timed out");
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    let mut media = Feed::start().unwrap();
    let mut tray = tray::Feed::start().unwrap();
    let mut notices = notifications::Feed::start().unwrap();
    // A second daemon must never take the name from the active daemon.
    assert!(notifications::Feed::start().is_err());
    println!("recovery ready");

    let old_media = wait(|| media.take().filter(|r| r.title == "First Song"));
    let old_tray = wait(|| tray.take().and_then(|s| s.items.first().cloned()));
    let old_notice = wait(|| notices.take().unwrap().flatten());
    assert_eq!(old_notice.summary, "Before reconnect");
    tray.request(tray::Intent::Context(old_tray.id));
    let old_menu = wait(|| tray.take().and_then(|s| s.menu));
    println!("recovery initial state");

    wait(|| media.take().filter(|r| r.owner.is_empty()));
    wait(|| {
        tray.take()
            .filter(|s| s.items.is_empty() && s.menu.is_none())
    });
    wait(|| notices.take().unwrap().filter(Option::is_none));
    assert!(media.fd() >= 0 && tray.fd() >= 0 && notices.fd() >= 0);
    println!("recovery state cleared");

    let new_media = wait(|| media.take().filter(|r| r.title == "First Song"));
    let new_tray = wait(|| tray.take().and_then(|s| s.items.first().cloned()));
    let new_notice = wait(|| notices.take().unwrap().flatten());
    assert_eq!(
        new_media.owner, old_media.owner,
        "fixture must reuse the unique name"
    );
    assert_ne!(
        new_media.connection_generation,
        old_media.connection_generation
    );
    assert_ne!(new_tray.id, old_tray.id);
    assert_eq!(new_notice.summary, "After reconnect");
    assert_ne!(new_notice.id, old_notice.id);
    assert_ne!(new_notice.generation, old_notice.generation);
    tray.request(tray::Intent::Context(new_tray.id));
    let new_menu = wait(|| tray.take().and_then(|s| s.menu));
    assert_ne!(new_menu.generation, old_menu.generation);

    media.request(&old_media, Action::Media);
    tray.request(tray::Intent::Activate(old_tray.id));
    tray.request(tray::Intent::MenuRow(old_menu.generation, 1));
    notices.request(notifications::Intent::Dismiss(old_notice.generation));
    std::thread::sleep(Duration::from_millis(300));
    assert!(
        media.take().is_none(),
        "stale playback action changed the new player"
    );
    assert!(
        tray.take().is_none(),
        "stale tray action changed the new menu"
    );
    assert!(
        notices.take().unwrap().is_none(),
        "stale notice action changed the new card"
    );

    media.request(&new_media, Action::Media);
    wait(|| media.take().filter(|r| r.playing));
    tray.request(tray::Intent::MenuRow(new_menu.generation, 1));
    wait(|| tray.take().filter(|s| s.menu.is_none()));
    notices.request(notifications::Intent::Dismiss(new_notice.generation));
    wait(|| notices.take().unwrap().filter(Option::is_none));
    notifications::send_timer_notice("Recovery timer", "00:01").unwrap();
    let timer = wait(|| notices.take().unwrap().flatten());
    assert_eq!(timer.summary, "Recovery timer");
    println!("recovery actions passed");
    // The fixture inspects healthy idle GetAll counts before removing the bus.
    std::thread::sleep(Duration::from_millis(1200));
    assert!(media.take().is_none());
    assert!(tray.take().is_none());
    println!("recovery idle passed");
    // Lose the bus again and stop the workers while their retry waits are active.
    wait(|| media.take().filter(|r| r.owner.is_empty()));
    wait(|| tray.take().filter(|s| s.items.is_empty()));
    wait(|| notices.take().unwrap().filter(Option::is_none));
    let closing = Instant::now();
    drop(media);
    drop(tray);
    drop(notices);
    assert!(
        closing.elapsed() < Duration::from_secs(1),
        "Offline worker shutdown blocked"
    );
    println!("recovery shutdown passed");
}

#[test]
#[ignore = "requires the private MPRIS fixture"]
fn private_player_round_trip() {
    require_private_fixture();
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
    require_private_fixture();
    let mut feed = Feed::start().unwrap();
    let reading = next_reading(&mut feed);
    let external = gio::Players::connect().unwrap();
    external.fixture_name(&reading.owner, c"StopPlayer");
    assert_eq!(next_reading(&mut feed), Reading::default());
    external.fixture_name(&reading.owner, c"PausePlayer");
    assert!(next_reading(&mut feed).same_track(&reading));
    external.fixture_name(&reading.owner, c"RemovePlayer");
    assert_eq!(next_reading(&mut feed), Reading::default());
    external.fixture_name(&reading.owner, c"RestorePlayer");
    let restored = next_reading(&mut feed);
    assert!(restored.same_track(&reading));
    assert_eq!(
        restored.position.map(|p| p.micros),
        reading.position.map(|p| p.micros)
    );
}

#[test]
#[ignore = "requires the private Spotify fixture"]
fn private_spotify_timeline_and_notice() {
    require_private_fixture();
    assert_eq!(
        std::env::var("SHELL_LAB_FIXTURE_SPOTIFY").as_deref(),
        Ok("1")
    );
    use crate::{notifications, state::Action};
    let mut notices = notifications::Feed::start().unwrap();
    let mut feed = Feed::start_bar().unwrap();
    let mut reading = next_reading(&mut feed);
    assert!(reading.spotify && reading.seekable());
    assert_eq!(reading.length_us, Some(180_000_000));
    assert_eq!(reading.position.unwrap().micros, 12_000_000);
    if reading.cover.is_none() {
        reading = next_reading(&mut feed);
    }
    let cover = reading.cover.clone().unwrap();
    assert!(notices.take().unwrap().is_none());
    feed.request(&reading, Action::Media);
    reading = next_reading(&mut feed);
    assert!(reading.playing);
    let mut event = libc::pollfd {
        fd: notices.fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    // SAFETY: the notification feed owns this descriptor throughout the wait.
    assert_eq!(unsafe { libc::poll(&mut event, 1, 1000) }, 1);
    let notice = match notices.take().unwrap().flatten() {
        Some(notice) => notice,
        None => {
            // The deferred native notice clears the previous card first.
            assert_eq!(unsafe { libc::poll(&mut event, 1, 1000) }, 1);
            notices.take().unwrap().flatten().unwrap()
        }
    };
    assert_eq!(notice.app_name, "Shell Lab Spotify");
    assert!(notice.actions.is_empty());
    assert_eq!(notice.body, reading.title);
    assert_eq!(notice.summary, reading.artist);
    assert_eq!(notice.icon, Some(notifications::Icon::Pixels(cover)));
    feed.request(&reading, Action::Seek(128));
    let seek = next_reading(&mut feed);
    assert_eq!(
        seek.position.unwrap().micros,
        reading.seek_position(128).unwrap()
    );
    feed.request(&seek, Action::Media);
    // SetPosition and Seeked can each publish a position before Pause.
    let mut paused = next_reading(&mut feed);
    if paused.playing {
        paused = next_reading(&mut feed);
    }
    assert!(!paused.playing);
    feed.request(&paused, Action::Media);
    assert!(next_reading(&mut feed).playing);
    assert_eq!(unsafe { libc::poll(&mut event, 1, 150) }, 0);
    feed.request(&reading, Action::Media);
    assert!(!next_reading(&mut feed).playing);
}

#[test]
#[ignore = "requires the private MPRIS fixture"]
fn private_player_position_artwork_and_seek() {
    require_private_fixture();
    use crate::state::Action;
    use std::time::{Duration, Instant};
    let mut feed = Feed::start().unwrap();
    let mut reading = next_reading(&mut feed);
    assert_eq!(reading.length_us, Some(180_000_000));
    assert_eq!(reading.position_at(Instant::now()), Some(12_000_000));
    assert!(reading.seekable());
    assert!(
        reading
            .artwork
            .as_deref()
            .is_some_and(|path| path.ends_with("02.jpg") && std::path::Path::new(path).is_file())
    );
    feed.refresh_position();
    reading = next_reading(&mut feed);
    assert_eq!(reading.position_at(Instant::now()), Some(12_000_000));
    let requested = reading.seek_position(128).unwrap();
    feed.request(&reading, Action::Seek(128));
    reading = next_reading(&mut feed);
    assert_eq!(reading.position_at(Instant::now()), Some(requested));
    // A seek can yield both the explicit position response and a Seeked
    // notification. Ignore an equivalent anchor while waiting for the jump.
    let external = gio::Players::connect().unwrap();
    external.fixture_name(&reading.owner, c"JumpExternal");
    let deadline = Instant::now() + Duration::from_secs(1);
    loop {
        reading = next_reading(&mut feed);
        if reading.position_at(Instant::now()) == Some(42_000_000) {
            break;
        }
        assert!(Instant::now() < deadline);
    }
    let stale = reading.clone();
    external.control(&reading, Action::Track(1));
    reading = next_reading(&mut feed);
    assert_eq!(reading.title, "Café 月");
    assert_eq!(reading.length_us, Some(120_000_000));
    assert_eq!(reading.position_at(Instant::now()), Some(0));
    assert!(
        reading
            .artwork
            .as_deref()
            .is_some_and(|path| path.ends_with("03.webp"))
    );
    feed.request(&stale, Action::Seek(200));
    let mut event = libc::pollfd {
        fd: feed.fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    // SAFETY: borrowed poll descriptor lives throughout this bounded wait.
    assert_eq!(
        unsafe { libc::poll(&mut event, 1, 250) },
        0,
        "Stale seek emitted an update"
    );
    external.control(&reading, Action::Track(-1));
    assert_eq!(next_reading(&mut feed).title, "First Song");
}
