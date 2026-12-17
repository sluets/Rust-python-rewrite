//! Elapsed-time transitions. The surface requests the next frame only while
//! the returned sample is active. No animation thread or timer is needed.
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
