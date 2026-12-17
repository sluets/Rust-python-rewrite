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
        let title = if title.chars().count() > 23 {
            format!("{}…", title.chars().take(22).collect::<String>())
        } else {
            title.to_owned()
        };
        self.label(
            self.rect(d + 8., 0., w - d - 8., d * 0.56),
            &title,
            1.08,
            t.foreground,
        );
        self.label(
            self.rect(d + 8., d * 0.50, w - d - 8., d * 0.42),
            artist,
            0.91,
            t.secondary,
        );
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
    fn tray(&mut self, m: &Snapshot) {
        let (w, h) = (self.width, self.height);
        let t = self.theme;
        if m.menu.is_some() {
            self.scene.hits.push((self.bounds, Action::Menu(None)));
        }
        let cw = w / m.tray.len().max(1) as f32;
        for (i, (_, icon)) in m.tray.iter().enumerate() {
            let x = (i as f32 + 0.5) * cw;
            let side = (h * 0.23).min(cw - 10.);
            self.button(
                self.rect(x - side / 2., 0., side, side),
                Action::Menu(if m.menu == Some(i) { None } else { Some(i) }),
                "",
                m.menu == Some(i),
            );
            self.image(
                self.rect(x - side * 0.32, side * 0.18, side * 0.64, side * 0.64),
                format!("assets/icons/{icon}.svg"),
            );
        }
        if let Some(i) = m.menu {
            let menu_w = 158.;
            let x = crate::layout::popup_left((i as f32 + 0.5) * cw, menu_w, w);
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
            self.label(
                self.rect(side + 20., y + ch * 0.08, w - side - 28., ch * 0.46),
                heading,
                1.,
                t.foreground,
            );
            self.label(
                self.rect(side + 20., y + ch * 0.49, w - side - 28., ch * 0.38),
                detail,
                0.8,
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
            6 => p.tray(self.model),
            7 => p.burst(self.model, l.gap as f32),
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
                .any(|p| matches!(p,Paint::Label(_,s,_,_) if s==expected))
        );
    }
}
