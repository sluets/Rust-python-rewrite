//! Elapsed-time transitions. Shapes use frame callbacks and character
//! replacements use the shared GUI event deadlines.
#![forbid(unsafe_code)]
use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
pub struct Transition {
    start: Instant,
    from: f32,
    to: f32,
}
impl Transition {
    pub fn fixed(value: f32) -> Self {
        Self {
            start: Instant::now(),
            from: value,
            to: value,
        }
    }
    pub fn sample(self, ms: u32) -> (f32, bool) {
        self.at(self.start.elapsed(), ms)
    }
    fn at(self, elapsed: Duration, ms: u32) -> (f32, bool) {
        if ms == 0 || self.from == self.to || elapsed >= Duration::from_millis(ms.into()) {
            return (self.to, false);
        }
        let remaining = 1. - elapsed.as_secs_f32() * 1000. / ms as f32;
        (self.to + (self.from - self.to) * remaining.powi(3), true)
    }
    pub fn retarget(&mut self, to: f32, ms: u32) {
        let from = self.sample(ms).0;
        *self = if ms == 0 {
            Self::fixed(to)
        } else {
            Self {
                from,
                to,
                start: Instant::now(),
            }
        };
    }
    #[cfg(test)]
    pub fn finish(&mut self) {
        self.from = self.to;
    }
}

#[test]
fn transitions_stop_and_reverse() {
    let mut t = Transition::fixed(0.);
    t.retarget(1., 200);
    assert_eq!(t.at(Duration::from_millis(100), 200), (0.875, true));
    assert_eq!(t.at(Duration::from_millis(200), 200), (1., false));
    assert_eq!(t.at(Duration::ZERO, 0), (1., false));
    t.retarget(0., 0);
    assert_eq!(t.sample(180), (0., false));
}

const STEP: Duration = Duration::from_millis(10);

/// Character-by-character replacement shared by media titles and notifications.
/// The deadline exists only while text is transitioning.
#[derive(Default)]
pub struct TextReplacement {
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

impl TextReplacement {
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
            // string when new text interrupts an unfinished transition.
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
mod text_tests {
    use super::*;

    #[test]
    fn python_replacement_shortens_and_lengthens_by_character() {
        let start = Instant::now();
        let mut title = TextReplacement::default();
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
        let mut title = TextReplacement::default();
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
        title.retarget(String::new(), false, restart);
        assert_eq!(title.text(), "");
        assert_eq!(title.deadline(), None);
    }

    #[test]
    fn unchanged_prefix_preserves_python_timing_without_unnecessary_draws() {
        let start = Instant::now();
        let mut title = TextReplacement::default();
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
}
