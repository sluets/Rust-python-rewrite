use super::*;
impl View<'_> {
    pub fn lab(&self, w: f32, h: f32) -> Scene {
        let (l, t) = &self.config.views[8];
        let mut s = Scene::frame(w, h, t);
        let (cw, ch, gap, sh) = (
            l.item_width as f32,
            l.item_height as f32,
            l.gap as f32,
            l.switch_height.unwrap() as f32,
        );
        let width = cw * 3. + gap * 2.;
        let head = if l.title { 80. + gap } else { 0. };
        let canvas = Canvas::new(l, w, h, width, head + ch + 4. * (gap + sh));
        let unit = canvas.scale;
        let r = |x, y, a, b| canvas.rect(x, y, a, b);
        let size = t.size as f32 * unit;
        let radius = t.radius as f32 * unit;
        if l.title {
            s.label(
                r(0., 0., width, 28.),
                "S H E L L   /   0.1-dev8a",
                size * 0.88,
                t.accent,
            );
            s.label(
                r(0., 28., width, 52.),
                "Rendering playground",
                size * 1.65,
                t.foreground,
            );
        }
        let progress = self.model.progress(t.animation_ms);
        s.animating = (progress - self.model.round as u8 as f32).abs() > 0.0001;
        for (i, action) in [Action::Round, Action::Fade, Action::Reset]
            .into_iter()
            .enumerate()
        {
            let x = (cw + gap) * i as f32;
            let card = r(x, head, cw, ch);
            let on = match i {
                0 => self.model.round,
                1 => self.model.fade,
                _ => false,
            };
            s.button(card, action, self.pointer(), on).panel(
                &mut s,
                t,
                [t.panel, t.panel],
                radius,
                2. * unit,
            );
            let cx = x + cw / 2.;
            let cy = head + (ch - 45.) / 2.;
            let d = (cw * 0.55).min((ch - 45.) * 0.7);
            let label = match i {
                0 => {
                    let tint = if on { t.active() } else { t.secondary };
                    s.paint.push(Paint::Box(
                        r(cx - d / 2., cy - d / 2., d, d),
                        tint,
                        if on { t.secondary } else { t.accent },
                        d * unit * (0.04 + 0.46 * progress),
                        3. * unit,
                        t.foreground,
                    ));
                    if on { "Circle" } else { "Square" }
                }
                1 => {
                    for j in 0..3 {
                        let mut c = [t.accent, t.foreground, t.secondary][j];
                        c[3] = if on { 0.15 } else { 0.9 };
                        s.shape(
                            r(
                                cx + (j as f32 - 1.) * d * 0.31 - d * 0.4,
                                cy - d * 0.4,
                                d * 0.8,
                                d * 0.8,
                            ),
                            c,
                            c,
                            d * unit * 0.4,
                        );
                    }
                    if on { "Alpha 15%" } else { "Alpha 90%" }
                }
                _ => {
                    s.label(
                        r(x, cy - d * 0.54, cw, d * 0.78),
                        "Ag",
                        size.min(d * unit / 6.) * 3.4,
                        t.foreground,
                    );
                    s.label(
                        r(x, cy + d * 0.26, cw, d * 0.3),
                        "Åß  λ  →  0123",
                        size * 0.92,
                        t.secondary,
                    );
                    "Reset"
                }
            };
            s.label(
                r(x, head + ch - 49., cw, 40.),
                label,
                size,
                if on { t.active() } else { t.foreground },
            );
        }
        let sw = (width - gap) / 2.;
        let switches = Grid::new(Rect(0., head + ch + gap, sw, sh), gap, 2);
        for (i, name) in NAMES.iter().enumerate() {
            let Rect(x, y, _, _) = switches.cell(i);
            let row = r(x, y, sw, sh);
            let on = self.model.open[i];
            let action = Action::Toggle(i);
            s.button(row, action, self.pointer(), false).panel(
                &mut s,
                t,
                [t.panel, t.panel],
                radius,
                2. * unit,
            );
            s.label(r(x, y, sw - 82., sh), name, size, t.foreground);
            let track = if on { t.active() } else { t.background };
            s.shape(
                r(x + sw - 74., y + sh / 2. - 14., 56., 28.),
                track,
                track,
                14. * unit,
            );
            let knob = if on { t.background } else { t.secondary };
            s.shape(
                r(
                    x + sw - if on { 43. } else { 71. },
                    y + sh / 2. - 11.,
                    22.,
                    22.,
                ),
                knob,
                knob,
                11. * unit,
            );
        }
        s
    }
}
