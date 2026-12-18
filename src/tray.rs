//! Event-driven StatusNotifier host. The GUI sees only immutable item/menu data.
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
};
pub const ITEM_PAGE: usize = 8;
pub const MENU_ROW_HEIGHT: u32 = 34;
pub const MENU_HEADER: u32 = 36;
pub const MENU_SCROLL_FOOTER: u32 = 26;

pub fn menu_content_height(rows: usize) -> u32 {
    MENU_HEADER + MENU_ROW_HEIGHT * rows.max(1) as u32
}
pub fn menu_capacity(height: u32, rows: usize) -> usize {
    let available = height.saturating_sub(MENU_HEADER);
    let fit = (available / MENU_ROW_HEIGHT).max(1) as usize;
    if rows <= fit {
        fit
    } else {
        (available.saturating_sub(MENU_SCROLL_FOOTER) / MENU_ROW_HEIGHT).max(1) as usize
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tooltip {
    pub title: String,
    pub body: String,
    pub icon: Option<crate::images::Source>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub id: u64,
    pub app_id: String,
    pub title: String,
    pub icon: Option<crate::images::Source>,
    pub overlay: Option<crate::images::Source>,
    pub tooltip: Option<Tooltip>,
    pub icon_revision: u64,
    pub attention: bool,
    pub passive: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuRow {
    pub id: i32,
    pub label: String,
    pub enabled: bool,
    pub separator: bool,
    pub submenu: bool,
    pub toggle: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Menu {
    pub item: u64,
    pub generation: u64,
    pub nested: bool,
    pub rows: Vec<MenuRow>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapshot {
    pub items: Vec<Item>,
    pub menu: Option<Menu>,
    pub context_ack: Option<u64>,
}
impl Snapshot {
    pub fn visible(&self) -> impl Iterator<Item = &Item> {
        self.items.iter().filter(|item| !item.passive)
    }
    pub fn dedicated(&self, module: crate::config::Module) -> Option<&Item> {
        let ids: &[&str] = match module {
            crate::config::Module::Network => &["nm-applet"],
            crate::config::Module::Bluetooth => &["blueman", "blueman-applet"],
            _ => return None,
        };
        self.visible()
            .find(|item| ids.contains(&item.app_id.as_str()))
    }
    pub fn remaining<'a>(
        &'a self,
        modules: &'a [crate::config::Module],
    ) -> impl Iterator<Item = &'a Item> + 'a {
        let dedicated = [
            crate::config::Module::Network,
            crate::config::Module::Bluetooth,
        ]
        .map(|module| {
            modules
                .contains(&module)
                .then(|| self.dedicated(module))
                .flatten()
                .map(|item| item.id)
        });
        self.visible()
            .filter(move |item| !dedicated.contains(&Some(item.id)))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intent {
    Activate(u64),
    Context(u64),
    DirectContext(u64, u64),
    Secondary(u64),
    Scroll(u64, i32),
    MenuRow(u64, i32),
    MenuBack(u64),
    MenuClose,
}

struct Shared {
    latest: Mutex<Option<Snapshot>>,
    stopped: AtomicBool,
}
pub struct Feed {
    socket: UnixStream,
    shared: Arc<Shared>,
    requests: mpsc::SyncSender<Intent>,
    context: Arc<crate::media::gio::Context>,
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
        let context = Arc::new(
            crate::media::gio::Context::new().ok_or_else(|| io::Error::other("GIO unavailable"))?,
        );
        let (requests, intents) = mpsc::sync_channel(32);
        let worker = {
            let shared = shared.clone();
            let context = context.clone();
            std::thread::Builder::new()
                .name("status-notifier".into())
                .spawn(move || gio::serve(context, &shared, wake, intents))?
        };
        Ok(Self {
            socket,
            shared,
            requests,
            context,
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
                Err(error) => {
                    eprintln!("Tray worker disconnected: {error}");
                    self.disconnected = true;
                    return Some(Snapshot::default());
                }
            }
        }
        self.shared.latest.lock().expect("tray snapshot").take()
    }
    pub fn request(&self, intent: Intent) {
        if self.requests.try_send(intent).is_ok() {
            self.context.wake();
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

fn publish(shared: &Shared, wake: &mut UnixStream, snapshot: Snapshot) {
    *shared.latest.lock().expect("tray snapshot") = Some(snapshot);
    loop {
        match wake.write(&[1]) {
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            _ => break,
        }
    }
}

#[test]
#[ignore = "requires the private StatusNotifier fixture"]
fn private_tray_round_trip() {
    assert_eq!(std::env::var("SHELL_LAB_PRIVATE_TRAY").as_deref(), Ok("1"));
    let mut feed = Feed::start().unwrap();
    fn wait(feed: &mut Feed, predicate: impl Fn(&Snapshot) -> bool) -> Snapshot {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(4);
        loop {
            assert!(
                std::time::Instant::now() < deadline,
                "tray update timed out"
            );
            crate::events::wait_ipc_event(&feed.socket, &feed.socket, Some(deadline)).unwrap();
            if let Some(snapshot) = feed.take()
                && predicate(&snapshot)
            {
                return snapshot;
            }
        }
    }
    let snapshot = wait(&mut feed, |snapshot| snapshot.items.len() == 1);
    let first = &snapshot.items[0];
    let id = first.id;
    assert_eq!(first.title, "Fixture");
    let Some(crate::images::Source::Pixels(pixels)) = &first.icon else {
        panic!("missing tray pixmap")
    };
    assert_eq!(pixels.bytes, [100, 50, 25, 128]);
    let Some(crate::images::Source::Pixels(overlay)) = &first.overlay else {
        panic!("missing overlay pixmap")
    };
    assert_eq!(overlay.bytes, [255, 0, 0, 255]);
    let tip = first.tooltip.as_ref().unwrap();
    assert_eq!(tip.title, "Fixture tip");
    assert_eq!(tip.body, "Fixture details\nStatus & more");
    let Some(crate::images::Source::Pixels(icon)) = &tip.icon else {
        panic!("missing tooltip pixmap")
    };
    assert_eq!(icon.bytes, [20, 40, 60, 255]);
    println!("tray first item discovered");
    feed.request(Intent::Activate(id));
    feed.request(Intent::Secondary(id));
    feed.request(Intent::Scroll(id, -120));
    feed.request(Intent::DirectContext(id, 42));
    let snapshot = wait(&mut feed, |snapshot| snapshot.menu.is_some());
    assert_eq!(snapshot.context_ack, Some(42));
    let menu = snapshot.menu.unwrap();
    println!("tray root menu received");
    assert_eq!(menu.item, id);
    assert_eq!(menu.rows.len(), 4);
    assert_eq!(menu.rows[0].label, "Open");
    assert!(menu.rows[1].submenu);
    assert!(menu.rows[2].separator);
    assert!(!menu.rows[3].enabled);
    feed.request(Intent::MenuRow(menu.generation, 2));
    let snapshot = wait(&mut feed, |snapshot| {
        snapshot.menu.as_ref().is_some_and(|menu| menu.nested)
    });
    let menu = snapshot.menu.unwrap();
    println!("tray submenu received");
    assert_eq!(menu.rows[0].label, "Play");
    feed.request(Intent::MenuRow(menu.generation, 5));
    wait(&mut feed, |snapshot| snapshot.menu.is_none());
    println!("tray actions complete");
    let snapshot = wait(&mut feed, |snapshot| {
        snapshot
            .items
            .first()
            .is_some_and(|item| item.icon_revision > 1)
    });
    let item = &snapshot.items[0];
    assert_eq!(item.id, id);
    let Some(crate::images::Source::Pixels(pixels)) = &item.icon else {
        panic!("missing refreshed icon")
    };
    assert_eq!(pixels.bytes, [12, 34, 56, 255]);
    println!("tray icon updated");
    let revision = item.icon_revision;
    let snapshot = wait(&mut feed, |snapshot| {
        snapshot
            .items
            .first()
            .is_some_and(|item| item.icon_revision > revision)
    });
    let item = &snapshot.items[0];
    let Some(crate::images::Source::Pixels(overlay)) = &item.overlay else {
        panic!("missing changed overlay")
    };
    assert_eq!(overlay.bytes, [0, 0, 255, 255]);
    println!("tray overlay updated");
    let revision = item.icon_revision;
    let snapshot = wait(&mut feed, |snapshot| {
        snapshot
            .items
            .first()
            .and_then(|item| item.tooltip.as_ref())
            .is_some_and(|tip| tip.body == "Updated tooltip")
    });
    assert_eq!(snapshot.items[0].icon_revision, revision);
    println!("tray tooltip updated");
    let snapshot = wait(&mut feed, |snapshot| {
        snapshot.items.iter().any(|item| item.attention)
    });
    let item = &snapshot.items[0];
    assert_eq!(item.id, id);
    let Some(crate::images::Source::Pixels(pixels)) = &item.icon else {
        panic!("missing attention icon")
    };
    assert_eq!(pixels.bytes, [0, 255, 0, 255]);
    println!("tray attention");
    let snapshot = wait(&mut feed, |snapshot| {
        snapshot.items.iter().any(|item| item.passive)
    });
    assert!(snapshot.visible().next().is_none());
    println!("tray passive");
    let snapshot = wait(&mut feed, |snapshot| snapshot.items.len() == 2);
    let custom = snapshot.visible().next().unwrap();
    assert_eq!(custom.title, "Custom");
    assert_ne!(custom.id, id);
    println!("tray custom item");
    wait(&mut feed, |snapshot| snapshot.items.is_empty());
    println!("tray empty");
}
