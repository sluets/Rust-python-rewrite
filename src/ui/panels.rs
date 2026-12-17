//! Additional mock views use the same input targets and GPU commands as the bar.
use super::*;

struct Panel<'a> {
    scene: Scene,
    bounds: Rect,
    canvas: Canvas,
    theme: &'a Theme,
    pointer: Pointer,
    width: f32,
    height: f32,
}
impl Panel<'_> {
    fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        self.canvas.rect(x, y, w, h)
    }
    fn label(&mut self, r: Rect, text: &str, factor: f32, c: Color) {
        self.scene.label(
            r,
            text,
            self.theme.size as f32 * self.canvas.scale * factor,
            c,
        )
    }
    fn button(&mut self, r: Rect, a: Action, text: &str, selected: bool) {
        let t = self.theme;
        let b = self.scene.button(r, a, self.pointer, selected);
        let fill = if b.pressed { t.background } else { t.panel };
        b.panel(
            &mut self.scene,
            t,
            [fill; 2],
            t.radius as f32 * self.canvas.scale,
            1.5 * self.canvas.scale,
        );
        self.label(r, text, 0.94, b.tint(t, t.foreground));
    }
    fn image(&mut self, r: Rect, path: String) {
        self.scene
            .paint
            .push(Paint::Image(r, path, 8. * self.canvas.scale, None));
    }
    fn slider(&mut self, r: Rect, value: u8, max: u8, action: fn(u8) -> Action) {
        let Rect(x, y, w, h) = r;
        let u = self.canvas.scale;
        let pos = (w - 14. * u) * value as f32 / max as f32;
        let cy = y + h / 2.;
        let t = self.theme;
        self.scene
            .shape(Rect(x, cy - 3. * u, w, 6. * u), t.panel, t.panel, 3. * u);
        self.scene.shape(
            Rect(x, cy - 3. * u, pos + 7. * u, 6. * u),
            t.accent,
            t.accent,
            3. * u,
        );
        self.scene.shape(
            Rect(x + pos, cy - 7. * u, 14. * u, 14. * u),
            t.foreground,
            t.foreground,
            7. * u,
        );
        // Use a continuous hit region, even when the visual track is very thin.
        self.scene.sliders.push((r, r, max, action));
    }
    fn calendar(&mut self, m: &Snapshot) {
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
    fn media(&mut self, m: &Snapshot) {
        let (w, h) = (self.width, self.height);
        let t = self.theme;
        if m.empty {
            self.label(self.rect(0., 0., w, h), "No media playing", 1., t.secondary);
            return;
        }
        let d = h.min(w * 0.42) * 0.50;
        let (title, artist, path) = m.tracks[m.track];
        let title = if title.is_empty() {
            "Unknown track"
        } else {
            title
        };
        let artist = if artist.is_empty() {
            "Unknown artist"
        } else {
            artist
        };
        self.image(self.rect(0., 0., d, d), path.into());
        let size = t.size as f32 * self.canvas.scale;
        self.scene.paint.push(Paint::Flow(
            self.rect(d + 8., 0., w - d - 8., d * 0.56),
            title.into(),
            size * 1.08,
            t.foreground,
            true,
        ));
        self.scene.paint.push(Paint::Flow(
            self.rect(d + 8., d * 0.56, w - d - 8., d * 0.38),
            artist.into(),
            size * 0.91,
            t.secondary,
            false,
        ));

        let y = h * 0.51;
        self.label(
            self.rect(0., y, 48., h * 0.2),
            &format!("{}:{:02}", m.seconds / 60, m.seconds % 60),
            0.82,
            t.secondary,
        );
        self.slider(
            self.rect(54., y, w - 108., h * 0.20),
            m.seconds,
            180,
            Action::Seek,
        );
        self.label(
            self.rect(w - 48., y, 48., h * 0.2),
            "3:00",
            0.82,
            t.secondary,
        );
        for (j, (text, a)) in [
            ("Previous", Action::Track(-1)),
            (if m.playing { "Pause" } else { "Play" }, Action::Media),
            ("Next", Action::Track(1)),
        ]
        .into_iter()
        .enumerate()
        {
            let cw = (w + 8.) / 3.;
            self.button(
                self.rect(j as f32 * cw, h * 0.75, cw - 8., h * 0.25),
                a,
                text,
                j == 1 && m.playing,
            );
        }
    }
    fn tray(&mut self, m: &Snapshot, style: Option<&TrayStyle>) {
        let (w, h) = (self.width, self.height);
        let t = self.theme;
        if m.menu.is_some() {
            self.scene.hits.push((self.bounds, Action::Menu(None)));
        }
        let cw = w / m.tray.len().max(1) as f32;
        let auto = (h * 0.23).min((cw - 10.).max(0.));
        let (side, step, size) = style.map_or((auto, cw, auto * 0.64), |v| {
            v.metrics(m.tray.len(), w, h * 0.23)
        });
        let center = |i: usize| w / 2. + (i as f32 + 0.5 - m.tray.len() as f32 / 2.) * step;
        for (i, (_, icon)) in m.tray.iter().enumerate() {
            let x = center(i);
            self.button(
                self.rect(x - side / 2., 0., side, side),
                Action::Menu(if m.menu == Some(i) { None } else { Some(i) }),
                "",
                m.menu == Some(i),
            );
            self.image(
                self.rect(x - size / 2., (side - size) / 2., size, size),
                format!("assets/icons/{icon}.svg"),
            );
        }
        if let Some(i) = m.menu {
            let menu_w = 158.;
            let x = crate::layout::popup_left(center(i), menu_w, w);
            if m.highlighted.is_some() && matches!(self.pointer.hover, Some(Action::Command(_))) {
                self.pointer.hover = None;
            }
            let y = h * 0.26;
            let frame = self.rect(x, y, menu_w, h * 0.72);
            self.scene
                .shape(frame, t.background, t.background, 8. * self.canvas.scale);
            self.label(
                self.rect(x, y, menu_w, h * 0.15),
                m.tray[i].0,
                0.88,
                t.accent,
            );
            for (j, text) in ["Open", "Mute", "Quit"].iter().enumerate() {
                self.button(
                    self.rect(
                        x + 5.,
                        y + h * (0.15 + 0.18 * j as f32),
                        menu_w - 10.,
                        h * 0.16,
                    ),
                    Action::Command(j),
                    text,
                    m.highlighted == Some(j),
                );
            }
        } else {
            self.label(
                self.rect(0., h * 0.34, w, h * 0.16),
                &m.status,
                1.,
                t.foreground,
            );
            self.label(
                self.rect(0., h * 0.67, w, h * 0.13),
                &format!("Volume    {}%", m.level),
                0.94,
                t.secondary,
            );
            self.slider(
                self.rect(0., h * 0.8, w, h * 0.2),
                m.level,
                100,
                Action::Level,
            );
        }
    }
    fn burst(&mut self, m: &Snapshot, gap: f32) {
        let (w, h) = (self.width, self.height);
        let t = self.theme;
        let gap = gap.min(h / 14.);
        let ch = (h * 0.84 - 3. * gap) / 3.;
        let mut y = 0.;
        for (i, (heading, detail, icon)) in m.notifications.iter().enumerate() {
            let (portion, active) = m.card_motion[i].sample(t.animation_ms);
            self.scene.animating |= active;
            if portion <= 0.001 {
                continue;
            }
            let dy = (ch + gap) * portion;
            if portion < 0.65 {
                let mut tint = t.panel;
                tint[3] *= portion;
                self.scene.shape(
                    self.rect(0., y, w, ch * portion),
                    tint,
                    tint,
                    6. * self.canvas.scale,
                );
                y += dy;
                continue;
            }
            let ch = ch * portion;
            let bounds = self.rect(0., y, w, ch);
            if m.cards[i] {
                self.button(bounds, Action::Dismiss(i), "", false);
            } else {
                self.scene
                    .shape(bounds, t.panel, t.panel, 8. * self.canvas.scale);
            }
            let side = ch.min(84.) * 0.56;
            self.image(
                self.rect(12., y + (ch - side) / 2., side, side),
                format!("assets/icons/{icon}.svg"),
            );
            self.scene.paragraph(
                self.rect(side + 20., y + ch * 0.08, w - side - 28., ch * 0.41),
                heading,
                t.size as f32 * self.canvas.scale,
                t.foreground,
            );
            self.scene.paragraph(
                self.rect(side + 20., y + ch * 0.49, w - side - 28., ch * 0.38),
                detail,
                t.size as f32 * self.canvas.scale * 0.8,
                t.secondary,
            );
            y += dy;
        }
        if y == 0. {
            self.label(
                self.rect(0., 0., w, h * 0.84),
                "No notifications",
                1.,
                t.secondary,
            );
        }
        self.button(
            self.rect(0., h * 0.84, w, h * 0.16),
            Action::Replay,
            "Replay burst",
            false,
        );
    }
}
impl View<'_> {
    pub fn panel_view(&self, i: usize, w: f32, h: f32) -> Scene {
        let (l, t) = &self.config.views[i];
        let (width, height) = (l.item_width as f32, l.item_height as f32);
        let head = if l.title || l.show_close { 46. } else { 0. };
        let mut canvas = Canvas::new(l, w, h, width, height + head);
        let mut scene = Scene::frame(w, h, t);
        if l.title {
            scene.label(
                canvas.rect(0., 0., width, 40.),
                NAMES[i],
                t.size as f32 * canvas.scale,
                t.foreground,
            );
        }
        canvas.offset_y(head);
        let mut p = Panel {
            scene,
            bounds: Rect(0., 0., w, h),
            canvas,
            theme: t,
            pointer: self.pointer(),
            width,
            height,
        };
        match i {
            4 => p.calendar(self.model),
            5 => p.media(self.model),
            6 => p.tray(self.model, l.tray.as_ref()),
            7 => p.burst(self.model, l.gap as f32),
            8 => p.calculator(self.model, l.gap as f32),
            9 => p.time_tools(self.model, l.gap as f32),
            _ => unreachable!(),
        }
        if l.show_close {
            p.button(Rect(w - 49., 7., 40., 40.), Action::Toggle(i), "×", false);
        }
        p.scene
    }
}

#[test]
fn tray_menu_and_slider() {
    let cfg = Config::fixture();
    let mut m = MockProvider::default();
    let scene = |m: &MockProvider| {
        View {
            model: m.snapshot(),
            config: &cfg,
            hover: None,
            pressed: None,
        }
        .preview(6, 396., 296.)
    };
    m.activate(Action::Toggle(6), 0);
    let s = scene(&m);
    assert_eq!(s.hit(198., 250.), Some(Action::Level(50)));
    for i in 0..4 {
        m.activate(Action::Menu(Some(i)), 0);
        let menu = scene(&m);
        assert!(menu.sliders.is_empty());
        for (r, a) in menu
            .hits
            .iter()
            .filter(|(_, a)| matches!(a, Action::Command(_)))
        {
            assert!(r.0 >= 0. && r.0 + r.2 <= 396.);
            assert_eq!(menu.hit(r.0 + r.2 / 2., r.1 + r.3 / 2.), Some(*a));
        }
        m.activate(Action::Command(0), 0);
        assert_eq!(m.snapshot().menu, None);
    }
}

#[test]
fn absent_metadata_has_readable_fallbacks() {
    let config = Config::fixture();
    let mut provider = MockProvider::default();
    provider.activate(Action::Track(-1), 0);
    let scene = View {
        model: provider.snapshot(),
        config: &config,
        hover: None,
        pressed: None,
    }
    .preview(5, 460., 224.);
    for expected in ["Unknown track", "Unknown artist"] {
        assert!(
            scene
                .paint
                .iter()
                .any(|p| matches!(p,Paint::Label(_,s,_,_)|Paint::Flow(_,s,_,_,_) if s==expected))
        );
    }
}

impl Panel<'_> {
    fn calculator(&mut self, m: &Snapshot, gap: f32) {
        use crate::tools::symbol;
        let c = &m.calc;
        let (w, h) = (self.width, self.height);
        let g = gap.min(w / 14.).min(h / 20.);
        let screen = h * 0.23;
        let r = self.rect(0., 0., w, screen);
        let t = self.theme;
        self.scene.shape(
            r,
            t.panel,
            t.background,
            t.radius as f32 * self.canvas.scale,
        );
        self.label(
            self.rect(0., 0., w, screen * 0.36),
            &c.history,
            0.85,
            t.secondary,
        );
        let value = c.value();
        let factor = (w / (value.len().max(1) as f32 * 0.69 * t.size as f32)).min(2.2);
        self.label(
            self.rect(0., screen * 0.31, w, screen * 0.66),
            value,
            factor,
            t.foreground,
        );
        let cw = (w - 3. * g) / 4.;
        let ch = (h - screen - 5. * g) / 5.;
        for (i, key) in "C±%/789*456-123+0.←=".chars().enumerate() {
            let r = self.rect(
                (i % 4) as f32 * (cw + g),
                screen + g + (i / 4) as f32 * (ch + g),
                cw,
                ch,
            );
            let b = self.scene.button(
                r,
                Action::Calc(key),
                self.pointer,
                c.pending.is_some_and(|(_, op)| op == key),
            );
            let fill = if b.pressed {
                t.secondary
            } else if key == '=' {
                t.accent
            } else {
                t.panel
            };
            b.panel(
                &mut self.scene,
                t,
                [fill; 2],
                t.radius as f32 * self.canvas.scale,
                1.5 * self.canvas.scale,
            );
            let color = if key == '=' {
                t.background
            } else if i % 4 == 3 {
                t.accent
            } else if i < 4 {
                t.secondary
            } else {
                t.foreground
            };
            self.label(r, &symbol(key).to_string(), 1.18, color);
        }
    }
    fn time_tools(&mut self, m: &Snapshot, gap: f32) {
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
