//! Local clock labels and a fixed reading for the demo.
#![forbid(unsafe_code)]

use std::io;

pub const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const WEEKDAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

#[derive(Debug, PartialEq, Eq)]
pub struct Reading {
    pub time: String,
    pub full_date: String,
    pub month: i32,
    pub day: usize,
    date_and_time: String,
}

impl Reading {
    pub fn demo() -> Self {
        Self::from_local(2026, 11, 16, 3, 16 * 60 + 20).expect("valid demo date")
    }

    pub fn local_at(seconds: i64) -> io::Result<Self> {
        let local = crate::events::local_time(seconds)?;
        Self::from_local(
            local.tm_year + 1900,
            local.tm_mon as usize,
            local.tm_mday as usize,
            local.tm_wday as usize,
            local.tm_hour * 60 + local.tm_min,
        )
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Invalid local calendar date"))
    }

    fn from_local(
        year: i32,
        month: usize,
        day: usize,
        weekday: usize,
        minute_of_day: i32,
    ) -> Option<Self> {
        let month_name = MONTHS.get(month)?;
        let weekday = WEEKDAYS.get(weekday)?;
        let time = crate::tools::clock_time(minute_of_day);
        Some(Self {
            date_and_time: format!("{}/{day}/{year}  {time}", month + 1),
            full_date: format!("{weekday}   ·   {month_name} {day}"),
            time,
            month: year * 12 + month as i32,
            day,
        })
    }

    pub fn bar_label(&self, show_date: bool) -> &str {
        if show_date {
            &self.date_and_time
        } else {
            &self.time
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_labels_match_the_gui_baseline() {
        let reading = Reading::demo();
        assert_eq!(reading.bar_label(false), "4:20 PM");
        assert_eq!(reading.bar_label(true), "12/16/2026  4:20 PM");
        assert_eq!(reading.full_date, "Wednesday   ·   December 16");
    }

    #[test]
    fn local_clock_labels_handle_midnight_noon_and_year_rollover() {
        let before = Reading::from_local(2026, 11, 31, 4, 1439).unwrap();
        let midnight = Reading::from_local(2027, 0, 1, 5, 0).unwrap();
        let noon = Reading::from_local(2027, 0, 1, 5, 720).unwrap();
        assert_eq!(before.time, "11:59 PM");
        assert_eq!(midnight.bar_label(true), "1/1/2027  12:00 AM");
        assert_eq!(midnight.full_date, "Friday   ·   January 1");
        assert_eq!(midnight.month, before.month + 1);
        assert_eq!(noon.time, "12:00 PM");
    }

    #[test]
    fn live_calendar_updates_today_and_preserves_a_browsed_month() {
        let mut model = crate::mock::MockProvider::default();
        let march = || Reading::from_local(2027, 2, 9, 2, 600).unwrap();
        assert!(model.update_clock(march()));
        assert!(!model.update_clock(march()));
        let config = crate::config::Config::fixture();
        let view = crate::ui::View {
            config: &config,
            model: model.snapshot(),
            hover: None,
            pressed: None,
        };
        let scene = view.preview(4, 392., 440.);
        let theme = &config.views[4].1;
        assert!(scene.paint.iter().any(|item| matches!(
            item,
            crate::widgets::Paint::Label(_, text, _, color)
                if text == "9" && *color == theme.background
        )));
        model.activate(crate::state::Action::Month(-1), 0);
        let browsed = model.snapshot().month;
        let april = Reading::from_local(2027, 3, 1, 4, 0).unwrap();
        assert!(model.update_clock(april));
        assert_eq!(model.snapshot().month, browsed);
        assert_eq!(model.snapshot().clock.day, 1);
    }
}
