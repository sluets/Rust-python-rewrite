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
    fn panel_column(&self, column: usize, y: f32, height: f32) -> Rect {
        self.rect(452. + column as f32 * 206., y, 198., height)
    }
    fn panel_cell(&self, column: usize, row: usize) -> Rect {
        self.panel_column(column, 248. + row as f32 * 41., 35.)
    }
    fn effect_button(&self, hover: bool) -> Rect {
        self.panel_cell(1, if hover { 2 } else { 0 })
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
            || id == Tab(self.e.tab)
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
        } else if let Role(index) = id {
            let k = self.scale;
            let size = 20. * k;
            let swatch = Rect(r.0 + 8. * k, r.1 + (r.3 - size) / 2., size, size);
            let color = normalized(self.e.role_color(index));
            let mut edge = t.foreground;
            edge[3] *= 0.45;
            // Keep transparent colors and the panel color visible against the button.
            if color[3] < 1. {
                let half = size / 2.;
                self.chip(Rect(swatch.0, swatch.1, half, half), edge);
                self.chip(Rect(swatch.0 + half, swatch.1 + half, half, half), edge);
            }
            self.s
                .paint
                .push(Paint::Box(swatch, color, color, 4., k, edge));
            self.s.paint.push(Paint::LeftLabel(
                Rect(r.0 + 40. * k, r.1, r.2 - 48. * k, r.3),
                ROLE_LABELS[index].into(),
                14. * k,
                if accent { t.accent } else { t.foreground },
            ));
        } else {
            let ink = if accent || id == Apply {
                t.accent
            } else {
                t.foreground
            };
            self.text(r, label, 14., ink);
        }
    }
    fn chip(&mut self, r: Rect, c: Color) {
        self.s.shape(r, c, c, 4.);
    }
    fn menu_frame(&mut self, panel: Rect) {
        let mut background = self.t.background;
        background[3] = 1.;
        self.s.paint.push(Paint::Box(
            panel,
            background,
            background,
            8.,
            1.,
            self.t.secondary,
        ));
        self.s.hits.push((panel, Action::Theme(Dismiss)));
    }
    fn menu_item(&mut self, r: Rect, index: usize) -> Color {
        self.button(r, Pick(index), "");
        if self.e.cursor == index {
            self.chip(Rect(r.0, r.1, 3. * self.scale, r.3), self.t.accent);
            self.t.accent
        } else {
            self.t.foreground
        }
    }
    fn effect_dropdown(&mut self, hover: bool) {
        let trigger = self.effect_button(hover);
        let k = self.scale;
        let inset = 4. * k;
        let row_height = 24. * k;
        let gap = 4. * k;
        let start = self.e.offset();
        let total = self.e.options.len();
        let visible = total.min(menu::ROWS);
        let height = visible as f32 * (row_height + gap) - gap;
        let panel = Rect(
            trigger.0,
            trigger.1 + trigger.3 + inset,
            trigger.2,
            height + 2. * inset,
        );
        self.menu_frame(panel);
        let top = panel.1 + inset;
        for (index, label) in self.e.options.iter().enumerate().skip(start).take(visible) {
            let row = Rect(
                panel.0 + inset,
                top + (index - start) as f32 * (row_height + gap),
                panel.2 - 16. * k,
                row_height,
            );
            let ink = self.menu_item(row, index);
            self.text(row, label, 14., ink);
        }
        // The thumb tracks the visible rows. Clicking either side pages the list.
        let unit = height / total as f32;
        let thumb = Rect(
            panel.0 + panel.2 - 8. * k,
            top + start as f32 * unit,
            4. * k,
            visible as f32 * unit,
        );
        self.chip(thumb, self.t.secondary);
        let track = panel.0 + panel.2 - 12. * k;
        self.s.hits.push((
            Rect(track, thumb.1, 12. * k, thumb.3),
            Action::Theme(Page(0)),
        ));
        for (y, length, direction) in [
            (top, thumb.1 - top, -1),
            (thumb.1 + thumb.3, top + height - thumb.1 - thumb.3, 1),
        ] {
            if length > 0. {
                self.s.hits.push((
                    Rect(track, y, 12. * k, length),
                    Action::Theme(Page(direction * menu::ROWS as isize)),
                ));
            }
        }
    }
    fn dropdown(&mut self) {
        let e = self.e;
        let t = self.t;
        if let Some(BarEffect(hover)) = e.field {
            self.effect_dropdown(hover);
            return;
        }
        let font = e.field == Some(Font);
        let presets = e.field == Some(Presets);
        let y = if presets { 57. } else { 191. };
        let (x, width) = match e.field {
            Some(Font | Presets) => (452., 404.),
            Some(Size) => (617., 147.),
            _ => (709., 147.),
        };
        let panel = self.rect(x, y, width, 293.);
        self.menu_frame(panel);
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
            let ink = self.menu_item(r, index);
            let text = if e.field == Some(Opacity) {
                format!("{label}%")
            } else {
                label.clone()
            };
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
    fn effects(&mut self) {
        for (hover, row, title, first) in
            [(false, 0, "Active workspace", 9), (true, 2, "Hover", 11)]
        {
            let id = BarEffect(hover);
            self.text(self.panel_cell(0, row), title, 15., self.t.foreground);
            self.button(
                self.effect_button(hover),
                id,
                &format!("{} ▾", self.e.field_text(id)),
            );
            for column in 0..2 {
                self.button(self.panel_cell(column, row + 1), Role(first + column), "");
            }
        }
        if matches!(
            self.e.preview.1.effects.hover,
            crate::config::Effect::Fill
                | crate::config::Effect::Pill
                | crate::config::Effect::TextOnly
        ) {
            let note = if self.e.preview.1.effects.hover == crate::config::Effect::TextOnly {
                "Text only hides hover and pressed backgrounds"
            } else {
                "Accent sets the fill color"
            };
            self.text(
                self.rect(452., 412., 404., 35.),
                note,
                14.,
                self.t.secondary,
            );
        } else {
            self.button(self.panel_cell(0, 4), Role(13), "");
            self.button(self.panel_cell(1, 4), NoHoverFill, "No fill");
        }
        self.button(self.panel_cell(0, 5), Role(PRESSED_COLOR), "");
        self.button(self.panel_cell(1, 5), ClearPressed, "Use default");
        self.button(self.panel_cell(0, 6), ClearEffects, "Use bar defaults");
        self.button(self.panel_cell(1, 6), Palette, "Edit palette");
        if self.e.field != Some(BarEffect(true)) {
            self.text(
                self.rect(452., 531., 404., 29.),
                "Hover takes priority over the active workspace",
                13.,
                self.t.secondary,
            );
        }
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
        for (column, tab, label) in [
            (0, EditorTab::ThemeColors, "Theme colors"),
            (1, EditorTab::BarEffects, "Bar effects"),
        ] {
            c.button(c.panel_column(column, 216., 28.), Tab(tab), label);
        }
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
            self.target.map_or_else(|| self.token(), |i| ROLE_LABELS[i]),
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
        if self.tab == EditorTab::BarEffects {
            c.effects();
        } else {
            c.text(
                c.rect(452., 456., 404., 27.),
                "MASTER FONT      /      SIZE      /      OPACITY %",
                13.,
                t.secondary,
            );
            for i in 0..9 {
                let bounds = c.panel_cell(i % 2, i / 2);
                if matches!(i, 5 | 6) && !self.has_gradient() {
                    if i == 5 {
                        c.text(bounds, "No border gradient", 13., t.secondary);
                    }
                    continue;
                }
                c.button(bounds, Role(i), "");
            }
            c.button(
                c.panel_cell(1, 4),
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
