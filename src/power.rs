//! Explicit power menu requests. The worker owns all service calls.
#![forbid(unsafe_code)]
use std::{
    io::{self, Read, Write},
    os::{fd::AsRawFd, unix::net::UnixStream},
    path::Path,
    process::Command,
    sync::mpsc,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Shutdown,
    Reboot,
    ExitHyprland,
    ScreenOff,
}
impl Choice {
    pub const ALL: [Self; 4] = [
        Self::Shutdown,
        Self::Reboot,
        Self::ExitHyprland,
        Self::ScreenOff,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Shutdown => "Shutdown",
            Self::Reboot => "Reboot",
            Self::ExitHyprland => "Exit Hyprland",
            Self::ScreenOff => "Screen Off",
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            Self::Shutdown => "⏻",
            Self::Reboot => "↻",
            Self::ExitHyprland => "↪",
            Self::ScreenOff => "☾",
        }
    }
}

pub const DEFAULT_SCREEN_OFF_DELAY_MS: u32 = 3000;

#[derive(Default)]
pub struct ViewState {
    pub pending: bool,
    pub status: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Request {
    choice: Choice,
    delay_ms: u32,
}

fn shutdown_command(program: &Path, choice: Choice) -> Option<Command> {
    let (label, post) = match choice {
        Choice::Shutdown => ("Shutting down…", Some("systemctl poweroff")),
        Choice::Reboot => ("Restarting…", Some("systemctl reboot")),
        Choice::ExitHyprland => ("Exiting Hyprland…", None),
        Choice::ScreenOff => return None,
    };
    let mut command = Command::new(program);
    command.args(["--top-label", label]);
    if let Some(post) = post {
        command.args(["--post-cmd", post]);
    }
    Some(command)
}

fn screen_off_script(delay_ms: u32) -> String {
    // Enable input wake before scheduling a compositor-owned one-shot timer.
    // This changes the current session only and does not edit Hyprland files.
    format!(
        concat!(
            "hl.config({{ misc = {{ mouse_move_enables_dpms = true, key_press_enables_dpms = true }} }}); ",
            "hl.timer(function() hl.dispatch(hl.dsp.dpms({{ action = \"disable\" }})) end, ",
            "{{ timeout = {}, type = \"oneshot\" }})"
        ),
        delay_ms
    )
}

fn execute(request: Request) -> Result<(), String> {
    if let Some(mut command) = shutdown_command(Path::new("hyprshutdown"), request.choice) {
        let status = command
            .status()
            .map_err(|error| format!("Could not start hyprshutdown: {error}"))?;
        if !status.success() {
            return Err(format!("hyprshutdown exited with {status}"));
        }
        return Ok(());
    }
    crate::hyprland::eval(&screen_off_script(request.delay_ms))
        .map_err(|error| format!("Screen Off failed: {error}"))
}

pub struct Feed {
    wake: UnixStream,
    requests: Option<mpsc::SyncSender<Request>>,
    results: mpsc::Receiver<Result<(), String>>,
    worker: Option<std::thread::JoinHandle<()>>,
}
impl Feed {
    pub fn start() -> io::Result<Self> {
        Self::start_with(execute)
    }

    fn start_with(
        execute: impl Fn(Request) -> Result<(), String> + Send + 'static,
    ) -> io::Result<Self> {
        let (wake, mut notify) = UnixStream::pair()?;
        wake.set_nonblocking(true)?;
        let (requests, incoming) = mpsc::sync_channel(1);
        let (outgoing, results) = mpsc::channel();
        let worker = std::thread::Builder::new()
            .name("power-actions".into())
            .spawn(move || {
                for request in incoming {
                    let result = execute(request);
                    if outgoing.send(result).is_err() || notify.write_all(&[1]).is_err() {
                        break;
                    }
                }
            })?;
        Ok(Self {
            wake,
            requests: Some(requests),
            results,
            worker: Some(worker),
        })
    }

    pub fn fd(&self) -> i32 {
        self.wake.as_raw_fd()
    }

    pub fn request(&self, choice: Choice, delay_ms: u32) -> bool {
        self.requests
            .as_ref()
            .is_some_and(|sender| sender.try_send(Request { choice, delay_ms }).is_ok())
    }

    pub fn take(&mut self) -> Option<Result<(), String>> {
        let mut bytes = [0; 32];
        while matches!(self.wake.read(&mut bytes), Ok(n) if n > 0) {}
        self.results.try_recv().ok()
    }
}
impl Drop for Feed {
    fn drop(&mut self) {
        self.requests.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[test]
fn graceful_commands_and_delayed_dpms() {
    for (choice, post) in [
        (Choice::Shutdown, Some("systemctl poweroff")),
        (Choice::Reboot, Some("systemctl reboot")),
        (Choice::ExitHyprland, None),
    ] {
        let command = shutdown_command(Path::new("hyprshutdown"), choice).unwrap();
        let args: Vec<_> = command.get_args().collect();
        assert_eq!(command.get_program(), "hyprshutdown");
        assert_eq!(
            args.windows(2)
                .find(|pair| pair[0] == "--post-cmd")
                .map(|pair| pair[1].to_str().unwrap()),
            post
        );
    }
    assert!(shutdown_command(Path::new("hyprshutdown"), Choice::ScreenOff).is_none());
    let script = screen_off_script(DEFAULT_SCREEN_OFF_DELAY_MS);
    assert!(script.contains("mouse_move_enables_dpms = true"));
    assert!(script.contains("key_press_enables_dpms = true"));
    assert!(
        script
            .contains("hl.timer(function() hl.dispatch(hl.dsp.dpms({ action = \"disable\" })) end")
    );
    assert!(script.contains("timeout = 3000, type = \"oneshot\""));
    assert!(screen_off_script(4500).contains("timeout = 4500"));
}

#[test]
fn worker_returns_success_and_failure_without_real_power_actions() {
    use std::time::{Duration, Instant};
    let mut feed = Feed::start_with(|request| {
        assert_eq!(request.delay_ms, 3000);
        if request.choice == Choice::ScreenOff {
            Ok(())
        } else {
            Err("fixture failure".into())
        }
    })
    .unwrap();
    for choice in [Choice::ScreenOff, Choice::Shutdown] {
        assert!(feed.request(choice, 3000));
        crate::events::wait_ipc_event(
            &feed.wake,
            &feed.wake,
            Some(Instant::now() + Duration::from_secs(3)),
        )
        .unwrap();
        assert_eq!(feed.take().unwrap().is_ok(), choice == Choice::ScreenOff);
    }
}
