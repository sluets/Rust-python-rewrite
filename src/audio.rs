//! Live output state and typed controls from the PulseAudio-compatible server.
//! The native worker subscribes before discovery and owns all service calls.
#![deny(unsafe_code)]
#[allow(unsafe_code)]
mod pulse;

use std::{
    io::{self, Read, Write},
    os::{fd::AsRawFd, unix::net::UnixStream},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Output {
    pub index: u32,
    pub name: String,
    pub description: String,
    pub volume: u32,
    pub muted: bool,
    channels: Vec<u32>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub connected: bool,
    pub outputs: Vec<Output>,
    pub default: Option<u32>,
}
impl Snapshot {
    pub fn selected(&self) -> Option<&Output> {
        self.outputs
            .iter()
            .find(|output| Some(output.index) == self.default)
    }
}
fn volume_level(snapshot: Option<&Snapshot>) -> usize {
    match snapshot.and_then(Snapshot::selected) {
        Some(output) if output.muted || output.volume == 0 => 0,
        Some(output) if output.volume <= 33 => 1,
        Some(output) if output.volume <= 66 => 2,
        _ => 3,
    }
}

pub fn volume_glyph(snapshot: Option<&Snapshot>) -> &'static str {
    ["\u{f075f}", "\u{f026}", "\u{f027}", "\u{f028}"][volume_level(snapshot)]
}

/// Resolve the installed status images once, independently of render frames.
pub struct VolumeIcons {
    paths: [Option<String>; 4],
}

impl VolumeIcons {
    pub fn discover() -> Self {
        use crate::desktop::icons::Icons;
        let legacy = Icons::themed("AdwaitaLegacy", &["22x22/legacy", "24x24/legacy"]);
        let symbolic = Icons::themed("Adwaita", &["symbolic/status"]);
        let paths = ["muted", "low", "medium", "high"].map(|level| {
            legacy
                .find(&format!("audio-volume-{level}"))
                .or_else(|| symbolic.find(&format!("audio-volume-{level}-symbolic")))
        });
        Self { paths }
    }

    pub fn path(&self, snapshot: Option<&Snapshot>) -> Option<&str> {
        let level = volume_level(snapshot);
        self.paths[level].as_deref().or(self.paths[3].as_deref())
    }

    #[cfg(test)]
    pub fn fixture(path: &str) -> Self {
        Self {
            paths: std::array::from_fn(|_| Some(path.into())),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intent {
    Volume(u32, u8),
    Mute(u32, bool),
    Select(u32),
}

struct Shared {
    latest: Mutex<Option<Snapshot>>,
    stopped: AtomicBool,
}
pub struct Feed {
    socket: UnixStream,
    shared: Arc<Shared>,
    requests: mpsc::SyncSender<Intent>,
    mainloop: Arc<pulse::Mainloop>,
    worker: Option<std::thread::JoinHandle<()>>,
    disconnected: bool,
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
        let mainloop = Arc::new(pulse::Mainloop::new()?);
        let (requests, intents) = mpsc::sync_channel(32);
        let worker = {
            let shared = shared.clone();
            let mainloop = mainloop.clone();
            std::thread::Builder::new()
                .name("audio-events".into())
                .spawn(move || pulse::serve(mainloop, &shared, wake, intents))?
        };
        Ok(Self {
            socket,
            shared,
            requests,
            mainloop,
            worker: Some(worker),
            disconnected: false,
        })
    }
    pub fn fd(&self) -> i32 {
        if self.disconnected {
            -1
        } else {
            self.socket.as_raw_fd()
        }
    }
    pub fn take(&mut self) -> Option<Snapshot> {
        if self.disconnected {
            return None;
        }
        let mut bytes = [0; 64];
        loop {
            match self.socket.read(&mut bytes) {
                Ok(0) => {
                    self.disconnected = true;
                    return Some(Snapshot::default());
                }
                Ok(_) => (),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(_) => {
                    self.disconnected = true;
                    return Some(Snapshot::default());
                }
            }
        }
        crate::events::lock_exchange(&self.shared.latest).take()
    }
    pub fn request(&self, intent: Intent) {
        if self.requests.try_send(intent).is_ok() {
            self.mainloop.wake();
        }
    }
}
impl Drop for Feed {
    fn drop(&mut self) {
        self.shared.stopped.store(true, Ordering::Release);
        self.mainloop.wake();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
fn publish(shared: &Shared, wake: &mut UnixStream, snapshot: Snapshot) {
    *crate::events::lock_exchange(&shared.latest) = Some(snapshot);
    loop {
        match wake.write(&[1]) {
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            _ => break,
        }
    }
}

/// The music worker owns the desired gain and receives confirmed changes
/// from its own PulseAudio stream, including changes made in pavucontrol.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct StreamTarget {
    pub pid: u32,
    pub generation: u64,
    pub revision: u64,
    pub percent: u16,
}
struct StreamShared {
    target: Mutex<Option<StreamTarget>>,
    stopped: AtomicBool,
}
pub(crate) struct StreamVolume {
    shared: Arc<StreamShared>,
    mainloop: Arc<pulse::Mainloop>,
    worker: Option<std::thread::JoinHandle<()>>,
}
impl StreamVolume {
    pub fn start(report: impl Fn(StreamTarget, u16) + Send + 'static) -> io::Result<Self> {
        let shared = Arc::new(StreamShared {
            target: Mutex::new(None),
            stopped: AtomicBool::new(false),
        });
        let mainloop = Arc::new(pulse::Mainloop::new()?);
        let worker = {
            let shared = shared.clone();
            let mainloop = mainloop.clone();
            std::thread::Builder::new()
                .name("music-volume".into())
                .spawn(move || pulse::serve_stream(mainloop, &shared, report))?
        };
        Ok(Self {
            shared,
            mainloop,
            worker: Some(worker),
        })
    }
    pub fn target(&self, target: Option<StreamTarget>) {
        *crate::events::lock_exchange(&self.shared.target) = target;
        self.mainloop.wake();
        if let Some(worker) = &self.worker {
            worker.thread().unpark();
        }
    }
}
impl Drop for StreamVolume {
    fn drop(&mut self) {
        self.shared.stopped.store(true, Ordering::Release);
        self.mainloop.wake();
        if let Some(worker) = self.worker.take() {
            worker.thread().unpark();
            let _ = worker.join();
        }
    }
}

pub const OUTPUT_ROW_HEIGHT: u32 = 34;
pub fn content_height(count: usize) -> u32 {
    146 + OUTPUT_ROW_HEIGHT * count.max(1) as u32
}
pub fn output_capacity(height: u32) -> usize {
    (height.saturating_sub(146) / OUTPUT_ROW_HEIGHT).max(1) as usize
}

#[test]
fn volume_icon_follows_default_output_level_and_mute() {
    let icons = VolumeIcons {
        paths: ["muted", "low", "medium", "high"].map(|name| Some(name.into())),
    };
    let mut snapshot = Snapshot {
        connected: true,
        default: Some(1),
        outputs: vec![Output {
            index: 1,
            name: "output".into(),
            description: "Output".into(),
            volume: 0,
            muted: false,
            channels: vec![],
        }],
    };
    for (volume, muted, expected, glyph) in [
        (0, false, "muted", "\u{f075f}"),
        (1, false, "low", "\u{f026}"),
        (33, false, "low", "\u{f026}"),
        (34, false, "medium", "\u{f027}"),
        (66, false, "medium", "\u{f027}"),
        (67, false, "high", "\u{f028}"),
        (150, false, "high", "\u{f028}"),
        (100, true, "muted", "\u{f075f}"),
    ] {
        snapshot.outputs[0].volume = volume;
        snapshot.outputs[0].muted = muted;
        assert_eq!(icons.path(Some(&snapshot)), Some(expected));
        assert_eq!(volume_glyph(Some(&snapshot)), glyph);
    }
    assert_eq!(icons.path(None), Some("high"));
}

#[test]
#[ignore = "requires a running PulseAudio-compatible server"]
fn live_audio_snapshot() {
    use std::time::{Duration, Instant};
    let mut feed = Feed::start().unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        crate::events::wait_ipc_event(&feed.socket, &feed.socket, Some(deadline)).unwrap();
        if let Some(snapshot) = feed.take()
            && snapshot.connected
        {
            assert!(!snapshot.outputs.is_empty());
            let selected = snapshot.selected().expect("default output");
            println!(
                "Live audio: {} output(s), default volume={}%, muted={}",
                snapshot.outputs.len(),
                selected.volume,
                selected.muted
            );
            return;
        }
    }
    panic!("no audio snapshot");
}
