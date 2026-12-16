use super::*;
impl View<'_> {
    pub fn preview(&self, i: usize, w: f32, h: f32) -> Scene {
        let (l, t) = &self.config.views[i];
        let mut s = Scene::frame(w, h, t);
        let (a, b, g) = (l.item_width as f32, l.item_height as f32, l.gap as f32);
        let rows = l.rows.unwrap_or(1) as usize;
        let cols = l.columns.unwrap_or(1) as usize;
        let search = l.search_height.unwrap_or(0) as f32;
        let art = if l.show_art.unwrap_or(false) {
            b + g
        } else {
            0.
        };
        let head = if l.title {
            40. + g
        } else if l.show_close && (i == 1 || i == 3) {
            28. + g
        } else {
            0.
        };
        let (width, height) = match i {
            0 => (a, search + rows as f32 * (b + g)),
            1 => (cols as f32 * (a + g) - g, rows as f32 * (b + g) - g),
            2 => (art + a + if l.show_close { 36. } else { 0. }, b),
            _ => (3. * a + 2. * g, b),
        };
        let canvas = Canvas::new(l, w, h, width, height + head);
        let unit = canvas.scale;
        let r = |x, y, w, h| canvas.rect(x, y + head, w, h);
        let size = t.size as f32 * unit;
        let radius = t.radius as f32 * unit;
        let fg = t.foreground;
        let muted = t.secondary;
        let panel = t.panel;
        let accent = t.accent;
        if l.title {
            s.label(
                canvas.rect(0., 0., if l.show_close { width - 48. } else { width }, 40.),
                NAMES[i],
                size * 1.16,
                fg,
            )
        }
        let selected = |j| self.model.selected[i] == j;
        match i {
            0 => {
                let field = r(0., 0., if l.show_close { a - 44. } else { a }, search);
                s.shape(field, panel, panel, radius);
                let search_state = &self.model.search;
                let editor = &search_state.editor;
                if editor.text.is_empty() {
                    s.label(field, "Search applications…", size, muted);
                }
                if search_state.focused || !editor.text.is_empty() {
                    let inset = 12. * unit;
                    let inside = Rect(
                        field.0 + inset,
                        field.1,
                        (field.2 - 2. * inset).max(0.),
                        field.3,
                    );
                    let cursor = if search_state.focused {
                        accent
                    } else {
                        [0.; 4]
                    };
                    s.paint.push(Paint::Input(
                        inside,
                        editor.text.clone(),
                        editor.caret,
                        size,
                        fg,
                        cursor,
                        editor.all && search_state.focused,
                    ));
                }
                let apps = &self.model.apps;
                let count = search_state.count(apps.len());
                let first = search_state.cursor.first;
                let selected =
                    |id| search_state.app(search_state.cursor.index, apps.len()) == Some(id);
                if count == 0 {
                    s.label(
                        r(0., search + g, a, b),
                        "No matching applications",
                        size,
                        muted,
                    );
                }
                let mut list = Line::new();
                for pos in first..(first + rows).min(count) {
                    if let Some(id) = search_state.app(pos, apps.len()) {
                        list.push(g, Size::Fixed(b), b, (id, &apps[id]));
                    }
                }
                for (Rect(_, y, _, _), (j, (app, kind))) in
                    list.layout(Axis::Column, Rect(0., search + g, a, height - search - g))
                {
                    let row = r(0., y, a, b);
                    let fill = if selected(j) { panel } else { t.background };
                    s.button(row, Action::Choose(i, j), self.pointer(), selected(j))
                        .panel(&mut s, t, [fill, fill], radius, 1.5 * unit);
                    let d = (b - 10.).min(36.);
                    let tile = r(10., y + (b - d) * 0.5, d, d);
                    let tint = if selected(j) { t.active() } else { muted };
                    s.shape(tile, tint, tint, 7. * unit);
                    s.label(
                        tile,
                        app.get(..app.chars().next().map_or(0, char::len_utf8))
                            .unwrap_or_default(),
                        size,
                        t.background,
                    );
                    s.label(r(d + 14., y, a * 0.57 - d - 14., b), app, size, fg);
                    s.label(r(a * 0.58, y, a * 0.4, b), kind, size * 0.84, muted);
                }
            }
            1 => {
                let grid = Grid::new(Rect(0., 0., a, b), g, cols);
                for j in 0..rows * cols {
                    let Rect(x, y, _, _) = grid.cell(j);
                    let tile = r(x, y, a, b);
                    let hue = j as f32 * 2.4;
                    let channel = |offset: f32| 0.49 + 0.29 * (hue + offset).cos();
                    let sky = [channel(0.), channel(2.), channel(4.), 1.];
                    s.button(tile, Action::Choose(i, j), self.pointer(), selected(j))
                        .panel(&mut s, t, [sky, t.background], radius, 3. * unit);
                    let d = b.min(a) * 0.3;
                    let sun = r(
                        x + (a - d) * (0.14 + (j * 29 % 72) as f32 * 0.01),
                        y + b * (0.14 + (j * 7 % 20) as f32 * 0.01),
                        d,
                        d,
                    );
                    s.shape(sun, fg, accent, d * unit * 0.5);
                    for k in 0..3 {
                        let c = [0.11, 0.1, 0.14, 0.52];
                        let len = a * (0.35 + ((k * 41 + j * 17) % 46) as f32 * 0.01);
                        s.shape(
                            r(
                                x + (a - len) * 0.5,
                                y + b * (0.62 + k as f32 * 0.09),
                                len,
                                b * 0.04,
                            ),
                            c,
                            c,
                            2. * unit,
                        );
                    }
                }
            }
            2 => {
                if art > 0. {
                    let cover = r(0., 0., b, b);
                    s.shape(cover, muted, panel, radius);
                    s.label(cover, "♫", size * 1.85, fg);
                }
                s.label(
                    r(art, 0., a, b * 0.54),
                    &self.model.notification.0,
                    size,
                    fg,
                );
                s.label(
                    r(art, b * 0.54, a, b * 0.46),
                    &self.model.notification.1,
                    size * 0.76,
                    accent,
                );
            }
            _ => {
                for (j, (icon, name)) in self.model.power.iter().enumerate() {
                    let x = (a + g) * j as f32;
                    let tile = r(x, 0., a, b);
                    s.button(tile, Action::Choose(i, j), self.pointer(), selected(j))
                        .panel(&mut s, t, [panel, t.background], radius, 2. * unit);
                    s.label(
                        r(x, b * 0.05, a, b * 0.55),
                        icon,
                        size * 2.,
                        if selected(j) { t.active() } else { muted },
                    );
                    s.label(r(x, b * 0.56, a, b * 0.4), name, size * 0.88, fg);
                }
            }
        }
        if l.show_close {
            let close = Rect(0., 0., w - 2., h).overlay(7., 40., 40.);
            let button = s.button(close, Action::Toggle(i), self.pointer(), false);
            s.label(
                close,
                "×",
                t.size as f32 * 1.35,
                if button.hot { t.hot() } else { fg },
            );
        }
        s
    }
}
