//! Spotify artwork is fetched only for the selected player, off the bus thread.
use super::{Reading, gio::Context};
use crate::images::Pixels;
use std::{
    io::Read,
    process::{Command, Stdio},
    sync::{Arc, mpsc},
};

const MAX_BYTES: u64 = 4 * 1024 * 1024;

pub(super) fn is_cover(uri: &str) -> bool {
    uri.strip_prefix("https://i.scdn.co/image/")
        .is_some_and(|id| id.len() == 40 && id.bytes().all(|byte| byte.is_ascii_hexdigit()))
}

fn download(uri: &str) -> Option<Arc<Pixels>> {
    if !is_cover(uri) || std::env::var_os("SHELL_LAB_NO_SPOTIFY_ART").is_some() {
        return None;
    }
    #[cfg(test)]
    if std::env::var_os("SHELL_LAB_PRIVATE_MPRIS").is_some() {
        let bytes = std::fs::read("assets/wallpapers/02.jpg").ok()?;
        return crate::images::decode_raster(bytes).map(Arc::new);
    }
    // Disable curlrc, redirects and TLS key logging. Only the validated CDN
    // URL is passed to curl. Keep the response in memory, including on failure.
    let mut child = Command::new("/usr/bin/curl")
        .args([
            "--disable",
            "--silent",
            "--fail",
            "--proto",
            "=https",
            "--connect-timeout",
            "2",
            "--max-time",
            "4",
            "--max-filesize",
            "4194304",
            "--",
            uri,
        ])
        .env_remove("SSLKEYLOGFILE")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut data = Vec::new();
    let result = child
        .stdout
        .take()?
        .take(MAX_BYTES + 1)
        .read_to_end(&mut data);
    if result.is_err() || data.len() as u64 > MAX_BYTES {
        let _ = child.kill();
        let _ = child.wait();
        return None;
    }
    if !child.wait().ok()?.success() || !data.starts_with(&[0xff, 0xd8, 0xff]) {
        return None;
    }
    crate::images::decode_raster(data).map(Arc::new)
}

type Cover = Option<Arc<Pixels>>;

#[derive(Default)]
pub(super) struct Spotify {
    pending: Option<(String, mpsc::Receiver<Cover>)>,
    completed: Option<(String, Cover)>,
    notified: Option<Reading>,
}

impl Spotify {
    /// One in-flight request and one cached result. A changed selection is
    /// rechecked after completion, so intermediate tracks cannot queue up.
    pub(super) fn update(&mut self, reading: &mut Reading, context: &Arc<Context>) -> bool {
        if let Some((uri, receiver)) = &self.pending {
            let cover = match receiver.try_recv() {
                Ok(pixels) => Some(pixels),
                Err(mpsc::TryRecvError::Disconnected) => Some(None),
                Err(mpsc::TryRecvError::Empty) => None,
            };
            if let Some(cover) = cover {
                self.completed = Some((uri.clone(), cover));
                self.pending = None;
            }
        }
        if !reading.spotify {
            return false;
        }
        if let Some(uri) = reading.artwork.as_deref().filter(|uri| is_cover(uri)) {
            if let Some((_, pixels)) = self.completed.as_ref().filter(|(key, _)| key == uri) {
                reading.cover = pixels.clone();
            } else if self.pending.is_none() {
                let (sender, receiver) = mpsc::sync_channel(1);
                let address = uri.to_owned();
                let wake = context.clone();
                let worker = std::thread::Builder::new()
                    .name("spotify-art".into())
                    .spawn(move || {
                        let pixels =
                            std::panic::catch_unwind(|| download(&address)).unwrap_or_default();
                        let _ = sender.send(pixels);
                        wake.wake();
                    });
                if worker.is_ok() {
                    self.pending = Some((uri.to_owned(), receiver));
                    return false;
                }
                self.completed = Some((uri.to_owned(), None));
            } else {
                return false;
            }
        }
        if !reading.playing
            || reading.title.is_empty()
            || self
                .notified
                .as_ref()
                .is_some_and(|last| last.same_track(reading))
        {
            return false;
        }
        self.notified = Some(reading.clone());
        true
    }
}

#[test]
fn accepts_only_spotify_image_ids() {
    let id = "a".repeat(40);
    assert!(is_cover(&format!("https://i.scdn.co/image/{id}")));
    for invalid in [
        format!("http://i.scdn.co/image/{id}"),
        format!("https://i.scdn.co.evil.example/image/{id}"),
        format!("https://i.scdn.co/image/{id}?x=1"),
        format!("https://i.scdn.co/image/../{id}"),
        format!("https://i.scdn.co/image/{id}/"),
    ] {
        assert!(!is_cover(&invalid));
    }
}
