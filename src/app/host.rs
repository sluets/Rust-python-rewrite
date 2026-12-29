//! Session control and the lifetimes of the resident shell's utility windows.
#![forbid(unsafe_code)]
use super::*;
use std::{
    io::{self, Read, Write},
    net::Shutdown,
    os::{
        fd::AsRawFd,
        unix::net::{UnixListener, UnixStream},
    },
    sync::mpsc,
    time::Duration,
};

#[derive(Clone, Copy)]
pub(super) enum Request {
    Ready,
    Launcher,
    Windows,
    Calculator,
    Wallpapers,
    Theme,
    Timer,
    Power,
}

impl Request {
    fn parse(mode: &str) -> Option<Self> {
        Some(match mode {
            "live-shell" | "live-bar" | "notification-daemon" => Self::Ready,
            "applications" => Self::Launcher,
            "windows" => Self::Windows,
            "calculator" => Self::Calculator,
            "wallpapers" => Self::Wallpapers,
            "theme" => Self::Theme,
            "timer" => Self::Timer,
            "power-menu" => Self::Power,
            _ => return None,
        })
    }
}

pub(crate) fn forward(mode: &str) -> io::Result<bool> {
    if Request::parse(mode).is_none() {
        return Ok(false);
    }
    let address = instance::address("live-shell-v1")?;
    let mut stream = match UnixStream::connect_addr(&address) {
        Ok(stream) => stream,
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::ConnectionRefused | io::ErrorKind::NotFound
            ) =>
        {
            return Ok(false);
        }
        Err(e) => return Err(e),
    };
    if !events::same_user(&stream)? {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Foreign shell owner",
        ));
    }
    stream.set_write_timeout(Some(Duration::from_secs(1)))?;
    stream.set_read_timeout(Some(Duration::from_secs(1)))?;
    stream.write_all(mode.as_bytes())?;
    stream.shutdown(Shutdown::Write)?;
    let mut reply = [0];
    stream.read_exact(&mut reply)?;
    if reply != [1] {
        return Err(io::Error::other("Shell request rejected"));
    }
    Ok(true)
}

pub(super) struct Host {
    _notifications: instance::Instance,
    signal: UnixStream,
    requests: mpsc::Receiver<Request>,
}

impl Host {
    pub fn start() -> io::Result<Self> {
        let notifications = instance::Instance::claim("notification-daemon")?.ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::AddrInUse,
                "Notification daemon already running",
            )
        })?;
        let listener = UnixListener::bind_addr(&instance::address("live-shell-v1")?)?;
        listener.set_nonblocking(true)?;
        let (signal, mut wake) = UnixStream::pair()?;
        signal.set_nonblocking(true)?;
        wake.set_nonblocking(true)?;
        let (send, requests) = mpsc::sync_channel(16);
        std::thread::Builder::new()
            .name("shell-control".into())
            .spawn(move || {
                while events::wait_ipc_event(&listener, &wake, None).unwrap_or(false) {
                    let Ok((mut peer, _)) = listener.accept() else {
                        continue;
                    };
                    if !events::same_user(&peer).unwrap_or(false) {
                        continue;
                    }
                    let timeout = Some(Duration::from_millis(100));
                    if peer.set_read_timeout(timeout).is_err()
                        || peer.set_write_timeout(timeout).is_err()
                    {
                        continue;
                    }
                    let mut bytes = [0; 32];
                    let mut len = 0;
                    let accepted = loop {
                        if len == bytes.len() {
                            break false;
                        }
                        match peer.read(&mut bytes[len..]) {
                            Ok(0) => {
                                let request = std::str::from_utf8(&bytes[..len])
                                    .ok()
                                    .and_then(Request::parse);
                                break request
                                    .is_some_and(|request| send.try_send(request).is_ok());
                            }
                            Ok(count) => len += count,
                            Err(_) => break false,
                        }
                    };
                    if accepted {
                        let _ = wake.write(&[1]);
                    }
                    let _ = peer.write_all(&[u8::from(accepted)]);
                }
            })?;
        Ok(Self {
            _notifications: notifications,
            signal,
            requests,
        })
    }

    pub fn fd(&self) -> i32 {
        self.signal.as_raw_fd()
    }

    pub fn take(&mut self) -> Vec<Request> {
        let _ = self.signal.read(&mut [0; 32]);
        self.requests.try_iter().take(16).collect()
    }
}

impl App {
    pub(super) fn finish_host_windows(
        &mut self,
        queue: &mut wayland_client::EventQueue<Self>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.editor.is_some() && !self.surfaces.contains_key(&0) {
            self.create(0, &queue.handle());
        }
        if self.window_model.is_some() && !self.surfaces.contains_key(&WINDOWS) {
            self.create(WINDOWS, &queue.handle());
        }
        if self.wallpaper_picker.is_some() && !self.model.snapshot().open[1] {
            self.wallpaper_picker = None;
            self.model.clear_wallpapers();
            if let Some(renderer) = &mut self.renderer {
                renderer.end_wallpaper_preload();
            }
            for surface in self.surfaces.values_mut() {
                surface.frames.dirty = true;
            }
        }
        if std::mem::take(&mut self.close_switcher)
            && let Some(mut picker) = self.window_switcher.take()
        {
            let selection = picker.prepare_selection();
            self.remove_host_window(WINDOWS);
            self.window_model = None;
            if let Err(error) = selection {
                eprintln!("Window selection unavailable: {error}");
            } else {
                queue.roundtrip(self)?;
                std::thread::Builder::new()
                    .name("window-selection".into())
                    .spawn(move || {
                        if let Err(error) = picker.apply_selection() {
                            eprintln!("Window selection failed: {error}");
                        }
                    })?;
            }
        }
        if std::mem::take(&mut self.close_launcher) {
            let plan = match self
                .desktop_launcher
                .as_mut()
                .and_then(crate::desktop::Catalog::prepare_move)
            {
                Some(Ok(plan)) => Some(plan),
                Some(Err(error)) => {
                    self.model.launcher_status(error.to_string());
                    if let Some(surface) = self.surfaces.get_mut(&PREVIEW) {
                        surface.frames.dirty = true;
                    }
                    return Ok(());
                }
                None => None,
            };
            self.remove_host_window(PREVIEW);
            self.model.activate_timed(Action::Close(0), 0, 0);
            self.model
                .set_installed_apps(Vec::new(), Vec::new(), None, self.rows());
            self.catalog_startup = None;
            if let Some(mut launcher) = self.desktop_launcher.take() {
                queue.roundtrip(self)?;
                let software = self.software;
                std::thread::Builder::new()
                    .name("launcher-selection".into())
                    .spawn(move || {
                        if let Err(error) = launcher.finish(software, plan) {
                            eprintln!("Application selection failed: {error}");
                        }
                    })?;
            }
        }
        Ok(())
    }

    pub(super) fn remove_host_window(&mut self, id: Id) {
        if self.keyboard_focus == Some(id) {
            self.set_keyboard_focus(None);
        }
        if self.focus == Some(id) {
            self.leave();
        }
        self.surfaces.remove(&id);
    }

    pub(super) fn close_editor(&mut self) {
        if self.host.is_some() {
            self.remove_host_window(0);
            self.editor = None;
        } else {
            self.quit = true;
        }
    }

    pub(super) fn dispatch_window(&mut self, action: Action) {
        let Some(model) = self.window_model.as_mut() else {
            return;
        };
        let Some(switcher) = self.window_switcher.as_mut() else {
            return;
        };
        self.close_switcher |= match action {
            Action::Close(0) => true,
            Action::Choose(0, index) => switcher.select_focus(index),
            Action::MoveWindow(index) => switcher.select_move(model.windows_to_move(index)),
            Action::MarkWindow(_) => {
                model.activate_timed(action, 0, 0);
                false
            }
            _ => false,
        };
    }

    pub(super) fn open_host_window(
        &mut self,
        request: Request,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let id = match request {
            Request::Ready => return Ok(()),
            Request::Timer | Request::Power => {
                self.open_bar_utility(if matches!(request, Request::Timer) {
                    9
                } else {
                    3
                });
                return Ok(());
            }
            Request::Launcher => PREVIEW,
            Request::Windows => WINDOWS,
            Request::Wallpapers => WALL,
            Request::Calculator => PREVIEW + 8,
            Request::Theme => 0,
        };
        if self.surfaces.contains_key(&id) {
            self.bring_to_front(id);
            return Ok(());
        }
        match request {
            Request::Launcher if !self.model.snapshot().open[0] => {
                self.catalog_startup = Some(crate::desktop::CatalogStartup::start(None, false)?);
                self.model
                    .set_installed_apps(Vec::new(), Vec::new(), None, self.rows());
                self.model.launcher_status("Loading applications…".into());
                self.dispatch(Action::Toggle(0));
            }
            Request::Windows if self.window_model.is_none() => {
                let switcher = crate::hyprland::windows::Switcher::open()?;
                let mut model = MockProvider::default();
                model.set_open_windows(
                    switcher.rows(),
                    switcher.destination_name().map(str::to_owned),
                );
                model.activate_timed(Action::Toggle(0), 0, 0);
                self.window_switcher = Some(switcher);
                self.window_model = Some(model);
            }
            Request::Theme if self.editor.is_none() => {
                self.editor = Some(editor::ThemeEditor::open(
                    std::path::Path::new("config"),
                    None,
                )?);
            }
            Request::Wallpapers if self.wallpaper_picker.is_none() => {
                let (picker, status) =
                    crate::wallpaper::Picker::open(self.wallpaper_recovery.as_ref())?;
                self.model.set_wallpapers(picker.previews(), status);
                self.wallpaper_picker = Some(picker);
                if let Some(renderer) = &mut self.renderer {
                    renderer.preload_wallpapers(&self.model.snapshot().wallpapers);
                }
                self.dispatch(Action::Toggle(1));
            }
            Request::Calculator if !self.model.snapshot().open[8] => {
                self.dispatch(Action::Toggle(8));
            }
            _ => {}
        }
        Ok(())
    }
}
