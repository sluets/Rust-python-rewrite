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
        self.shared.latest.lock().expect("audio snapshot").take()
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
    *shared.latest.lock().expect("audio snapshot") = Some(snapshot);
    loop {
        match wake.write(&[1]) {
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            _ => break,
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
