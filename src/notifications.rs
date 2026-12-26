//! Single-card desktop notification service. The D-Bus worker owns IDs and
//! deadlines; the GUI receives immutable snapshots and sends typed intents.
#![deny(unsafe_code)]
#[allow(unsafe_code)]
mod gio;

use std::{
    io::{self, Read, Write},
    os::{fd::AsRawFd, unix::net::UnixStream},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

pub use crate::images::Source as Icon;

pub(crate) fn send_timer_notice(summary: &str, body: &str) -> io::Result<()> {
    gio::send_timer_notice(summary, body)
}

pub(crate) fn send_utility_notice(summary: &str, body: &str) -> io::Result<()> {
    gio::send_utility_notice(summary, body)
}

pub(crate) fn send_music_notice(
    session: &crate::media::gio::SessionConnection,
    artist: &str,
    title: &str,
    artwork: Option<&str>,
) -> io::Result<()> {
    gio::send_music_notice(session, artist, title, artwork)
}

pub(crate) fn send_spotify_notice(
    session: &crate::media::gio::SessionConnection,
    reading: &crate::media::Reading,
) -> io::Result<()> {
    gio::send_spotify_notice(session, reading)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Notice {
    pub id: u32,
    pub generation: u64,
    pub app_name: String,
    pub summary: String,
    pub body: String,
    pub icon: Option<Icon>,
    pub actions: Vec<(String, String)>,
    pub resident: bool,
}
impl Notice {
    pub fn extra_height(&self) -> u32 {
        self.actions
            .iter()
            .filter(|(key, _)| key != "default")
            .count()
            .div_ceil(2) as u32
            * 34
    }
}

/// GUI-only text sampled independently from the current D-Bus notification.
/// Primary and secondary lines share a start time, with the summary occupying
/// the primary line when the body is empty.
#[derive(Default)]
pub struct NotificationText {
    pub primary: crate::motion::TextReplacement,
    pub secondary: crate::motion::TextReplacement,
}
impl NotificationText {
    pub fn retarget(&mut self, notice: Option<&Notice>, animate: bool, now: Instant) {
        let (primary, secondary) = match notice {
            Some(notice) if notice.body.is_empty() => (notice.summary.as_str(), ""),
            Some(notice) => (notice.body.as_str(), notice.summary.as_str()),
            None => ("", ""),
        };
        let animate = animate && notice.is_some();
        self.primary.retarget(primary.into(), animate, now);
        self.secondary.retarget(secondary.into(), animate, now);
    }

    pub fn deadline(&self) -> Option<Instant> {
        self.primary
            .deadline()
            .into_iter()
            .chain(self.secondary.deadline())
            .min()
    }

    pub fn advance(&mut self, now: Instant) -> bool {
        let primary_changed = self.primary.advance(now);
        let secondary_changed = self.secondary.advance(now);
        primary_changed || secondary_changed
    }
}

pub(super) struct Incoming {
    replaces: u32,
    app_name: String,
    summary: String,
    body: String,
    icon: Option<Icon>,
    actions: Vec<(String, String)>,
    resident: bool,
    timeout: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intent {
    Dismiss(u64),
    Invoke(u64, usize),
}

#[derive(Default)]
struct Current {
    notice: Option<Notice>,
    deadline: Option<Instant>,
    show_at: Option<Instant>,
    next_id: u32,
    generation: u64,
}

impl Current {
    fn notify(&mut self, mut incoming: Incoming, now: Instant) -> (u32, Option<u32>) {
        // Spotify sends a separate song notice with an opaque action key
        // and a Skip label. Its summary is the track title.
        let native_song = incoming.app_name.eq_ignore_ascii_case("Spotify")
            && incoming
                .actions
                .iter()
                .any(|(_, label)| label.eq_ignore_ascii_case("Skip"));
        if native_song {
            incoming
                .actions
                .retain(|(_, label)| !label.eq_ignore_ascii_case("Skip"));
        }
        let replacement = self
            .notice
            .as_ref()
            .filter(|notice| notice.id == incoming.replaces);
        let superseded = self
            .notice
            .as_ref()
            .filter(|_| replacement.is_none())
            .map(|notice| notice.id);
        let id = replacement.map_or_else(
            || {
                self.next_id = self.next_id.wrapping_add(1).max(1);
                if Some(self.next_id) == superseded {
                    self.next_id = self.next_id.wrapping_add(1).max(1);
                }
                self.next_id
            },
            |notice| notice.id,
        );
        // If the artwork arrived first, acknowledge and retire the duplicate
        // without disturbing the visible card or its expiration.
        if native_song
            && incoming.actions.is_empty()
            && replacement.is_none()
            && self.notice.as_ref().is_some_and(|notice| {
                notice.app_name == "Shell Lab Spotify" && notice.body == incoming.summary
            })
        {
            return (id, Some(id));
        }
        self.generation = self.generation.wrapping_add(1);
        self.deadline = match incoming.timeout {
            0 => None,
            value => Some(now + Duration::from_millis(if value < 0 { 5000 } else { value as u64 })),
        };
        // Allow the bar to finish loading the cover. A standalone daemon
        // still displays the native text after one bounded wait.
        self.show_at = (native_song && incoming.actions.is_empty() && incoming.timeout == -1)
            .then(|| now + Duration::from_secs(1));
        self.notice = Some(Notice {
            id,
            generation: self.generation,
            app_name: incoming.app_name,
            summary: incoming.summary,
            body: incoming.body,
            icon: incoming.icon,
            actions: incoming.actions,
            resident: incoming.resident,
        });
        (id, superseded)
    }

    fn next_deadline(&self) -> Option<Instant> {
        self.show_at.or(self.deadline)
    }

    fn show_if_due(&mut self, now: Instant) -> bool {
        if self.show_at.is_some_and(|at| at <= now) {
            self.show_at = None;
            return true;
        }
        false
    }

    fn close(&mut self, id: u32) -> bool {
        if self.notice.as_ref().is_none_or(|notice| notice.id != id) {
            return false;
        }
        self.notice = None;
        self.deadline = None;
        self.show_at = None;
        true
    }
}

type Update = Option<Notice>;
struct Shared {
    latest: Mutex<Option<Update>>,
    stopped: AtomicBool,
}

pub struct Feed {
    socket: UnixStream,
    shared: Arc<Shared>,
    requests: mpsc::SyncSender<Intent>,
    context: Arc<gio::Context>,
    worker: Option<std::thread::JoinHandle<()>>,
}

impl Feed {
    pub fn start() -> io::Result<Self> {
        let (socket, wake) = UnixStream::pair()?;
        socket.set_nonblocking(true)?;
        wake.set_nonblocking(true)?;
        let shared = Arc::new(Shared {
            latest: Mutex::new(None),
            stopped: AtomicBool::new(false),
        });
        let context =
            Arc::new(gio::Context::new().ok_or_else(|| io::Error::other("GIO unavailable"))?);
        let (requests, intents) = mpsc::sync_channel(16);
        let (ready, startup) = mpsc::sync_channel(1);
        let worker = {
            let shared = shared.clone();
            let context = context.clone();
            std::thread::Builder::new()
                .name("notifications-dbus".into())
                .spawn(move || {
                    gio::serve(context, &shared, wake, intents, ready);
                })?
        };
        startup.recv().map_err(io::Error::other)??;
        Ok(Self {
            socket,
            shared,
            requests,
            context,
            worker: Some(worker),
        })
    }

    pub fn fd(&self) -> i32 {
        self.socket.as_raw_fd()
    }
    pub fn take(&mut self) -> io::Result<Option<Update>> {
        let mut bytes = [0; 128];
        loop {
            match self.socket.read(&mut bytes) {
                Ok(0) => {
                    return Err(io::Error::new(
                        io::ErrorKind::BrokenPipe,
                        "Notification service disconnected",
                    ));
                }
                Ok(_) => (),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) => return Err(error),
            }
        }
        Ok(crate::events::lock_exchange(&self.shared.latest).take())
    }
    pub fn request(&self, intent: Intent) {
        match self.requests.try_send(intent) {
            Ok(()) => self.context.wake(),
            Err(error) => eprintln!("Notification action could not be queued: {error}"),
        }
    }
}
impl Drop for Feed {
    fn drop(&mut self) {
        self.shared.stopped.store(true, Ordering::Release);
        self.context.wake();
        if let Some(worker) = self.worker.take() {
            worker.thread().unpark();
            let _ = worker.join();
        }
    }
}

fn publish(shared: &Shared, wake: &mut UnixStream, notice: &Option<Notice>) {
    *crate::events::lock_exchange(&shared.latest) = Some(notice.clone());
    let _ = wake.write(&[1]);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn incoming(replaces: u32, timeout: i32) -> Incoming {
        Incoming {
            replaces,
            timeout,
            app_name: "Fixture".into(),
            summary: "Summary".into(),
            body: "Body".into(),
            icon: None,
            actions: vec![],
            resident: false,
        }
    }
    #[test]
    fn spotify_song_waits_for_artwork_and_hides_only_its_skip_action() {
        let now = Instant::now();
        let mut current = Current::default();
        let native = || {
            let mut song = incoming(0, -1);
            song.app_name = "Spotify".into();
            song.actions.push(("opaque-id".into(), "Skip".into()));
            song
        };
        let (id, _) = current.notify(native(), now);
        assert!(current.notice.as_ref().unwrap().actions.is_empty());
        assert!(!current.show_if_due(now));
        assert!(current.show_if_due(now + Duration::from_secs(1)));
        assert!(!current.show_if_due(now + Duration::from_secs(2)));
        assert!(current.close(id));

        let (id, _) = current.notify(native(), now);
        let mut rich = incoming(0, -1);
        rich.app_name = "Shell Lab Spotify".into();
        rich.body = "Summary".into();
        let (rich_id, retired) = current.notify(rich, now);
        assert_eq!(retired, Some(id));
        assert!(current.show_at.is_none());
        let (late, retired) = current.notify(native(), now);
        assert_eq!(retired, Some(late));
        assert_eq!(current.notice.as_ref().unwrap().id, rich_id);
        let mut other = incoming(0, -1);
        other.actions.push(("skip".into(), "Skip".into()));
        current.notify(other, now);
        assert_eq!(current.notice.as_ref().unwrap().actions.len(), 1);
        assert!(current.show_at.is_none());
    }

    #[test]
    fn replacement_preserves_id_and_replaces_deadline() {
        let now = Instant::now();
        let mut current = Current::default();
        let (id, superseded) = current.notify(incoming(0, 50), now);
        assert_eq!(superseded, None);
        let generation = current.notice.as_ref().unwrap().generation;
        assert_eq!(current.notify(incoming(id, 0), now), (id, None));
        assert_ne!(current.notice.as_ref().unwrap().generation, generation);
        assert_eq!(current.deadline, None);
        let (second, superseded) = current.notify(incoming(0, -1), now);
        assert_ne!(second, id);
        assert_eq!(superseded, Some(id));
        assert_eq!(current.deadline, Some(now + Duration::from_secs(5)));
        assert!(!current.close(id));
        assert!(current.close(second));
        assert!(!current.close(second));
    }
}

#[test]
#[ignore = "requires the isolated notification fixture"]
fn private_notification_protocol() {
    assert_eq!(
        std::env::var("SHELL_LAB_PRIVATE_NOTIFICATIONS").as_deref(),
        Ok("1")
    );
    assert!(send_timer_notice("Timer finished", "00:10").is_err());
    let mut feed = Feed::start().unwrap();
    println!("notification test ready");
    let mut first_generation = 0;
    let mut finished = false;
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        assert!(Instant::now() < deadline, "notification test timed out");
        crate::events::wait_ipc_event(&feed.socket, &feed.socket, Some(deadline)).unwrap();
        if let Some(update) = feed.take().unwrap() {
            if let Some(notice) = update {
                match notice.summary.as_str() {
                    "raw" => {
                        first_generation = notice.generation;
                        let Some(Icon::Pixels(pixels)) = &notice.icon else {
                            panic!("missing raw RGB icon")
                        };
                        assert_eq!(pixels.bytes, [255, 0, 0, 255, 0, 255, 0, 255]);
                    }
                    "replacement" => {
                        assert_ne!(first_generation, notice.generation);
                        let Some(Icon::Pixels(pixels)) = &notice.icon else {
                            panic!("missing raw RGBA icon")
                        };
                        assert_eq!(pixels.bytes, [100, 50, 25, 128]);
                        feed.request(Intent::Dismiss(first_generation));
                    }
                    "action" => feed.request(Intent::Invoke(notice.generation, 1)),
                    "finish" => {
                        finished = true;
                        feed.request(Intent::Dismiss(notice.generation));
                    }
                    _ => (),
                }
                println!("notice {}", notice.summary);
            } else if finished {
                break;
            }
        }
    }
    send_timer_notice("Timer finished", "00:10").unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        assert!(Instant::now() < deadline, "timer notice was not received");
        crate::events::wait_ipc_event(&feed.socket, &feed.socket, Some(deadline)).unwrap();
        if let Some(Some(notice)) = feed.take().unwrap() {
            assert_eq!(notice.summary, "Timer finished");
            assert_eq!(notice.body, "00:10");
            assert!(notice.actions.is_empty());
            println!("Native timer notification received");
            break;
        }
    }
    send_utility_notice("Utility unavailable", "Could not launch test-program").unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        assert!(Instant::now() < deadline, "utility notice was not received");
        crate::events::wait_ipc_event(&feed.socket, &feed.socket, Some(deadline)).unwrap();
        if let Some(Some(notice)) = feed.take().unwrap() {
            assert_eq!(notice.app_name, "Shell Lab");
            assert_eq!(notice.summary, "Utility unavailable");
            assert_eq!(notice.body, "Could not launch test-program");
            assert!(notice.actions.is_empty());
            println!("Native utility error notification received");
            break;
        }
    }
}
