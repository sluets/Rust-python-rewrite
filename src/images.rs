//! Bounded file decoding. No Wayland or GL objects cross the thread boundary.
use resvg::{tiny_skia, usvg};
use std::{
    collections::HashSet,
    fs::OpenOptions,
    io::{Cursor, Read, Write},
    os::{
        fd::AsRawFd,
        unix::{fs::OpenOptionsExt, net::UnixStream},
    },
    path::Path,
    sync::{Arc, mpsc},
    thread,
};

pub const MAX_PENDING: usize = 8;
pub const MAX_TEXTURES: usize = 64;
const MAX_BYTES: u64 = 16 * 1024 * 1024;
#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    File(String),
    Pixels(Arc<Pixels>),
}
#[derive(Clone, Debug, PartialEq)]
pub struct Pixels {
    pub width: u32,
    pub height: u32,
    pub bytes: Vec<u8>,
    pub tone_range: [f32; 2],
}

impl Pixels {
    /// StatusNotifierItem pixmaps arrive as network-order ARGB32 bytes.
    pub fn from_tray_pixmap(width: i32, height: i32, data: &[u8]) -> Option<Self> {
        if !(1..=1024).contains(&width)
            || !(1..=1024).contains(&height)
            || data.len() != width as usize * height as usize * 4
        {
            return None;
        }
        let mut rgba = Vec::with_capacity(data.len());
        for pixel in data.chunks_exact(4) {
            rgba.extend_from_slice(&[pixel[1], pixel[2], pixel[3], pixel[0]]);
        }
        Self::from_notification(width, height, width * 4, true, 8, 4, &rgba)
    }

    pub fn from_notification(
        width: i32,
        height: i32,
        stride: i32,
        alpha: bool,
        bits: i32,
        channels: i32,
        data: &[u8],
    ) -> Option<Self> {
        let width = u32::try_from(width).ok()?;
        let height = u32::try_from(height).ok()?;
        let stride = usize::try_from(stride).ok()?;
        let channels = usize::try_from(channels).ok()?;
        if width == 0
            || height == 0
            || width > 4096
            || height > 4096
            || bits != 8
            || channels != if alpha { 4 } else { 3 }
            || data.len() > MAX_BYTES as usize
        {
            return None;
        }
        let row = (width as usize).checked_mul(channels)?;
        let required = stride.checked_mul(height as usize - 1)?.checked_add(row)?;
        if stride < row || data.len() < required {
            return None;
        }
        let mut rgba = Vec::with_capacity(width as usize * height as usize * 4);
        for y in 0..height as usize {
            for pixel in data[y * stride..y * stride + row].chunks_exact(channels) {
                let a = if alpha { pixel[3] } else { 255 };
                rgba.extend(
                    pixel[..3]
                        .iter()
                        .map(|v| ((u16::from(*v) * u16::from(a) + 127) / 255) as u8),
                );
                rgba.push(a);
            }
        }
        let image = image::RgbaImage::from_raw(width, height, rgba)?;
        let image = if width > 320 || height > 320 {
            image::DynamicImage::ImageRgba8(image)
                .thumbnail(320, 320)
                .into_rgba8()
        } else {
            image
        };
        Some(Self::new(image.width(), image.height(), image.into_raw()))
    }

    fn new(width: u32, height: u32, bytes: Vec<u8>) -> Self {
        // Source pixels are premultiplied. Ignore translucent edge pixels
        // when measuring the range so single-tone symbols remain solid.
        let [mut low, mut high] = [1.0_f32, 0.0_f32];
        for pixel in bytes.chunks_exact(4).filter(|pixel| pixel[3] >= 128) {
            let luminance = (0.2126 * f32::from(pixel[0])
                + 0.7152 * f32::from(pixel[1])
                + 0.0722 * f32::from(pixel[2]))
                / f32::from(pixel[3]);
            low = low.min(luminance);
            high = high.max(luminance);
        }
        let tone_range = if high >= low { [low, high] } else { [0., 0.] };
        Self {
            width,
            height,
            bytes,
            tone_range,
        }
    }
}

fn decode(path: &str) -> Option<Pixels> {
    let mut bytes = Vec::new();
    // Media players may supply arbitrary local paths. A named pipe must
    // never block the image worker before the regular-file check.
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK)
        .open(path)
        .ok()?;
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    file.take(MAX_BYTES + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > MAX_BYTES {
        return None;
    }
    if Path::new(path).extension()?.eq_ignore_ascii_case("svg") {
        // Vector assets are local, self-contained paths. Never resolve linked files.
        if bytes.len() > 512 * 1024 {
            return None;
        }
        let options = usvg::Options {
            image_href_resolver: usvg::ImageHrefResolver {
                resolve_data: Box::new(|_, _, _| None),
                resolve_string: Box::new(|_, _| None),
            },
            ..Default::default()
        };
        let tree = usvg::Tree::from_str(std::str::from_utf8(&bytes).ok()?, &options).ok()?;
        let size = tree.size();
        let scale = 192. / size.width().max(size.height());
        let width = (size.width() * scale).round().clamp(1., 192.) as u32;
        let height = (size.height() * scale).round().clamp(1., 192.) as u32;
        let mut pix = tiny_skia::Pixmap::new(width, height)?;
        resvg::render(
            &tree,
            tiny_skia::Transform::from_scale(scale, scale),
            &mut pix.as_mut(),
        );
        return Some(Pixels::new(width, height, pix.take()));
    }
    decode_raster(bytes)
}

pub(crate) fn decode_raster(bytes: Vec<u8>) -> Option<Pixels> {
    let mut reader = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(96 * 1024 * 1024);
    reader.limits(limits);
    let mut rgba = reader.decode().ok()?.into_rgba8();
    // Premultiply before resampling to avoid fringes around transparent pixels.
    for pixel in rgba.pixels_mut() {
        let alpha = u16::from(pixel[3]);
        if alpha < 255 {
            for v in &mut pixel.0[..3] {
                *v = ((u16::from(*v) * alpha + 127) / 255) as u8;
            }
        }
    }
    let thumb = if rgba.width() > 320 || rgba.height() > 320 {
        image::DynamicImage::ImageRgba8(rgba)
            .thumbnail(320, 320)
            .into_rgba8()
    } else {
        rgba
    };
    Some(Pixels::new(thumb.width(), thumb.height(), thumb.into_raw()))
}

type Reply = (String, Option<Pixels>);
pub struct Loader {
    wake: UnixStream,
    jobs: mpsc::SyncSender<(String, String)>,
    done: mpsc::Receiver<Reply>,
    pending: HashSet<String>,
    pub disconnected: bool,
}
impl Loader {
    pub fn new() -> std::io::Result<Self> {
        // A socket wakes the GUI for results and also reports EOF when the
        // worker exits unexpectedly, including during unwinding.
        let (wake, mut signal) = UnixStream::pair()?;
        wake.set_nonblocking(true)?;
        let (jobs, requests) = mpsc::sync_channel::<(String, String)>(MAX_PENDING);
        let (tx, done) = mpsc::sync_channel(MAX_PENDING);
        thread::Builder::new()
            .name("shell-thumbnails".into())
            .spawn(move || {
                for (key, path) in requests {
                    let pixels = std::panic::catch_unwind(|| decode(&path)).unwrap_or_default();
                    if pixels.is_none() {
                        eprintln!("Image unavailable: {path}")
                    }
                    if tx.send((key, pixels)).is_err() {
                        break;
                    }
                    if signal.write_all(&[1]).is_err() {
                        break;
                    }
                }
            })?;
        Ok(Self {
            wake,
            jobs,
            done,
            pending: HashSet::new(),
            disconnected: false,
        })
    }
    #[cfg(test)]
    pub(crate) fn disconnected_fixture() -> Self {
        let (wake, signal) = UnixStream::pair().unwrap();
        wake.set_nonblocking(true).unwrap();
        let (jobs, requests) = mpsc::sync_channel(1);
        let (tx, done) = mpsc::sync_channel(1);
        let mut loader = Self {
            wake,
            jobs,
            done,
            pending: HashSet::new(),
            disconnected: false,
        };
        loader.request("pending.png");
        tx.send(("complete.png".into(), None)).unwrap();
        drop((requests, tx, signal));
        loader
    }
    pub fn fd(&self) -> i32 {
        self.wake.as_raw_fd()
    }
    pub fn request(&mut self, path: &str) -> bool {
        self.request_key(path, path)
    }
    /// Return true when the image is queued or already being decoded.
    pub fn request_key(&mut self, key: &str, path: &str) -> bool {
        if self.pending.contains(key) {
            return true;
        }
        if self.pending.len() >= MAX_PENDING
            || self
                .jobs
                .try_send((key.to_owned(), path.to_owned()))
                .is_err()
        {
            return false;
        }
        self.pending.insert(key.to_owned());
        true
    }
    pub fn has_pending(&self) -> bool {
        !self.pending.is_empty()
    }
    pub fn collect(&mut self) -> Vec<Reply> {
        let mut buffer = [0; 64];
        loop {
            match self.wake.read(&mut buffer) {
                Ok(0) => {
                    self.disconnected = true;
                    break;
                }
                Ok(_) => (),
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(_) => {
                    self.disconnected = true;
                    break;
                }
            }
        }
        let mut replies: Vec<_> = self
            .done
            .try_iter()
            .inspect(|(key, _)| {
                self.pending.remove(key);
            })
            .collect();
        if self.disconnected {
            replies.extend(self.pending.drain().map(|key| (key, None)));
        }
        replies
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_sample_formats_and_alpha() {
        for name in [
            "assets/wallpapers/00.webp",
            "assets/wallpapers/01.png",
            "assets/wallpapers/02.jpg",
            "assets/icons/Terminal.svg",
        ] {
            let p = decode(name).unwrap();
            assert!(p.width <= 320 && p.height <= 320);
            assert_eq!(p.bytes.len(), (p.width * p.height * 4) as usize);
            if name.ends_with("svg") {
                assert_eq!(p.bytes[3], 0);
                assert!(
                    p.bytes
                        .chunks_exact(4)
                        .all(|p| p[..3].iter().all(|&c| c <= p[3]))
                );
            }
        }
        assert!(decode("Cargo.toml").is_none());
        assert!(decode("assets/missing.png").is_none());
    }
    #[test]
    fn worker_disconnect_resolves_pending_jobs() {
        let mut loader = Loader::disconnected_fixture();
        let replies = loader.collect();
        assert!(loader.disconnected);
        assert!(loader.pending.is_empty());
        assert_eq!(replies.len(), 2);
        assert!(
            replies
                .iter()
                .any(|(key, pixels)| key == "pending.png" && pixels.is_none())
        );
    }
    #[test]
    fn bounded_and_deduplicated() {
        let mut l = Loader::new().unwrap();
        for _ in 0..50 {
            l.request("assets/record.svg");
        }
        assert_eq!(l.pending.len(), 1);
        for i in 0..50 {
            l.request(&format!("assets/wallpapers/{i:02}.webp"));
        }
        assert_eq!(l.pending.len(), MAX_PENDING);
        let mut fd = libc::pollfd {
            fd: l.fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: the descriptor and one-element buffer remain live during poll.
        assert_eq!(unsafe { libc::poll(&mut fd, 1, 5000) }, 1);
        assert!(l.collect().first().unwrap().1.is_some());
    }
}
