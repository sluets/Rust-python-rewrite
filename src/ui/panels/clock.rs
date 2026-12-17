use super::*;

impl Panel<'_> {
    pub(super) fn calendar(&mut self, m: &Snapshot) {
        let (w, h) = (self.width, self.height);
        let t = self.theme;
        self.label(
            self.rect(0., 0., w, h * 0.16),
            &m.clock[1],
            2.25,
            t.foreground,
        );
        self.label(
            self.rect(0., h * 0.16, w, h * 0.08),
            &m.full_date,
            0.94,
            t.secondary,
        );
        let months = [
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
        self.label(
            self.rect(48., h * 0.27, w - 96., h * 0.10),
            &format!("{}  {}", months[(m.month % 12) as usize], m.month / 12),
            1.05,
            t.accent,
        );
        for (x, step, text) in [(0., -1, "‹"), (w - 44., 1, "›")] {
            self.button(
                self.rect(x, h * 0.27, 44., h * 0.1),
                Action::Month(step),
                text,
                false,
            );
        }
        let cw = w / 7.;
        let ch = h * 0.60 / 7.;
        for (i, d) in ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"]
            .iter()
            .enumerate()
        {
            self.label(
                self.rect(i as f32 * cw, h * 0.40, cw, ch),
                d,
                0.8,
                t.secondary,
            );
        }
        let (start, count) = crate::mock::calendar(m.month);
        for day in 1..=count {
            let j = day - 1 + start;
            let r = self.rect(
                (j % 7) as f32 * cw + 3.,
                h * 0.40 + (1 + j / 7) as f32 * ch,
                cw - 6.,
                ch,
            );
            let today = m.month == 2026 * 12 + 11 && day == 16;
            if today {
                self.scene.shape(r, t.accent, t.accent, r.3 * 0.4);
            }
            self.label(
                r,
                &day.to_string(),
                0.92,
                if today {
                    t.background
                } else if j % 7 >= 5 {
                    t.secondary
                } else {
                    t.foreground
                },
            );
        }
    }
}
