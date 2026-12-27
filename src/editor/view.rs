use super::*;
use crate::{
    config::{Color, Theme},
    layout::Rect,
    state::Action,
    widgets::{Paint, Scene},
};

pub(super) fn normalized(c: [u8; 4]) -> Color {
    c.map(|x| x as f32 / 255.)
}
struct Canvas<'a> {
    s: Scene,
    t: &'a Theme,
    e: &'a ThemeEditor,
    scale: f32,
    left: f32,
    top: f32,
    hot: Option<Action>,
    pressed: Option<Action>,
}
impl Canvas<'_> {
    fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        let k = self.scale;
        Rect(self.left + x * k, self.top + y * k, w * k, h * k)
    }
    fn text(&mut self, r: Rect, text: &str, size: f32, color: Color) {
        self.s.begin_clip(r);
        self.s.label(r, text, size * self.scale, color);
        self.s.end_clip();
    }
    fn button(&mut self, r: Rect, id: Control, label: &str) {
        let a = Action::Theme(id);
        let t = self.t;
        let focus = self.e.field == Some(id) && !self.e.in_menu();
        let accent = self.e.field == Some(id)
            || self.hot == Some(a)
            || id == self.e.target.map_or(Swatch(self.e.selected), Role);
        let bg = if self.pressed == Some(a) {
            t.secondary
        } else {
            t.panel
        };
        self.s.paint.push(Paint::Box(
            r,
            bg,
            bg,
            6.,
            if accent { 2. } else { 0. },
            t.accent,
        ));
        self.s.hits.push((r, a));
        if focus {
            let input = &self.e.input;
            self.s.begin_clip(r);
            self.s.paint.push(Paint::Input(
                Rect(r.0 + 5., r.1, r.2 - 10., r.3),
                input.text.clone(),
                input.caret,
                15. * self.scale,
                t.foreground,
                t.accent,
                input.all,
            ));
            self.s.end_clip();
        } else {
            self.text(
                r,
                label,
                14.,
                if accent || id == Apply {
                    t.accent
                } else {
                    t.foreground
                },
            )
        }
    }
    fn chip(&mut self, r: Rect, c: Color) {
        self.s.shape(r, c, c, 4.);
    }
    fn dropdown(&mut self) {
        let e = self.e;
        let t = self.t;
        let font = e.field == Some(Font);
        let presets = e.field == Some(Presets);
        let y = if presets {
            57.
        } else if matches!(e.field, Some(BarEffect(_))) {
            243.
        } else {
            191.
        };
        let (x, width) = match e.field {
            Some(Font | Presets | BarEffect(_)) => (452., 404.),
            Some(Size) => (617., 147.),
            _ => (709., 147.),
        };
        let panel = self.rect(x, y, width, 293.);
        let mut menu_bg = t.background;
        menu_bg[3] = 1.;
        self.s
            .paint
            .push(Paint::Box(panel, menu_bg, menu_bg, 8., 1., t.secondary));
        self.s.hits.push((panel, Action::Theme(Dismiss)));
        let start = e.offset();
        let total = e.options.len();
        self.button(self.rect(x + 6., y + 6., 32., 32.), Page(-7), "<");
        self.button(self.rect(x + width - 38., y + 6., 32., 32.), Page(7), ">");
        let title = if (font || presets) && !e.input.text.is_empty() {
            format!("Find · {}", e.input.text)
        } else if presets {
            format!("Search {} presets", total)
        } else if font {
            "Type to find a font".into()
        } else {
            format!("{}/{}", e.cursor + 1, total)
        };
        self.text(
            self.rect(x + 40., y + 6., width - 80., 32.),
            &title,
            13.,
            t.secondary,
        );
        if total == 0 {
            self.text(
                self.rect(x, y + 77., width, 40.),
                "No matches",
                15.,
                t.foreground,
            );
        }
        for (index, label) in e.options.iter().enumerate().skip(start).take(menu::ROWS) {
            let r = self.rect(
                x + 6.,
                y + 44. + (index - start) as f32 * 35.,
                width - 12.,
                32.,
            );
            self.button(r, Pick(index), "");
            let active = e.cursor == index;
            let text = if e.field == Some(Opacity) {
                format!("{label}%")
            } else {
                label.clone()
            };
            if active {
                self.chip(Rect(r.0, r.1, 3. * self.scale, r.3), t.accent);
            }
            let ink = if active { t.accent } else { t.foreground };
            if font {
                // Keep the family name legible even for symbol and display fonts.
                let sample_width = 100. * self.scale;
                self.text(Rect(r.0, r.1, r.2 - sample_width, r.3), &text, 14., ink);
                let sample = Rect(r.0 + r.2 - sample_width, r.1, sample_width, r.3);
                self.s.begin_clip(sample);
                self.s.paint.push(Paint::StyledLabel(
                    sample,
                    "Aa 123".into(),
                    16. * self.scale,
                    ink,
                    label.clone(),
                    false,
                ));
                self.s.end_clip();
            } else {
                self.text(r, &text, 15., ink);
            }
        }
    }
    fn effect_color(&mut self, bounds: Rect, index: usize, label: &str) {
        let resolved = self.e.bar_color(index);
        let color = self.e.role_color(index);
        self.button(bounds, Role(index), "");
        let k = self.scale;
        self.chip(
            Rect(bounds.0 + 8. * k, bounds.1 + 9. * k, 20. * k, 20. * k),
            normalized(color),
        );
        self.text(
            Rect(
                bounds.0 + 30. * k,
                bounds.1 + k,
                bounds.2 - 32. * k,
                19. * k,
            ),
            &format!("{label} {}", encode(color)),
            13.,
            self.t.foreground,
        );
        self.text(
            Rect(
                bounds.0 + 30. * k,
                bounds.1 + 19. * k,
                bounds.2 - 32. * k,
                17. * k,
            ),
            resolved.source,
            11.,
            self.t.secondary,
        );
    }
    fn effects(&mut self) {
        for (hover, y, title, first) in [
            (false, 248., "Active workspace", 9),
            (true, 340., "Hover", 11),
        ] {
            let id = BarEffect(hover);
            self.text(self.rect(452., y, 180., 38.), title, 15., self.t.foreground);
            self.button(
                self.rect(640., y, 216., 38.),
                id,
                &format!("{} ▾", self.e.field_text(id)),
            );
            for (x, index, label) in [(452., first, "Text"), (658., first + 1, "Accent")] {
                self.effect_color(self.rect(x, y + 43., 198., 38.), index, label);
            }
        }
        if matches!(
            self.e.preview.1.effects.hover,
            crate::config::Effect::Fill
                | crate::config::Effect::Pill
                | crate::config::Effect::TextOnly
        ) {
            let note = if self.e.preview.1.effects.hover == crate::config::Effect::TextOnly {
                "Text only has no background"
            } else {
                "Accent sets the fill color"
            };
            self.text(
                self.rect(452., 426., 404., 38.),
                note,
                14.,
                self.t.secondary,
            );
        } else {
            self.effect_color(self.rect(452., 426., 270., 38.), 13, "Background");
            self.button(self.rect(730., 426., 126., 38.), NoHoverFill, "No fill");
        }
        self.button(
            self.rect(452., 488., 198., 38.),
            ClearEffects,
            "Use bar defaults",
        );
        self.button(self.rect(658., 488., 198., 38.), Palette, "Edit palette");
        self.text(
            self.rect(452., 531., 404., 29.),
            "Hover takes priority over the active workspace",
            13.,
            self.t.secondary,
        );
    }

    fn preview(&mut self, measure: impl FnMut(&str, f32, &str, bool) -> f32) {
        let (theme, bar) = &self.e.preview;
        let bounds = self.rect(452., 99., 404., 111.);
        let frame = Scene::frame_at(bounds, theme, self.scale);
        self.s.paint.extend(frame.paint);
        self.s
            .paint
            .extend(crate::ui::bar_preview(bounds, self.scale, theme, bar, measure).paint);
        for (i, caption) in ["Normal", "Hovered", "Selected", "Pressed"]
            .iter()
            .enumerate()
        {
            self.text(
                self.rect(452. + 101. * i as f32, 183., 101., 23.),
                caption,
                13.,
                theme.foreground,
            );
        }
    }
}
impl ThemeEditor {
    pub fn scene(
        &self,
        (w, h): (f32, f32),
        hot: Option<Action>,
        pressed: Option<Action>,
        t: &Theme,
        measure: impl FnMut(&str, f32, &str, bool) -> f32,
    ) -> Scene {
        let scale = (w / 880.).min(h / 668.).min(1.4);
        let mut c = Canvas {
            s: Scene::frame(w, h, t),
            t,
            e: self,
            scale,
            left: (w - 880. * scale) / 2.,
            top: (h - 668. * scale) / 2.,
            hot,
            pressed,
        };
        c.text(
            c.rect(20., 15., 190., 38.),
            "Theme editor",
            21.,
            t.foreground,
        );
        c.text(
            c.rect(202., 15., 225., 38.),
            &format!("Current · {}", self.active),
            14.,
            t.secondary,
        );
        c.button(c.rect(432., 15., 36., 38.), Browse(-1), "<");
        c.button(
            c.rect(474., 15., 266., 38.),
            Presets,
            &format!("{} ▾", self.name),
        );
        c.button(c.rect(746., 15., 36., 38.), Browse(1), ">");
        c.text(
            c.rect(786., 15., 78., 38.),
            &format!("{} files", self.names.len()),
            13.,
            t.secondary,
        );
        let line = c.rect(24., 64., 832., 1.);
        c.chip(line, t.panel);
        for (x, y, title) in [(24., 68., "PALETTE"), (452., 68., "SHELL PREVIEW")] {
            c.text(c.rect(x, y, 404., 27.), title, 13., t.secondary);
        }
        c.preview(measure);
        c.text(
            c.rect(452., 217., 228., 27.),
            if self.bar_panel {
                "BAR EFFECTS"
            } else {
                "COLOR ASSIGNMENTS"
            },
            13.,
            t.secondary,
        );
        c.button(
            c.rect(684., 216., 172., 28.),
            BarPanel,
            if self.bar_panel {
                "Theme colors"
            } else {
                "Bar effects"
            },
        );
        let page = self.selected / 12 * 12;
        for (i, k) in self.keys.iter().enumerate().skip(page).take(12) {
            let x = 24. + (i % 2) as f32 * 206.;
            let y = 99. + ((i - page) / 2) as f32 * 45.;
            let r = c.rect(x, y, 198., 39.);
            c.button(r, Swatch(i), "");
            c.chip(c.rect(x + 7., y + 6., 27., 27.), normalized(self.color(k)));
            c.text(c.rect(x + 38., y, 66., 39.), k, 13., t.foreground);
            c.text(
                c.rect(x + 104., y, 92., 39.),
                &encode(self.color(k)),
                13.,
                t.foreground,
            );
        }
        if self.keys.len() > 12 {
            c.button(
                c.rect(27., 68., 45., 26.),
                PalettePage(if page == 0 {
                    self.keys.len() - 1
                } else {
                    page - 1
                }),
                "<",
            );
            c.button(
                c.rect(380., 68., 45., 26.),
                PalettePage((page + 12) % self.keys.len()),
                ">",
            );
        }
        c.text(
            c.rect(24., 375., 117., 36.),
            &self.target.map_or_else(
                || format!("${}", self.token()),
                |i| match i {
                    9 => "Active text".into(),
                    10 => "Active accent".into(),
                    11 => "Hover text".into(),
                    12 => "Hover accent".into(),
                    13 => "Hover fill".into(),
                    _ => ROLES[i].into(),
                },
            ),
            15.,
            t.accent,
        );
        c.button(c.rect(145., 375., 116., 36.), Hex, &self.field_text(Hex));
        c.button(c.rect(265., 375., 48., 36.), CopyColor, "Copy");
        let paste = c.rect(317., 375., 48., 36.);
        if self.copied_color.is_some() {
            c.button(paste, PasteColor, "Paste");
        } else {
            c.text(paste, "Paste", 14., t.secondary);
        }
        c.button(c.rect(369., 375., 59., 36.), Restore, "Restore");
        let color = self.current_color();
        let actions: [fn(u8) -> Action; 4] = [
            |v| Action::Theme(Channel(0, v)),
            |v| Action::Theme(Channel(1, v)),
            |v| Action::Theme(Channel(2, v)),
            |v| Action::Theme(Channel(3, v)),
        ];
        for (i, action) in actions.into_iter().enumerate() {
            let y = 420. + i as f32 * 34.;
            c.text(
                c.rect(24., y, 30., 28.),
                ["R", "G", "B", "A"][i],
                14.,
                t.foreground,
            );
            let r = c.rect(60., y, 310., 28.);
            c.s.sliders.push((r, r, 255, action));
            for n in 0..48 {
                let mut sample = color;
                sample[3] = 255;
                sample[i] = (n * 255 / 47) as u8;
                let col = normalized(sample);
                c.s.shape(
                    c.rect(
                        67.75 + n as f32 * 294.5 / 48.,
                        y + 5.,
                        294.5 / 48. + 0.5,
                        18.,
                    ),
                    col,
                    col,
                    0.,
                );
            }
            let x = 67.75 + color[i] as f32 * 294.5 / 255.;
            c.s.paint.push(Paint::Box(
                c.rect(x - 3., y + 1., 6., 26.),
                [1.; 4],
                [1.; 4],
                2.,
                1.,
                [0., 0., 0., 1.],
            ));
            c.text(
                c.rect(374., y, 53., 28.),
                &color[i].to_string(),
                14.,
                t.foreground,
            );
        }
        if self.bar_panel {
            c.effects();
        } else {
            c.text(
                c.rect(452., 456., 404., 27.),
                "MASTER FONT      /      SIZE      /      OPACITY %",
                13.,
                t.secondary,
            );
            for (i, label) in ROLES.iter().take(9).enumerate() {
                let x = 452. + (i % 2) as f32 * 206.;
                let y = 248. + (i / 2) as f32 * 41.;
                if matches!(i, 5 | 6) && !self.has_gradient() {
                    if i == 5 {
                        c.text(
                            c.rect(x, y, 198., 35.),
                            "No border gradient",
                            13.,
                            t.secondary,
                        );
                    }
                    continue;
                }
                let v = self.role(i);
                let color = self.role_color(i);
                c.button(c.rect(x, y, 198., 35.), Role(i), "");
                c.chip(c.rect(x + 6., y + 8., 19., 19.), normalized(color));
                c.text(
                    c.rect(x + 27., y, 169., 35.),
                    &format!(
                        "{} {v}",
                        match *label {
                            "start" => "border 1",
                            "end" => "border 2",
                            name => name,
                        }
                    ),
                    13.,
                    t.foreground,
                );
            }
            c.button(
                c.rect(658., 412., 198., 35.),
                Palette,
                if self.target.is_some() {
                    "Edit palette"
                } else {
                    "Editing palette"
                },
            );
            for (x, width, id) in [(452., 238., Font), (698., 66., Size), (772., 84., Opacity)] {
                c.button(
                    c.rect(x, 488., width, 38.),
                    id,
                    &format!("{} ▾", self.field_text(id)),
                );
            }
            c.text(
                c.rect(451., 531., 405., 29.),
                if self.preview.1.effects.hover_text.is_some()
                    || self.preview.1.hover.text.is_some()
                {
                    "For bar hover colors, use Bar effects"
                } else {
                    "All settings belong to this theme"
                },
                13.,
                t.secondary,
            );
        }
        c.chip(c.rect(24., 566., 832., 1.), t.panel);
        let message = if !self.typing() && self.confirm.is_none() {
            self.preview_error.as_deref().unwrap_or(&self.message)
        } else {
            &self.message
        };
        let status = format!(
            "{}{}",
            if self.dirty() { "Unsaved  ·  " } else { "" },
            message.lines().next().unwrap_or_default()
        );
        c.text(c.rect(24., 570., 832., 32.), &status, 14., t.accent);
        if self.field == Some(SaveAs) {
            c.button(c.rect(24., 606., 832., 41.), SaveAs, "")
        } else {
            for (x, width, id, label) in [
                (24., 185., Reset, "Reload saved"),
                (220., 202., ResetPreset, "Reset to preset"),
                (433., 183., SaveAs, "Save as…"),
                (627., 229., Apply, "Apply"),
            ] {
                c.button(c.rect(x, 606., width, 41.), id, label)
            }
        }
        if self.in_menu() {
            c.dropdown();
        }
        c.s
    }
}
