use super::*;
impl View<'_> {
    pub fn lab(&self, w: f32, h: f32) -> Scene {
        let (l, t) = &self.config.views[10];
        let mut s = Scene::frame(w, h, t);
        let (cw, ch, gap, sh) = (
            l.item_width as f32,
            l.item_height as f32,
            l.gap as f32,
            l.switch_height.unwrap() as f32,
        );
        let width = cw * 3. + gap * 2.;
        let head = if l.title { 80. + gap } else { 42. + gap };
        let canvas = Canvas::new(l, w, h, width, head + ch + 4. * (gap + sh));
        let unit = canvas.scale;
        let r = |x, y, a, b| canvas.rect(x, y, a, b);
        let size = t.size as f32 * unit;
        let radius = t.radius as f32 * unit;
        if l.title {
            s.label(
                r(0., 0., width, 30.),
                "S H E L L    /    0.1-dev16b",
                size * 0.85,
                t.accent,
            );
        }
        let tab = (width - 2. * gap) / 3.;
        for (i, text) in ["Playground", "Samples", "Motion"].iter().enumerate() {
            let bounds = r(i as f32 * (tab + gap), head - gap - 42., tab, 42.);
            let button = s.button(
                bounds,
                Action::LabPage(i),
                self.pointer(),
                self.model.page == i,
            );
            button.panel(&mut s, t, [t.panel; 2], radius, 1.5 * unit);
            s.label(bounds, text, size, button.tint(t, t.foreground));
        }
        if self.model.page != 0 {
            // Fixed sample coordinates scale to the available body, independently of the tab bar.
            let body = ch + 4. * (gap + sh);
            let scale = (width / 716.).min(body / 548.);
            let block = |x: f32, y: f32, w: f32, h: f32| {
                r(
                    (width - 716. * scale) * 0.5 + x * scale,
                    head + (body - 548. * scale) * 0.5 + y * scale,
                    w * scale,
                    h * scale,
                )
            };
            let px = unit * scale;
            if self.model.page == 1 {
                let card = block(0., 0., 716., 168.);
                s.shape(card, t.panel, t.panel, 12. * px);
                for (row, points) in [14., 20., 28.].into_iter().enumerate() {
                    let y = 8. + row as f32 * 50.;
                    s.label(
                        block(0., y, 92., 50.),
                        &format!("{points} px"),
                        14. * px,
                        t.secondary,
                    );
                    for (i, word) in ["Regular  Ag  012", "Bold  Ag  012"].iter().enumerate() {
                        s.paint.push(Paint::StyledLabel(
                            block(92. + i as f32 * 310., y, 310., 50.),
                            (*word).into(),
                            points * px,
                            t.foreground,
                            t.font.clone(),
                            i == 1,
                        ));
                    }
                }
                s.label(
                    block(0., 172., 716., 48.),
                    "Åß   λ   日本語   →   🎧   🌙   🚀",
                    20. * px,
                    t.foreground,
                );
                for (i, text) in ["Hover or press", "Selected", "Disabled"]
                    .iter()
                    .enumerate()
                {
                    let bounds = block(i as f32 * 244., 224., 228., 54.);
                    if i == 2 {
                        let muted = s
                            .control(
                                bounds,
                                Action::SampleChoice(i),
                                self.pointer(),
                                false,
                                false,
                            )
                            .tint(t, t.foreground);
                        s.shape(bounds, t.panel, t.panel, 10. * px);
                        s.label(bounds, text, 17. * px, muted);
                    } else {
                        let on = if i == 1 {
                            self.model.sample_on
                        } else {
                            !self.model.sample_on
                        };
                        let button = s.button(bounds, Action::SampleChoice(i), self.pointer(), on);
                        let fill = if button.pressed { t.secondary } else { t.panel };
                        button.panel(&mut s, t, [fill; 2], 10. * px, 2. * px);
                        s.label(
                            bounds,
                            if on { "Selected" } else { "Hover or press" },
                            17. * px,
                            button.tint(t, t.foreground),
                        );
                    }
                }
                let first = self.model.scroll;
                let count = self.model.wallpapers.len();
                s.label(
                    block(0., 288., 716., 42.),
                    &format!(
                        "Scroll the wheel    /    {}–{} of {}",
                        first + 1,
                        (first + 3).min(count),
                        count
                    ),
                    16. * px,
                    t.secondary,
                );
                s.begin_clip(block(0., 340., 716., 204.));
                for (i, path) in self.model.wallpapers.iter().skip(first).take(3).enumerate() {
                    let x = i as f32 * 244.;
                    s.paint.push(Paint::Image(
                        block(x, 340., 228., 152.),
                        path.clone(),
                        10. * px,
                        None,
                    ));
                    s.paint.push(Paint::Image(
                        block(x + 34., 506., 32., 32.),
                        format!("assets/icons/{}.svg", ["Photos", "Music", "Files"][i]),
                        6. * px,
                        None,
                    ));
                    s.label(
                        block(x + 74., 500., 126., 44.),
                        &format!("Image {:02}", first + i + 1),
                        16. * px,
                        t.foreground,
                    );
                }
                s.end_clip();
                let thumb = 716. * 3. / count.max(3) as f32;
                s.shape(
                    block(first as f32 * thumb / 3., 544., thumb, 4.),
                    t.accent,
                    t.accent,
                    2. * px,
                );
            } else {
                let duration = t.animation_ms as f32 * 12.;
                let elapsed = self
                    .model
                    .motion_start
                    .map(|v| v.elapsed().as_secs_f32() * 1000.);
                let phase = elapsed
                    .filter(|_| duration > 0.)
                    .map_or(0., |v| (v / duration).min(1.));
                s.animating = duration > 0. && elapsed.is_some() && phase < 1.;
                s.label(
                    block(0., 0., 716., 48.),
                    "96 shapes    /    frame callback test",
                    20. * px,
                    t.foreground,
                );
                s.shape(block(0., 60., 716., 358.), t.panel, t.panel, 12. * px);
                for j in 0..96 {
                    let col = (j % 12) as f32;
                    let row = (j / 12) as f32;
                    let wave = (std::f32::consts::TAU * (phase * 4. - col / 12. - row / 8.)).sin()
                        * 0.5
                        + 0.5;
                    let d = 12. + wave * 24.;
                    let mut color = [t.accent, t.secondary, t.foreground][(j / 12) % 3];
                    color[3] *= 0.4 + 0.6 * wave;
                    s.shape(
                        block(50. + 56. * col - d / 2., 92. + 42. * row - d / 2., d, d),
                        color,
                        color,
                        d * wave * px * 0.5,
                    );
                }
                if phase > 0. {
                    s.shape(
                        block(0., 432., 716. * phase, 5.),
                        t.accent,
                        t.accent,
                        2. * px,
                    );
                }
                let run = block(0., 460., 340., 64.);
                s.button(run, Action::RunMotion, self.pointer(), s.animating)
                    .panel(&mut s, t, [t.panel; 2], 10. * px, 2. * px);
                s.label(
                    run,
                    if s.animating { "Restart" } else { "Run motion" },
                    18. * px,
                    t.foreground,
                );
                s.label(
                    block(360., 460., 356., 64.),
                    &format!(
                        "{}   /   {:.2} s",
                        if s.animating { "Running" } else { "Idle" },
                        duration / 1000.
                    ),
                    17. * px,
                    t.secondary,
                );
            }
            return s;
        }
        let (progress, rounding) = self.model.rounding.sample(t.animation_ms);
        let (alpha, fading) = self.model.alpha.sample(t.animation_ms);
        s.animating = rounding || fading;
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
                        c[3] = 0.9 - 0.75 * alpha;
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
        for (i, name) in NAMES.iter().take(8).enumerate() {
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
            let (offset, moving) = self.model.switches[i].sample(t.animation_ms);
            s.animating |= moving;
            let knob = if on { t.background } else { t.secondary };
            s.shape(
                r(x + sw - 71. + 28. * offset, y + sh / 2. - 11., 22., 22.),
                knob,
                knob,
                11. * unit,
            );
        }
        s
    }
}
