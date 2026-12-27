//! Wayland text selection for the launcher. Transfers share the GUI event loop.
#![forbid(unsafe_code)]
use super::*;
use crate::input::Editor;
use std::{
    io::{self, Read, Write},
    os::fd::{AsFd, AsRawFd},
    time::{Duration, Instant},
};
use wayland_client::protocol::{
    wl_data_device::{self, WlDataDevice},
    wl_data_device_manager::WlDataDeviceManager,
    wl_data_offer::{self, WlDataOffer},
    wl_data_source::{self, WlDataSource},
};

const TEXT: [&str; 3] = ["text/plain;charset=utf-8", "text/plain", "UTF8_STRING"];
// Allow a final CRLF in addition to a full field.
const LIMIT: usize = Editor::MAX_BYTES + 2;

struct Transfer {
    reader: io::PipeReader,
    bytes: Vec<u8>,
    deadline: Instant,
}

impl Transfer {
    fn read(&mut self) -> io::Result<Option<String>> {
        if Instant::now() >= self.deadline {
            return Err(io::ErrorKind::TimedOut.into());
        }
        let mut buffer = [0; LIMIT + 1];
        loop {
            match self.reader.read(&mut buffer) {
                Ok(0) => {
                    let bytes = std::mem::take(&mut self.bytes);
                    return String::from_utf8(bytes)
                        .map(Some)
                        .map_err(|_| io::ErrorKind::InvalidData.into());
                }
                Ok(n) if self.bytes.len() + n <= LIMIT => {
                    self.bytes.extend_from_slice(&buffer[..n])
                }
                Ok(_) => return Err(io::ErrorKind::InvalidData.into()),
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => return Ok(None),
                Err(e) => return Err(e),
            }
        }
    }
}

#[test]
fn clipboard_transfer_is_bounded_and_waits_for_complete_utf8() {
    let (reader, mut writer) = io::pipe().unwrap();
    events::nonblocking(&reader).unwrap();
    let mut transfer = Transfer {
        reader,
        bytes: Vec::new(),
        deadline: Instant::now() + Duration::from_secs(2),
    };
    let text = "猫".as_bytes();
    writer.write_all(&text[..1]).unwrap();
    assert_eq!(transfer.read().unwrap(), None);
    writer.write_all(&text[1..]).unwrap();
    drop(writer);
    assert_eq!(transfer.read().unwrap().as_deref(), Some("猫"));

    for bytes in [vec![b'a'; LIMIT + 1], vec![0xff]] {
        let (reader, mut writer) = io::pipe().unwrap();
        writer.write_all(&bytes).unwrap();
        drop(writer);
        transfer.reader = reader;
        assert_eq!(
            transfer.read().unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }
    transfer.deadline = Instant::now();
    assert_eq!(transfer.read().unwrap_err().kind(), io::ErrorKind::TimedOut);
}

struct Offer {
    proxy: WlDataOffer,
    mime: Option<usize>,
}

impl Drop for Offer {
    fn drop(&mut self) {
        self.proxy.destroy();
    }
}

#[derive(Default)]
pub(super) struct Clipboard {
    manager: Option<(u32, WlDataDeviceManager)>,
    device: Option<WlDataDevice>,
    incoming: Option<Offer>,
    selection: Option<Offer>,
    transfer: Option<Transfer>,
}

impl Clipboard {
    pub fn bind(&mut self, name: u32, registry: &wl_registry::WlRegistry, q: &Q) {
        if self.manager.is_none() {
            self.manager = Some((name, registry.bind(name, 2, q, ())));
        }
    }

    pub fn attach(&mut self, seat: Option<&(u32, wl_seat::WlSeat)>, q: &Q) {
        if self.device.is_none()
            && let (Some((_, manager)), Some((_, seat))) = (&self.manager, seat)
        {
            self.device = Some(manager.get_data_device(seat, q, ()));
        }
    }

    pub fn remove_manager(&mut self, name: u32) {
        if self.manager.as_ref().is_some_and(|(id, _)| *id == name) {
            self.detach();
            self.manager = None;
        }
    }

    pub fn detach(&mut self) {
        self.cancel_paste();
        self.selection = None;
        self.incoming = None;
        if let Some(device) = self.device.take() {
            device.release();
        }
    }

    pub fn cancel_paste(&mut self) {
        self.transfer = None;
    }

    pub fn fd(&self) -> i32 {
        self.transfer.as_ref().map_or(-1, |t| t.reader.as_raw_fd())
    }

    pub fn deadline(&self) -> Option<Instant> {
        self.transfer.as_ref().map(|t| t.deadline)
    }

    fn copy(&self, query: &str, serial: u32, q: &Q) {
        if let (Some((_, manager)), Some(device)) = (&self.manager, &self.device)
            && !query.is_empty()
        {
            let source = manager.create_data_source(q, query.to_owned());
            for mime in TEXT {
                source.offer(mime.into());
            }
            device.set_selection(Some(&source), serial);
        }
    }

    fn paste(&mut self) -> io::Result<()> {
        if let Some(offer) = &self.selection
            && let Some(index) = offer.mime
        {
            let (reader, writer) = io::pipe()?;
            events::nonblocking(&reader)?;
            offer.proxy.receive(TEXT[index].into(), writer.as_fd());
            self.transfer = Some(Transfer {
                reader,
                bytes: Vec::new(),
                deadline: Instant::now() + Duration::from_secs(2),
            });
        }
        Ok(())
    }
}

impl App {
    pub(super) fn clipboard_key(&mut self, key: Key, serial: u32, q: &Q) {
        let model = match self.keyboard_focus {
            Some(PREVIEW) if self.model.snapshot().open[0] => &self.model,
            Some(WINDOWS) if self.window_model.is_some() => self.window_model.as_ref().unwrap(),
            _ => return,
        };
        self.clipboard.cancel_paste();
        if key == Key::Copy {
            self.clipboard
                .copy(&model.snapshot().search.editor.text, serial, q);
        } else if let Err(e) = self.clipboard.paste() {
            eprintln!("Clipboard transfer failed: {e}");
        }
    }

    pub(super) fn finish_paste(&mut self) {
        let Some(transfer) = &mut self.clipboard.transfer else {
            return;
        };
        let text = match transfer.read() {
            Ok(None) => return,
            Ok(Some(text)) => text,
            Err(_) => {
                self.clipboard.cancel_paste();
                return;
            }
        };
        self.clipboard.cancel_paste();
        if self.keyboard_focus == Some(WINDOWS)
            && let Some(model) = &mut self.window_model
            && let Some(surface) = self.surfaces.get_mut(&WINDOWS)
        {
            surface.nav = None;
            surface.hover = None;
            surface.pressed = None;
            surface.frames.dirty = true;
            model.paste_search(&text);
            return;
        }
        if self.keyboard_focus == Some(PREVIEW)
            && let Some(surface) = self.surfaces.get_mut(&PREVIEW)
        {
            surface.nav = None;
            self.suppress_pointer(PREVIEW);
            self.model.paste_search(&text);
        }
    }
}

delegate_noop!(App: ignore WlDataDeviceManager);

impl Dispatch<WlDataDevice, ()> for App {
    wayland_client::event_created_child!(App, WlDataDevice, [
        wl_data_device::EVT_DATA_OFFER_OPCODE => (WlDataOffer, ())
    ]);

    fn event(
        app: &mut Self,
        device: &WlDataDevice,
        event: wl_data_device::Event,
        _: &(),
        _: &Connection,
        _: &Q,
    ) {
        let clipboard = &mut app.clipboard;
        if clipboard.device.as_ref() != Some(device) {
            if let wl_data_device::Event::DataOffer { id } = event {
                id.destroy();
            }
            return;
        }
        match event {
            wl_data_device::Event::DataOffer { id } => {
                clipboard.incoming = Some(Offer {
                    proxy: id,
                    mime: None,
                });
            }
            wl_data_device::Event::Selection { id } => {
                clipboard.cancel_paste();
                clipboard.selection = clipboard
                    .incoming
                    .take()
                    .filter(|offer| id.as_ref() == Some(&offer.proxy));
            }
            // Drag offers are independent of the clipboard.
            wl_data_device::Event::Enter { .. } => clipboard.incoming = None,
            _ => {}
        }
    }
}

impl Dispatch<WlDataOffer, ()> for App {
    fn event(
        app: &mut Self,
        proxy: &WlDataOffer,
        event: wl_data_offer::Event,
        _: &(),
        _: &Connection,
        _: &Q,
    ) {
        if let wl_data_offer::Event::Offer { mime_type } = event
            && let Some(offer) = &mut app.clipboard.incoming
            && offer.proxy == *proxy
            && let Some(index) = TEXT
                .iter()
                .position(|mime| mime.eq_ignore_ascii_case(&mime_type))
            && offer.mime.is_none_or(|current| index < current)
        {
            offer.mime = Some(index);
        }
    }
}

impl Dispatch<WlDataSource, String> for App {
    fn event(
        _: &mut Self,
        source: &WlDataSource,
        event: wl_data_source::Event,
        text: &String,
        _: &Connection,
        _: &Q,
    ) {
        match event {
            wl_data_source::Event::Send { mime_type, fd } if TEXT.contains(&mime_type.as_str()) => {
                let mut file = std::fs::File::from(fd);
                if events::nonblocking(&file).is_ok() {
                    let _ = file.write_all(text.as_bytes());
                }
            }
            wl_data_source::Event::Cancelled => source.destroy(),
            _ => {}
        }
    }
}
