use super::*;

impl Panel<'_> {
    pub(super) fn time_tools(&mut self, m: &Snapshot, gap: f32) {
        use crate::tools::{Tool::*, time};
        let clock = &m.timer;
        let (w, h) = (self.width, self.height);
        let g = gap.min(w / 18.).min(h / 18.);
        let t = self.theme;
        let cell = |i: usize, n: usize, y: f32, height: f32| {
            let cw = (w + g) / n as f32;
            (i as f32 * cw, y * h, cw - g, height * h)
        };
        let row =
            |p: &mut Self, items: &[(crate::tools::Tool, &str, bool)], y: f32, height: f32| {
                for (i, (cmd, label, selected)) in items.iter().enumerate() {
                    let (x, y, w, h) = cell(i, items.len(), y, height);
                    p.button(p.rect(x, y, w, h), Action::Time(*cmd), label, *selected);
                }
            };
        row(
            self,
            &[
                (Page(0), "Timer", clock.page == 0),
                (Page(1), "Stopwatch", clock.page == 1),
                (Page(2), "Alarm", clock.page == 2),
            ],
            0.,
            0.15,
        );
        let (digits, caption) = match clock.page {
            0 => (
                time(clock.left.into()),
                if clock.finished {
                    "Finished"
                } else if clock.paused {
                    "Paused"
                } else if clock.end.is_some() {
                    "Counting down"
                } else {
                    "Ready"
                },
            ),
            1 => (
                time(clock.seconds),
                if clock.watch.is_some() {
                    "Running"
                } else {
                    "Stopped"
                },
            ),
            _ => (
                crate::tools::clock_time(clock.alarm),
                if clock.alarm_at.is_some() {
                    "Armed · local time"
                } else {
                    "Local time · click to edit"
                },
            ),
        };
        let field = self.rect(w * 0.08, h * 0.18, w * 0.84, h * 0.225);
        let button = self.scene.button(
            field,
            Action::Time(Edit),
            self.pointer,
            clock.editor.is_some(),
        );
        let u = self.canvas.scale;
        button.panel(
            &mut self.scene,
            t,
            [t.panel; 2],
            t.radius as f32 * u,
            1.5 * u,
        );
        let hint = if let Some(e) = &clock.editor {
            let inner = self.rect(w * 0.115, h * 0.18, w * 0.77, h * 0.225);
            let size = (t.size as f32 * 1.72).min(w * 0.085) * u;
            self.scene.paint.push(Paint::Input(
                inner,
                e.text.clone(),
                e.caret,
                size,
                t.foreground,
                t.accent,
                e.all,
            ));
            match (clock.invalid, clock.page) {
                (true, 2) => "Use 3:30am or 15:30",
                (true, _) => "Use 05:00 or 1:05:00",
                (_, 2) => "3:30am or 15:30  ·  Enter to save",
                _ => "mm:ss or h:mm:ss  ·  Enter to save",
            }
        } else {
            self.label(
                field,
                &digits,
                2.58_f32.min(w * 0.77 / (digits.len() as f32 * 0.68 * t.size as f32)),
                t.foreground,
            );
            caption
        };
        self.label(
            self.rect(0., h * 0.415, w, h * 0.1),
            hint,
            0.88,
            if clock.invalid && clock.editor.is_some() {
                t.accent
            } else {
                t.secondary
            },
        );
        match clock.page {
            0 => {
                let progress = clock.left as f32 / clock.duration as f32;
                self.scene
                    .shape(self.rect(0., h * 0.545, w, 4.), t.panel, t.panel, 2.);
                self.scene.shape(
                    self.rect(0., h * 0.545, w * progress, 4.),
                    t.accent,
                    t.accent,
                    2.,
                );
                row(
                    self,
                    &[
                        (Adjust(-60), "−1m", false),
                        (Set(10), "10s", false),
                        (Set(300), "5m", false),
                        (Set(1500), "25m", false),
                        (Adjust(60), "+1m", false),
                    ],
                    0.61,
                    0.15,
                );
                let text = if clock.editor.as_ref().is_some_and(|e| !e.all) {
                    "Start"
                } else if clock.end.is_some() {
                    "Pause"
                } else if clock.paused {
                    "Resume"
                } else {
                    "Start"
                };
                row(
                    self,
                    &[(Run, text, true), (Reset, "Reset", false)],
                    0.8,
                    0.2,
                );
            }
            1 => {
                for (i, n) in clock.laps.iter().enumerate() {
                    let (x, y, w, h) = cell(i, 3, 0.57, 0.16);
                    self.label(
                        self.rect(x, y, w, h),
                        &format!("Lap  {} ", time(*n)),
                        0.84,
                        t.secondary,
                    );
                }
                row(
                    self,
                    &[
                        (
                            Watch,
                            if clock.watch.is_some() && clock.editor.as_ref().is_none_or(|e| e.all)
                            {
                                "Stop"
                            } else {
                                "Start"
                            },
                            true,
                        ),
                        (Lap, "Lap", false),
                        (Clear, "Reset", false),
                    ],
                    0.8,
                    0.2,
                );
            }
            _ => {
                row(
                    self,
                    &[
                        (Hour(-1), "−1 h", false),
                        (Hour(1), "+1 h", false),
                        (Period, "AM/PM", false),
                        (Minute(-5), "−5m", false),
                        (Minute(5), "+5m", false),
                    ],
                    0.61,
                    0.15,
                );
                row(
                    self,
                    &[(
                        Arm,
                        if clock.alarm_at.is_some() {
                            "Disable alarm"
                        } else {
                            "Enable alarm"
                        },
                        clock.alarm_at.is_some(),
                    )],
                    0.8,
                    0.2,
                );
            }
        }
    }
}
