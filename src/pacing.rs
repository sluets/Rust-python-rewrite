//! A hidden surface can wait indefinitely without holding up other surfaces.
#![forbid(unsafe_code)]

#[derive(Default)]
pub struct Frames {
    pub dirty: bool,
    pub suspended: bool,
    pending: Option<u64>,
}

impl Frames {
    pub fn drawable(&self) -> bool {
        self.dirty && !self.suspended && self.pending.is_none()
    }

    pub fn submitted(&mut self, token: u64) {
        debug_assert!(self.drawable());
        self.pending = Some(token);
        self.dirty = false;
    }

    pub fn completed(&mut self, token: u64, animating: bool) {
        // Preview IDs are reused. A late callback from the old wl_surface
        // must never release the replacement's pending frame.
        if self.pending == Some(token) {
            self.pending = None;
            self.dirty |= animating;
        }
    }
    pub fn invalidate(&mut self) {
        self.pending = None;
        self.dirty = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn withheld_media_callback_does_not_stop_burst_or_bar() {
        let mut media = Frames {
            dirty: true,
            ..Default::default()
        };
        let mut burst = Frames::default();
        let mut bar = Frames::default();
        media.submitted(1);
        for n in 1..=100 {
            media.dirty = true;
            assert!(!media.drawable());
            for (view, token) in [(&mut burst, 2 * n), (&mut bar, 2 * n + 1)] {
                view.dirty = true;
                assert!(view.drawable());
                view.submitted(token);
                view.completed(token, false);
                assert!(!view.drawable());
            }
        }
        media.completed(1, false);
        assert!(media.drawable());
        media.submitted(202);
        media.completed(202, false);
        assert!(!media.drawable());
    }

    #[test]
    fn stale_callback_cannot_release_reopened_preview() {
        let mut frames = Frames {
            dirty: true,
            ..Default::default()
        };
        frames.submitted(42);
        frames.completed(41, true);
        frames.dirty = true;
        assert!(!frames.drawable());
        frames.completed(42, false);
        assert!(frames.drawable());
        frames.submitted(43);
        frames.invalidate();
        assert!(frames.drawable());
        frames.submitted(44);
        frames.completed(43, true);
        assert!(!frames.drawable());
        frames.completed(44, false);
        assert!(!frames.drawable());
    }

    #[test]
    fn suspended_animation_resumes_only_after_both_signals() {
        let mut frames = Frames {
            dirty: true,
            ..Default::default()
        };
        frames.submitted(1);
        frames.suspended = true;
        frames.completed(1, true);
        assert!(!frames.drawable());
        frames.suspended = false;
        assert!(frames.drawable());
        frames.submitted(2);
        frames.suspended = true;
        frames.dirty = true;
        frames.suspended = false;
        assert!(!frames.drawable());
        frames.completed(2, false);
        assert!(frames.drawable());
    }
}
