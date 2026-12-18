//! Song-title formatting and the Python bar's character-replacement animation.
#![forbid(unsafe_code)]
use super::Reading;
use std::time::{Duration, Instant};

const STEP: Duration = Duration::from_millis(10);

impl Reading {
    pub fn bar_title(&self, max_title_chars: u32) -> String {
        if self.owner.is_empty() {
            return "No media".into();
        }
        let title = if self.title.is_empty() {
            "Unknown track"
        } else {
            &self.title
        };
        let title = if max_title_chars > 0
            && let Some((index, _)) = title.char_indices().nth(max_title_chars as usize)
        {
            format!("{}…", &title[..index])
        } else {
            title.into()
        };
        if self.artist.is_empty() {
            title
        } else {
            format!("{} - {title}", self.artist)
        }
    }
}

/// All output bars draw this same sampled title. Only the GUI owns the state.
/// The deadline exists only during a transition, so an idle player never wakes
/// the GUI to animate, nor does animation generate any D-Bus traffic.
#[derive(Default)]
pub struct TitleAnimation {
    visible: String,
    target: String,
    change: Option<Change>,
}

struct Change {
    old: Vec<char>,
    new: Vec<char>,
    started: Instant,
    step: usize,
}

impl TitleAnimation {
    pub fn text(&self) -> &str {
        &self.visible
    }

    pub fn retarget(&mut self, target: String, animate: bool, now: Instant) {
        if !animate {
            self.visible = target.clone();
            self.target = target;
            self.change = None;
            return;
        }
        if target == self.target {
            return;
        }
        self.target = target;
        if self.target == self.visible {
            self.change = None;
        } else {
            // Just like Python, restart from the currently displayed mixed
            // string when a new track interrupts an unfinished transition.
            self.change = Some(Change {
                old: self.visible.chars().collect(),
                new: self.target.chars().collect(),
                started: now,
                step: 0,
            });
        }
    }

    pub fn deadline(&self) -> Option<Instant> {
        let change = self.change.as_ref()?;
        Some(
            change.started
                + Duration::from_millis((change.step as u64 + 1) * STEP.as_millis() as u64),
        )
    }

    pub fn advance(&mut self, now: Instant) -> bool {
        let Some(change) = &mut self.change else {
            return false;
        };
        // Python slices Unicode characters, not UTF-8 bytes. The elapsed time
        // also catches up when a compositor frame or a GUI event runs late.
        let total = change.old.len().max(change.new.len());
        let elapsed = now.saturating_duration_since(change.started).as_millis();
        let step = (elapsed / STEP.as_millis()).min(total as u128) as usize;
        if step <= change.step {
            return false;
        }
        change.step = step;
        let next: String = change
            .new
            .iter()
            .take(step)
            .chain(change.old.iter().skip(step))
            .collect();
        let changed = next != self.visible;
        self.visible = next;
        if step == total {
            self.change = None;
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn python_replacement_shortens_and_lengthens_by_character() {
        let start = Instant::now();
        let mut title = TitleAnimation::default();
        title.retarget("abcdef".into(), false, start);
        title.retarget("XYZ".into(), true, start);
        assert_eq!(title.deadline(), Some(start + STEP));
        assert_eq!(title.text(), "abcdef");
        for (index, expected) in ["Xbcdef", "XYcdef", "XYZdef", "XYZef", "XYZf", "XYZ"]
            .into_iter()
            .enumerate()
        {
            assert!(title.advance(start + STEP * (index as u32 + 1)));
            assert_eq!(title.text(), expected);
        }
        assert_eq!(title.deadline(), None);
        let start = start + STEP * 6;
        title.retarget("Café 月".into(), true, start);
        assert!(title.advance(start + STEP * 4));
        assert_eq!(title.text(), "Café");
        assert!(title.advance(start + STEP * 6));
        assert_eq!(title.text(), "Café 月");
        assert_eq!(title.deadline(), None);
    }

    #[test]
    fn rapid_retarget_starts_from_current_mixed_text_and_ignores_duplicate_target() {
        let start = Instant::now();
        let mut title = TitleAnimation::default();
        title.retarget("abcdef".into(), false, start);
        title.retarget("XYZ123".into(), true, start);
        assert!(title.advance(start + STEP * 2));
        assert_eq!(title.text(), "XYcdef");
        let restart = start + STEP * 2;
        title.retarget("月é".into(), true, restart);
        title.retarget("月é".into(), true, restart + STEP);
        assert_eq!(title.deadline(), Some(restart + STEP));
        assert!(title.advance(restart + STEP));
        assert_eq!(title.text(), "月Ycdef");
        assert!(title.advance(restart + STEP * 6));
        assert_eq!(title.text(), "月é");
        assert_eq!(title.deadline(), None);
        title.retarget("Second".into(), true, restart);
        title.retarget("No media".into(), false, restart);
        assert_eq!(title.text(), "No media");
        assert_eq!(title.deadline(), None);
    }

    #[test]
    fn unchanged_prefix_preserves_python_timing_without_unnecessary_draws() {
        let start = Instant::now();
        let mut title = TitleAnimation::default();
        title.retarget("Artist - old".into(), false, start);
        title.retarget("Artist - new".into(), true, start);
        assert!(!title.advance(start + STEP * 9));
        assert_eq!(title.text(), "Artist - old");
        assert_eq!(title.deadline(), Some(start + STEP * 10));
        assert!(title.advance(start + STEP * 10));
        assert_eq!(title.text(), "Artist - nld");
        assert!(title.advance(start + STEP * 12));
        assert_eq!(title.text(), "Artist - new");
        assert_eq!(title.deadline(), None);
    }

    #[test]
    fn title_format_respects_character_limit() {
        let reading = Reading {
            owner: ":1.42".into(),
            title: "Café 月".into(),
            artist: "Artist".into(),
            ..Default::default()
        };
        assert_eq!(reading.bar_title(4), "Artist - Café…");
        assert_eq!(reading.bar_title(0), "Artist - Café 月");
        assert_eq!(Reading::default().bar_title(0), "No media");
    }
}
