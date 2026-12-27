//! Event-anchored playback timing and local artwork URI handling.
#![forbid(unsafe_code)]
use super::Reading;
use std::{
    path::Path,
    time::{Duration, Instant},
};

/// Keep the released slider at its target while the player catches up.
/// The playback clock and resume state continue to use actual samples.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SeekPreview {
    pub target: u64,
    pub deadline: Instant,
}

impl SeekPreview {
    pub fn new(target: u64) -> Self {
        Self {
            target,
            deadline: Instant::now() + Duration::from_millis(750),
        }
    }

    pub fn confirmed(self, position: u64) -> bool {
        // Players can round the requested position or clamp it at the end.
        position.abs_diff(self.target) <= 1_000_000
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pub micros: u64,
    pub sampled_at: Instant,
}

impl Reading {
    pub fn position_at(&self, now: Instant) -> Option<u64> {
        let position = self.position?;
        let elapsed = if self.playing {
            now.saturating_duration_since(position.sampled_at)
                .as_micros()
                .saturating_mul(u128::from(self.rate_milli))
                / 1000
        } else {
            0
        };
        let value = position
            .micros
            .saturating_add(elapsed.min(u64::MAX as u128) as u64);
        Some(self.length_us.map_or(value, |length| length.min(value)))
    }

    /// Align the next progress frame with the displayed whole second. Use the
    /// cached player clock so a seek or rate change also moves the deadline.
    pub fn progress_deadline(&self, now: Instant) -> Option<Instant> {
        let position = self.position_at(now)?;
        if !self.playing
            || self.rate_milli == 0
            || self.length_us.is_some_and(|end| position >= end)
        {
            return None;
        }
        let remaining = 1_000_000 - position % 1_000_000;
        let remaining = self
            .length_us
            .map_or(remaining, |end| remaining.min(end - position));
        let micros = (remaining * 1000).div_ceil(u64::from(self.rate_milli));
        // Limit redraws for extreme rates and keep the slider moving at slow rates.
        Some(now + Duration::from_micros(micros.clamp(16_000, 1_000_000)))
    }

    pub fn seekable(&self) -> bool {
        self.can_seek
            && self.length_us.is_some_and(|length| length > 0)
            && self
                .track_id
                .as_ref()
                .is_some_and(|id| id != "/org/mpris/MediaPlayer2/TrackList/NoTrack")
            && self.position.is_some()
    }

    pub fn seek_value(&self, position: u64) -> Option<u8> {
        let length = self.length_us.filter(|length| *length > 0)?;
        Some(
            ((u128::from(position) * 255 + u128::from(length) / 2) / u128::from(length)).min(255)
                as u8,
        )
    }

    pub fn seek_position(&self, value: u8) -> Option<u64> {
        let length = self.length_us.filter(|length| *length > 0)?;
        Some(((u128::from(length) * u128::from(value)) / 255) as u64)
    }

    pub fn same_track(&self, other: &Self) -> bool {
        self.owner == other.owner
            && self.track_id == other.track_id
            && self.title == other.title
            && self.artist == other.artist
    }
}

/// Decode a file URI only. Tauon publishes local thumbnail file URLs.
/// Remote images, nonlocal authorities and malformed escapes stay unavailable.
pub(crate) fn artwork_path(uri: &str) -> Option<String> {
    let body = uri.strip_prefix("file://")?;
    let path = if let Some(path) = body.strip_prefix("localhost/") {
        format!("/{path}")
    } else if body.starts_with('/') {
        body.to_owned()
    } else {
        return None;
    };
    if path.contains(['?', '#']) {
        return None;
    }
    let mut bytes = Vec::with_capacity(path.len());
    let mut iter = path.bytes();
    let hex = |byte: u8| (byte as char).to_digit(16).map(|v| v as u8);
    while let Some(byte) = iter.next() {
        bytes.push(if byte == b'%' {
            hex(iter.next()?)? * 16 + hex(iter.next()?)?
        } else {
            byte
        });
    }
    let path = String::from_utf8(bytes).ok()?;
    if path.contains('\0') || !Path::new(&path).is_absolute() {
        return None;
    }
    let suffix = Path::new(&path).extension()?.to_str()?.to_ascii_lowercase();
    matches!(suffix.as_str(), "png" | "jpg" | "jpeg" | "webp" | "svg").then_some(path)
}

pub fn format_time(micros: u64) -> String {
    let seconds = micros / 1_000_000;
    if seconds >= 3600 {
        format!(
            "{}:{:02}:{:02}",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        )
    } else {
        format!("{}:{:02}", seconds / 60, seconds % 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn progress_follows_fractional_position_rate_and_track_end() {
        let now = Instant::now();
        let mut reading = Reading {
            playing: true,
            rate_milli: 1000,
            position: Some(Position {
                micros: 12_920_000,
                sampled_at: now,
            }),
            ..Default::default()
        };
        assert_eq!(
            reading.progress_deadline(now),
            Some(now + Duration::from_millis(80))
        );
        reading.position.as_mut().unwrap().micros = 108_920_000;
        reading.rate_milli = 2000;
        assert_eq!(
            reading.progress_deadline(now),
            Some(now + Duration::from_millis(40))
        );
        reading.length_us = Some(108_960_000);
        let end = now + Duration::from_millis(20);
        assert_eq!(reading.progress_deadline(now), Some(end));
        assert_eq!(reading.progress_deadline(end), None);
        reading.playing = false;
        assert_eq!(reading.progress_deadline(now), None);
    }

    #[test]
    fn playback_clock_advances_only_when_playing_and_clamps_to_duration() {
        let now = Instant::now();
        let mut reading = Reading {
            playing: true,
            rate_milli: 1500,
            position: Some(Position {
                micros: 20_000_000,
                sampled_at: now,
            }),
            length_us: Some(30_000_000),
            ..Default::default()
        };
        assert_eq!(
            reading.position_at(now + Duration::from_secs(2)),
            Some(23_000_000)
        );
        assert_eq!(
            reading.position_at(now + Duration::from_secs(20)),
            Some(30_000_000)
        );
        reading.playing = false;
        assert_eq!(
            reading.position_at(now + Duration::from_secs(20)),
            Some(20_000_000)
        );
        assert_eq!(
            reading.seek_value(reading.position_at(now).unwrap()),
            Some(170)
        );
        assert_eq!(reading.seek_position(255), Some(30_000_000));
        assert_eq!(format_time(3_661_000_000), "1:01:01");
    }

    #[test]
    fn artwork_uri_decodes_only_supported_local_file_paths() {
        assert_eq!(
            artwork_path("file:///music/My%20Album%20%E6%9C%88.jpg").as_deref(),
            Some("/music/My Album 月.jpg")
        );
        assert_eq!(
            artwork_path("file://localhost/music/cover.png").as_deref(),
            Some("/music/cover.png")
        );
        for invalid in [
            "https://example.com/cover.jpg",
            "file://remote/cover.jpg",
            "file:///bad%ZZ.jpg",
            "file:///bad%00.jpg",
            "file:///secret.txt",
            "file:///cover.jpg#fragment",
        ] {
            assert_eq!(artwork_path(invalid), None);
        }
    }
}
