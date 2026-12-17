//! Session-only utility models. No system clock scheduling or external services.
#![forbid(unsafe_code)]
use std::time::{Duration, Instant};

#[derive(Default)]
pub struct Calculator {
    pub display: String,
    pub history: String,
    pub pending: Option<(f64, char)>,
    replace: bool,
}
impl Calculator {
    pub fn value(&self) -> &str {
        if self.display.is_empty() {
            "0"
        } else {
            &self.display
        }
    }
    fn format(n: f64) -> String {
        if !n.is_finite() {
            return "Error".into();
        }
        if n.abs() >= 1e12 || (n != 0. && n.abs() < 1e-8) {
            return format!("{n:.6e}");
        }
        format!("{n:.9}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .into()
    }
    pub fn key(&mut self, key: char) {
        if key == 'C' || self.display == "Error" {
            *self = Self::default();
            if key == 'C' {
                return;
            }
        }
        if key.is_ascii_digit() || key == '.' {
            if self.replace {
                self.display.clear();
                self.replace = false;
                if self.pending.is_none() {
                    self.history.clear()
                }
            }
            if self.display.len() >= 12 {
                return;
            }
            if key == '.' {
                if self.display.contains('.') {
                    return;
                }
                if self.display.is_empty() {
                    self.display.push('0')
                }
            } else if self.display == "0" {
                self.display.clear()
            }
            self.display.push(key);
            return;
        }
        let b = self.value().parse::<f64>().unwrap_or_default();
        match key {
            '←' => {
                if !self.replace {
                    self.display.pop();
                    if self.display == "-" {
                        self.display.clear()
                    }
                }
            }
            '±' | '%' => {
                self.display = Self::format(if key == '±' { -b } else { b / 100. });
                self.replace = false
            }
            '+' | '-' | '*' | '/' | '=' => {
                let mut value = b;
                if let Some((a, op)) = self.pending.take() {
                    if self.replace && key != '=' {
                        value = a
                    } else {
                        value = match op {
                            '+' => a + b,
                            '-' => a - b,
                            '*' => a * b,
                            _ => a / b,
                        };
                        self.history =
                            format!("{} {} {} =", Self::format(a), symbol(op), self.value());
                    }
                }
                self.display = Self::format(value);
                self.replace = true;
                if key != '=' && value.is_finite() {
                    self.pending = Some((value, key));
                    self.history = format!("{} {}", self.display, symbol(key));
                }
            }
            _ => {}
        }
    }
}
pub fn symbol(c: char) -> char {
    match c {
        '*' => '×',
        '/' => '÷',
        '-' => '−',
        _ => c,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tool {
    Edit,
    Type(crate::input::Key),
    Period,
    Page(usize),
    Set(u32),
    Adjust(i32),
    Run,
    Reset,
    Watch,
    Lap,
    Clear,
    Hour(i32),
    Minute(i32),
    Arm,
}
pub struct TimeTools {
    pub page: usize,
    pub duration: u32,
    pub left: u32,
    pub end: Option<Instant>,
    pub paused: bool,
    remaining: Duration,
    pub finished: bool,
    pub watch: Option<Instant>,
    elapsed: Duration,
    pub seconds: u64,
    pub laps: Vec<u64>,
    pub alarm: i32,
    pub alarm_at: Option<i64>,
    pub editor: Option<crate::input::Editor>,
    pub invalid: bool,
    pub tick: Option<Instant>,
}
impl Default for TimeTools {
    fn default() -> Self {
        Self {
            page: 0,
            duration: 300,
            left: 300,
            end: None,
            paused: false,
            remaining: Duration::ZERO,
            finished: false,
            watch: None,
            elapsed: Duration::ZERO,
            seconds: 0,
            laps: vec![],
            alarm: 420,
            alarm_at: None,
            editor: None,
            invalid: false,
            tick: None,
        }
    }
}
pub fn time(n: u64) -> String {
    if n >= 3600 {
        format!("{}:{:02}:{:02}", n / 3600, n / 60 % 60, n % 60)
    } else {
        format!("{:02}:{:02}", n / 60, n % 60)
    }
}
pub fn clock_time(minutes: i32) -> String {
    format!(
        "{}:{:02} {}",
        (minutes / 60 + 11) % 12 + 1,
        minutes % 60,
        if minutes < 720 { "AM" } else { "PM" }
    )
}
fn number(s: &str) -> Option<u32> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}
fn minute(s: &str) -> Option<u32> {
    if s.len() != 2 {
        return None;
    }
    number(s).filter(|n| *n < 60)
}
fn parse_alarm(input: &str) -> Option<i32> {
    let lower = input.trim().to_ascii_lowercase();
    let (value, period) = if let Some(s) = lower.strip_suffix("am") {
        (s, Some(0))
    } else if let Some(s) = lower.strip_suffix("pm") {
        (s, Some(12))
    } else {
        (lower.as_str(), None)
    };
    let (hours, minutes) = value.trim().split_once(':')?;
    if hours.len() > 2 {
        return None;
    }
    let h = number(hours)?;
    let hour = match period {
        Some(offset) if (1..=12).contains(&h) => h % 12 + offset,
        None if h < 24 => h,
        _ => return None,
    };
    Some((hour * 60 + minute(minutes)?) as i32)
}
fn parse_duration(input: &str) -> Option<u32> {
    let parts: Vec<_> = input.trim().split(':').collect();
    let seconds = match parts.as_slice() {
        [s] => number(s)?,
        [m, s] => number(m)?.checked_mul(60)?.checked_add(minute(s)?)?,
        [h, m, s] => number(h)?
            .checked_mul(3600)?
            .checked_add(minute(m)? * 60 + minute(s)?)?,
        _ => return None,
    };
    (seconds < 86400).then_some(seconds)
}
impl TimeTools {
    pub fn bar_state(&self) -> (u32, bool, bool, Option<u64>, Option<i32>) {
        (
            self.left,
            self.paused,
            self.end.is_some(),
            self.watch.map(|_| self.seconds),
            self.alarm_at.map(|_| self.alarm),
        )
    }
    pub fn status(&self) -> Option<String> {
        let mut parts = Vec::new();
        if self.end.is_some() || self.paused {
            parts.push(format!(
                "{} {}",
                if self.paused { "II" } else { "Timer" },
                time(self.left.into())
            ))
        }
        if self.watch.is_some() {
            parts.push(format!("SW {}", time(self.seconds)))
        }
        if self.alarm_at.is_some() {
            parts.push(format!("Alarm {}", clock_time(self.alarm)))
        }
        (!parts.is_empty()).then(|| parts.join("  ·  "))
    }
    pub fn take_alarm(&mut self, now: i64) -> bool {
        if self.alarm_at.is_some_and(|at| now >= at) {
            self.alarm_at = None;
            true
        } else {
            false
        }
    }
    fn schedule(&mut self) {
        self.alarm_at = crate::events::next_alarm(self.alarm, crate::events::wall_seconds());
    }
    fn commit(&mut self) -> bool {
        let Some(e) = &self.editor else { return true };
        // A focus change alone must not stop a running clock or clear laps.
        if e.all {
            self.editor = None;
            return true;
        }
        let s = &e.text;
        match self.page {
            0 => {
                let Some(n) = parse_duration(s).filter(|n| *n > 0) else {
                    return false;
                };
                self.set(n);
            }
            1 => {
                let Some(n) = parse_duration(s) else {
                    return false;
                };
                self.watch = None;
                self.seconds = n.into();
                self.elapsed = Duration::from_secs(self.seconds);
                self.laps.clear();
            }
            _ => {
                let Some(n) = parse_alarm(s) else {
                    return false;
                };
                self.alarm = n;
                if self.alarm_at.is_some() {
                    self.schedule();
                }
            }
        }
        self.editor = None;
        true
    }
    fn edit_action(&mut self, action: Option<Tool>) -> Option<Tool> {
        use crate::input::Key;
        use Tool::*;
        match action? {
            Edit => {
                let text = match self.page {
                    0 => time(self.left.into()),
                    1 => time(self.seconds),
                    _ => clock_time(self.alarm),
                };
                self.editor = Some(crate::input::Editor {
                    caret: text.len(),
                    text,
                    all: true,
                });
                self.invalid = false;
                None
            }
            Type(key) => {
                match key {
                    Key::Escape => self.editor = None,
                    Key::Enter | Key::Tab(_) => self.invalid = !self.commit(),
                    _ => {
                        if let Some(e) = self.editor.as_mut() {
                            if let Key::Text(c) = key
                                && (!"0123456789: aApPmM".contains(c)
                                    || (!e.all && e.text.len() >= 12))
                            {
                                return None;
                            }
                            e.edit(key);
                            self.invalid = false;
                        }
                    }
                }
                None
            }
            op @ (Run | Watch | Arm | Hour(_) | Minute(_) | Period | Adjust(_))
                if self.editor.is_some() =>
            {
                if !self.commit() {
                    self.invalid = true;
                    None
                } else {
                    Some(op)
                }
            }
            op => {
                self.editor = None;
                Some(op)
            }
        }
    }
    fn set(&mut self, n: u32) {
        self.duration = n.clamp(1, 86399);
        self.left = self.duration;
        self.end = None;
        self.paused = false;
        self.finished = false;
    }
    pub fn update(&mut self, action: Option<Tool>, now: Instant, visible: bool) -> bool {
        use Tool::*;
        let mut notify = false;
        if let Some(end) = self.end {
            self.remaining = end.saturating_duration_since(now);
            self.left = self.remaining.as_secs_f64().ceil() as u32;
            if now >= end {
                self.end = None;
                self.finished = true;
                notify = true;
            }
        }
        let elapsed = self.elapsed
            + self
                .watch
                .map_or(Duration::ZERO, |s| now.saturating_duration_since(s));
        self.seconds = elapsed.as_secs();
        if let Some(op) = self.edit_action(action) {
            match op {
                Page(i) => self.page = i,
                Set(n) => self.set(n),
                Adjust(n) => self.set(self.duration.saturating_add_signed(n)),
                Reset => self.set(self.duration),
                Run => {
                    if self.end.take().is_some() {
                        self.paused = true
                    } else {
                        if self.finished {
                            self.left = self.duration;
                        }
                        self.end = Some(
                            now + if self.paused {
                                self.remaining
                            } else {
                                Duration::from_secs(self.left.into())
                            },
                        );
                        self.paused = false;
                        self.finished = false;
                    }
                }
                Watch => {
                    if self.watch.take().is_some() {
                        self.elapsed = elapsed
                    } else {
                        self.watch = Some(now)
                    }
                }
                Lap => {
                    if self.laps.len() == 3 {
                        self.laps.remove(0);
                    }
                    self.laps.push(self.seconds);
                }
                Clear => {
                    self.watch = None;
                    self.elapsed = Duration::ZERO;
                    self.seconds = 0;
                    self.laps.clear();
                }
                Hour(n) => self.alarm = (self.alarm + 60 * n).rem_euclid(1440),
                Minute(n) => self.alarm = (self.alarm + n).rem_euclid(1440),
                Period => self.alarm = (self.alarm + 720) % 1440,
                Arm => {
                    if self.alarm_at.take().is_none() {
                        self.schedule()
                    }
                }
                Edit | Type(_) => unreachable!(),
            }
        }
        if matches!(action, Some(Hour(_) | Minute(_) | Period)) && self.alarm_at.is_some() {
            self.schedule();
        }
        self.tick = self
            .end
            .map(|end| end - Duration::from_secs(self.left.saturating_sub(1).into()));
        if visible && self.watch.is_some() {
            let next =
                now + Duration::from_secs(1) - Duration::from_nanos(elapsed.subsec_nanos().into());
            self.tick = Some(self.tick.map_or(next, |t| t.min(next)));
        }
        notify
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Tool::*;
    #[test]
    fn calculator_inputs_and_error_recovery() {
        let mut c = Calculator::default();
        for (keys, answer) in [
            ("12.5*4=", "50"),
            ("C2+3*2=", "10"),
            ("C6/0=", "Error"),
            ("9-4=", "5"),
            ("C55←±", "-5"),
            ("C25%", "0.25"),
        ] {
            for k in keys.chars() {
                c.key(k)
            }
            assert_eq!(c.value(), answer);
        }
    }
    #[test]
    fn delayed_wakeup_and_single_expiration() {
        let mut t = TimeTools::default();
        let now = Instant::now();
        let at = |n| now + Duration::from_secs(n);
        t.update(Some(Set(10)), now, true);
        t.update(Some(Run), now, true);
        assert_eq!(t.tick, Some(at(1)));
        t.update(Some(Run), at(4), true);
        assert_eq!(t.left, 6);
        assert!(t.tick.is_none());
        t.update(Some(Run), at(30), false);
        assert_eq!(t.end, Some(at(36)));
        assert!(t.update(None, at(48), false));
        assert!(t.status().is_none() && t.tick.is_none());
        assert!(!t.update(None, at(49), true));
    }
    #[test]
    fn watch_ticks_follow_visibility_and_alarm_is_independent() {
        let mut t = TimeTools::default();
        let now = Instant::now();
        t.update(Some(Page(1)), now, true);
        t.update(Some(Watch), now, true);
        assert!(t.tick.is_some());
        t.update(None, now, false);
        assert!(t.tick.is_none());
        t.update(Some(Lap), now + Duration::from_secs(76), true);
        assert_eq!(t.laps, [76]);
        t.update(Some(Page(2)), now, true);
        t.update(Some(Arm), now, true);
        assert!(t.alarm_at.is_some() && t.tick.is_some());
    }
}

#[test]
fn typed_clock_and_durations() {
    for (s, n) in [
        ("3:30am", 210),
        ("3:30 PM", 930),
        ("15:30", 930),
        ("12:00 am", 0),
        ("12:00PM", 720),
        ("23:59", 1439),
    ] {
        assert_eq!(parse_alarm(s), Some(n));
        assert_eq!(parse_alarm(&clock_time(n)), Some(n));
    }
    for s in ["13:00pm", "24:00", "0:00am", "4:60", "", ":", "2:9"] {
        assert_eq!(parse_alarm(s), None);
    }
    for (s, n) in [("30", 30), ("01:35", 95), ("1:05:02", 3902)] {
        assert_eq!(parse_duration(s), Some(n))
    }
    for s in ["1:60", "24:00:00", "2:70:00", "4294967295:00", "-1"] {
        assert_eq!(parse_duration(s), None)
    }
}
#[test]
fn time_editor_cancel_and_recovery() {
    use crate::input::Key;
    use Tool::*;
    let mut t = TimeTools::default();
    let now = Instant::now();
    let enter = |t: &mut TimeTools, s: &str| {
        t.update(Some(Edit), now, true);
        for c in s.chars() {
            t.update(Some(Type(Key::Text(c))), now, true);
        }
        t.update(Some(Type(Key::Enter)), now, true);
    };
    enter(&mut t, "00:00");
    assert!(t.invalid && t.editor.is_some());
    t.update(Some(Type(Key::Escape)), now, true);
    assert_eq!(t.duration, 300);
    enter(&mut t, "09:42");
    assert_eq!(t.duration, 582);
    t.update(Some(Page(1)), now, true);
    enter(&mut t, "01:05");
    assert_eq!(t.seconds, 65);
    t.update(Some(Page(2)), now, true);
    enter(&mut t, "3:30am");
    assert_eq!(t.alarm, 210);
    t.update(Some(Arm), now, true);
    let at = t.alarm_at.unwrap();
    assert!(!t.take_alarm(at - 1));
    assert!(t.take_alarm(at));
    assert!(!t.take_alarm(at));
}

#[test]
fn typed_period_button_and_focus_only() {
    use crate::input::Key;
    use Tool::*;
    let mut t = TimeTools::default();
    let now = Instant::now();
    for cmd in [Watch, Page(1), Edit, Type(Key::Enter), Page(2), Edit] {
        t.update(Some(cmd), now, true);
    }
    assert!(t.watch.is_some());
    for c in "3:30".chars() {
        t.update(Some(Type(Key::Text(c))), now, true);
    }
    t.update(Some(Period), now, true);
    assert_eq!(clock_time(t.alarm), "3:30 PM");
}
