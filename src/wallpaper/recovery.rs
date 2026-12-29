//! Reconcile awww with Wayland output announcements, including after hotplug.
use super::{APPLY_TIMEOUT, client, run_client};
use crate::Id;
use std::{
    collections::HashMap,
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

pub struct Recovery {
    // Serialize a picker selection with the query and restore for this host.
    pub(super) client_lock: Arc<Mutex<()>>,
    outputs: HashMap<Id, Arc<AtomicBool>>,
    requests: Option<mpsc::Sender<(String, Arc<AtomicBool>)>>,
    worker: Option<JoinHandle<()>>,
}

impl Recovery {
    pub fn start(initial: &HashMap<Id, String>) -> std::io::Result<Self> {
        let (requests, incoming) = mpsc::channel::<(String, Arc<AtomicBool>)>();
        let client_lock = Arc::new(Mutex::new(()));
        let worker_lock = client_lock.clone();
        let worker = thread::Builder::new()
            .name("wallpaper-recovery".into())
            .spawn(move || {
                for (name, cancelled) in incoming {
                    if !cancelled.load(Ordering::Acquire)
                        && Path::new("target/runtime-cache/awww").is_dir()
                        && let Err(error) =
                            recover(Path::new("awww"), &name, &cancelled, &worker_lock)
                        && !cancelled.load(Ordering::Acquire)
                    {
                        eprintln!("Wallpaper recovery for {name}: {error}");
                    }
                }
            })?;
        let mut recovery = Self {
            client_lock,
            outputs: HashMap::new(),
            requests: Some(requests),
            worker: Some(worker),
        };
        for (&id, name) in initial {
            recovery.add(id, name);
        }
        Ok(recovery)
    }

    pub fn add(&mut self, id: Id, name: &str) {
        // awww treats commas as a list of outputs and an empty name as all.
        if name.is_empty() || name.contains(',') || self.outputs.contains_key(&id) {
            return;
        }
        let cancelled = Arc::new(AtomicBool::new(false));
        self.outputs.insert(id, cancelled.clone());
        if let Some(requests) = &self.requests {
            let _ = requests.send((name.to_owned(), cancelled));
        }
    }

    pub fn remove(&mut self, id: Id) {
        if let Some(cancelled) = self.outputs.remove(&id) {
            cancelled.store(true, Ordering::Release);
            if let Some(worker) = &self.worker {
                worker.thread().unpark();
            }
        }
    }
}

impl Drop for Recovery {
    fn drop(&mut self) {
        for cancelled in self.outputs.values() {
            cancelled.store(true, Ordering::Release);
        }
        self.requests.take();
        if let Some(worker) = self.worker.take() {
            worker.thread().unpark();
            let _ = worker.join();
        }
    }
}

fn recover(
    program: &Path,
    name: &str,
    cancelled: &AtomicBool,
    client_lock: &Mutex<()>,
) -> Result<(), String> {
    // The daemon receives its own Wayland events. Allow its automatic restore
    // to finish first, and retry only if the client or output is unavailable.
    for delay in [350, 500, 1000, 2000] {
        thread::park_timeout(Duration::from_millis(delay));
        if cancelled.load(Ordering::Acquire) {
            return Ok(());
        }
        let Ok(_guard) = client_lock.try_lock() else {
            continue;
        };
        let mut query = client(program);
        query.args(["query", "--json"]);
        let result = run_client(
            query,
            cancelled,
            Instant::now() + Duration::from_secs(2),
            true,
        );
        let Ok(data) = result else {
            continue;
        };
        let state: serde_json::Value = serde_json::from_slice(&data).map_err(|e| e.to_string())?;
        let Some(output) = state[""]
            .as_array()
            .and_then(|outputs| outputs.iter().find(|output| output["name"] == name))
        else {
            continue;
        };
        let display = &output["displaying"];
        if !matches!(display["color"].as_str(), Some("#0" | "#000000"))
            || cancelled.load(Ordering::Acquire)
        {
            return Ok(());
        }
        let mut restore = client(program);
        restore.args(["restore", "--outputs", name]);
        run_client(restore, cancelled, Instant::now() + APPLY_TIMEOUT, false)?;
        eprintln!("Submitted cached wallpaper restore for {name}");
        return Ok(());
    }
    Err("awww output unavailable".into())
}

#[test]
fn restore_only_the_missing_output() {
    use std::{fs, os::unix::fs::PermissionsExt};
    let root = std::env::temp_dir().join(format!("wallpaper-recovery-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let helper = root.join("fake-awww");
    // The fake daemon has a different saved image for each display.
    fs::write(
        &helper,
        r##"#!/bin/sh
case "$1" in
    query)
        printf '%s\n' '{"":[{"name":"DP-1","displaying":{"image":"stripes.png"}},{"name":"DP-2","displaying":{"color":"#0"}}]}'
        ;;
    restore)
        test "$2" = --outputs && test "$3" = DP-2 && test "$#" = 3 || exit 1
        echo "landscape.jpg" >> "$0.restored"
        ;;
    *) exit 1 ;;
esac
"##,
    ).unwrap();
    fs::set_permissions(&helper, fs::Permissions::from_mode(0o700)).unwrap();
    let cancelled = AtomicBool::new(false);
    let client_lock = Mutex::new(());
    recover(&helper, "DP-1", &cancelled, &client_lock).unwrap();
    recover(&helper, "DP-2", &cancelled, &client_lock).unwrap();
    cancelled.store(true, Ordering::Release);
    recover(&helper, "DP-2", &cancelled, &client_lock).unwrap();
    assert_eq!(
        fs::read_to_string(root.join("fake-awww.restored")).unwrap(),
        "landscape.jpg\n"
    );
    fs::remove_dir_all(root).unwrap();
}
