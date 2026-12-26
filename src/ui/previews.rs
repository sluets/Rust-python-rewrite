use super::*;
use crate::state::LauncherSource;
impl View<'_> {
    pub fn preview(&self, i: usize, w: f32, h: f32) -> Scene {
        if i == 2
            && let Some(notice) = &self.model.live_notification
        {
            return self.live_notification(notice, w, h);
        }
        if i >= 4 {
            return self.panel_view(i, w, h);
        }
        let (l, t) = &self.config.views[i];
        let mut s = Scene::frame(w, h, t);
        let (a, b, g) = (l.item_width as f32, l.item_height as f32, l.gap as f32);
        let rows = l.rows.unwrap_or(1) as usize;
        let cols = l.columns.unwrap_or(1) as usize;
        let search = l.search_height.unwrap_or(0) as f32;
        let move_destination = (i == 0)
            .then_some(self.model.window_move_destination.as_deref())
            .flatten();
        let installed = i == 0 && self.model.launcher_source == LauncherSource::Installed;
        let live_power = (i == 3).then_some(self.model.live_power.as_ref()).flatten();
        let power_footer = live_power
            .filter(|state| !state.status.is_empty())
            .map_or(0., |_| 28. + g);
        let wallpaper = (i == 1)
            .then_some(self.model.live_wallpaper.as_ref())
            .flatten();
        let wallpaper_header = wallpaper
            .filter(|state| state.outputs.len() > 1 || state.target.is_some())
            .map_or(0., |_| 32. + g);
        let wallpaper_footer = wallpaper
            .filter(|state| !state.status.is_empty())
            .map_or(0., |_| 28. + g);
        let launcher_status = installed && !self.model.status.is_empty();
        let footer_height = if move_destination.is_some() || launcher_status {
            34. + g
        } else {
            0.
        };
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
            0 => (a, search + rows as f32 * (b + g) + footer_height),
            1 => (
                cols as f32 * (a + g) - g,
                rows as f32 * (b + g) - g + wallpaper_header + wallpaper_footer,
            ),
            2 => (art + a + if l.show_close { 36. } else { 0. }, b),
            _ => (3. * a + 2. * g, 2. * b + g + power_footer),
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
                if i == 0 && self.model.launcher_source == LauncherSource::Windows {
                    "Window switcher"
                } else {
                    NAMES[i]
                },
                size * 1.16,
                fg,
            )
        }
        if i != 2 {
            s.begin_clip(canvas.rect(0., 0., width, height + head));
        }
        let selected = |j| self.model.selected[i] == j;
        match i {
            0 => {
                let windows = self.model.launcher_source == LauncherSource::Windows;
                let demo = self.model.launcher_source == LauncherSource::Demo;
                let field = r(0., 0., if l.show_close { a - 44. } else { a }, search);
                s.shape(field, panel, panel, radius);
                let search_state = &self.model.search;
                let editor = &search_state.editor;
                if editor.text.is_empty() {
                    s.label(
                        field,
                        if windows {
                            "Search open windows…"
                        } else if installed && self.model.hidden_apps_only {
                            "Search hidden apps"
                        } else if installed {
                            "Search apps"
                        } else {
                            "Search applications…"
                        },
                        size,
                        muted,
                    );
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
                let list_bounds = Rect(0., search + g, a, height - search - g - footer_height);
                s.begin_clip(r(
                    list_bounds.0,
                    list_bounds.1,
                    list_bounds.2,
                    list_bounds.3,
                ));
                let apps = &self.model.apps;
                let web =
                    self.model.website_row.is_some() && crate::desktop::is_web_query(&editor.text);
                let count = search_state.count(apps.len());
                let first = search_state.cursor.first;
                let selected =
                    |id| search_state.app(search_state.cursor.index, apps.len()) == Some(id);
                if count == 0 && !launcher_status {
                    s.label(
                        r(0., search + g, a, b),
                        if windows {
                            if apps.is_empty() {
                                "No open windows"
                            } else {
                                "No matching windows"
                            }
                        } else if web {
                            "No matching websites"
                        } else {
                            "No matching applications"
                        },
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
                for (Rect(_, y, _, _), (j, (app, kind))) in list.layout(Axis::Column, list_bounds) {
                    let row = r(0., y, a, b);
                    let marked = windows && self.model.marked_windows.contains(&j);
                    let highlighted = selected(j) || marked;
                    let fill = if highlighted { panel } else { t.background };
                    s.button(row, Action::Choose(i, j), self.pointer(), highlighted)
                        .panel(&mut s, t, [fill, fill], radius, 1.5 * unit);
                    let enabled = l
                        .icons
                        .as_ref()
                        .and_then(|icons| icons.enabled)
                        .unwrap_or(true);
                    let requested =
                        l.icons.as_ref().and_then(|icons| icons.size).unwrap_or(36) as f32;
                    let d = (b - 10.).min(a * 0.38).min(requested);
                    let tile = r(10., y + (b - d) * 0.5, d, d);
                    let letter = app
                        .chars()
                        .next()
                        .map(|c| c.to_string())
                        .unwrap_or_default();
                    let icon = if demo {
                        Some(format!("assets/icons/{kind}.svg"))
                    } else if self.model.launcher_source == LauncherSource::Installed {
                        self.model.desktop_icons.get(j).cloned().flatten()
                    } else {
                        None
                    };
                    if enabled && let Some(icon) = icon {
                        s.paint.push(Paint::Image(
                            tile,
                            icon,
                            7. * unit,
                            Some((letter, size, t.active())),
                        ));
                    } else {
                        let tint = if highlighted { t.active() } else { muted };
                        s.shape(tile, tint, tint, 7. * unit);
                        s.label(tile, if marked { "✓" } else { &letter }, size, t.background);
                    }
                    let show_description = l.show_descriptions.unwrap_or(true) && !web;
                    let (title_fraction, detail_start, detail_width) = if windows {
                        (0.67, 0.68, 0.29)
                    } else if !show_description {
                        (0.97, 0., 0.)
                    } else {
                        (0.57, 0.58, 0.4)
                    };
                    let title = if demo && kind == "Timer" {
                        "Timer".into()
                    } else {
                        app.clone()
                    };
                    let title_end = a * title_fraction;
                    if windows {
                        s.paint.push(Paint::Flow(
                            r(d + 14., y, title_end - d - 14., b),
                            title,
                            size,
                            fg,
                            true,
                        ));
                    } else {
                        let title_start = (10. + d + l.icon_text_padding.unwrap_or(12) as f32)
                            .min(title_end - 1.);
                        s.paint.push(Paint::LeftLabel(
                            r(title_start, y, title_end - title_start, b),
                            title,
                            size,
                            fg,
                        ));
                    }
                    if windows && let Some((workspace, class)) = kind.split_once('\n') {
                        s.paragraph(
                            r(a * detail_start, y, a * detail_width, b * 0.5),
                            workspace,
                            size * 0.84,
                            fg,
                        );
                        s.paragraph(
                            r(a * detail_start, y + b * 0.5, a * detail_width, b * 0.5),
                            class,
                            size * 0.77,
                            muted,
                        );
                    } else if windows || show_description {
                        s.paint.push(Paint::Flow(
                            r(a * detail_start, y, a * detail_width, b),
                            if demo && kind == "Timer" {
                                "Stopwatch · Alarm".into()
                            } else {
                                kind.clone()
                            },
                            size * 0.84,
                            muted,
                            !installed,
                        ));
                    }
                }
                s.end_clip();
                if let Some(destination) = move_destination {
                    let bounds = r(0., height - 34., a, 34.);
                    let marks = &self.model.marked_windows;
                    let action = marks
                        .first()
                        .copied()
                        .or_else(|| search_state.app(search_state.cursor.index, apps.len()))
                        .map(Action::MoveWindow);
                    if let Some(action) = action {
                        s.button(bounds, action, self.pointer(), false).panel(
                            &mut s,
                            t,
                            [panel, panel],
                            radius,
                            1.5 * unit,
                        );
                    }
                    let label = if marks.is_empty() {
                        format!("Move to workspace {destination}  ·  Ctrl+Enter")
                    } else {
                        format!(
                            "Move {} marked to workspace {destination}  ·  Ctrl+Enter",
                            marks.len()
                        )
                    };
                    s.label(
                        bounds,
                        &label,
                        size * 0.86,
                        if action.is_some() { fg } else { muted },
                    );
                } else if launcher_status {
                    s.paint.push(Paint::Flow(
                        r(0., height - 34., a, 34.),
                        self.model.status.clone(),
                        size * 0.84,
                        muted,
                        false,
                    ));
                }
            }
            1 => {
                if let Some(state) = wallpaper
                    && wallpaper_header > 0.
                {
                    let count = state.outputs.len() + 1;
                    let button_width = (width - g * (count - 1) as f32) / count as f32;
                    for (index, name) in std::iter::once("All displays")
                        .chain(state.outputs.iter().map(String::as_str))
                        .enumerate()
                    {
                        let bounds = r(index as f32 * (button_width + g), 0., button_width, 32.);
                        let active = if index == 0 {
                            state.target.is_none()
                        } else {
                            state.target.as_deref() == Some(name)
                        };
                        let button = s.control(
                            bounds,
                            Action::WallpaperOutput(index),
                            self.pointer(),
                            active,
                            !state.pending,
                        );
                        button.panel(&mut s, t, [panel, t.background], radius, unit);
                        s.label(bounds, name, size * 0.83, button.tint(t, fg));
                    }
                }
                s.begin_clip(r(
                    0.,
                    wallpaper_header,
                    width,
                    height - wallpaper_header - wallpaper_footer,
                ));
                let grid = Grid::new(Rect(0., 0., a, b), g, cols);
                let start = self.model.first_wall_row * cols;
                for (slot, path) in self
                    .model
                    .wallpapers
                    .iter()
                    .skip(start)
                    .take(rows * cols)
                    .enumerate()
                {
                    let j = start + slot;
                    let Rect(x, y, _, _) = grid.cell(slot);
                    let y = y + wallpaper_header;
                    let tile = r(x, y, a, b);
                    // Enter and resize may retarget a stationary pointer. Only actual
                    // navigation moves the cursor, so never tint a second tile.
                    let pointer = if selected(j) {
                        self.pointer()
                    } else {
                        Pointer::default()
                    };
                    let button = s.control(
                        tile,
                        Action::Choose(i, j),
                        pointer,
                        selected(j),
                        wallpaper.is_none_or(|state| !state.pending),
                    );
                    let stroke = 3. * unit;
                    button.panel(&mut s, t, [panel, t.background], radius, stroke);
                    let inner = r(x + 3., y + 3., a - 6., b - 6.);
                    s.paint.push(Paint::Image(
                        inner,
                        path.clone(),
                        (radius - stroke).max(0.),
                        Some((
                            if wallpaper.is_some() {
                                std::path::Path::new(path)
                                    .file_stem()
                                    .and_then(|name| name.to_str())
                                    .unwrap_or("Image")
                                    .to_owned()
                            } else {
                                format!("{:02}", j + 1)
                            },
                            size,
                            muted,
                        )),
                    ));
                }
                s.end_clip();
                if let Some(state) = wallpaper
                    && wallpaper_footer > 0.
                {
                    s.label(
                        r(0., height - 28., width, 28.),
                        &state.status,
                        size * 0.82,
                        fg,
                    );
                }
            }
            2 => {
                s.hits.push((Rect(0., 0., w, h), Action::Close(2)));
                if art > 0. {
                    let cover = r(0., 0., b, b);
                    s.shape(cover, muted, panel, radius);
                    s.paint.push(Paint::Image(
                        cover,
                        if self.model.timer_notice.is_some() {
                            "assets/icons/Timer.svg".into()
                        } else {
                            self.model.artwork.clone()
                        },
                        radius,
                        Some(("♫".into(), size * 1.85, fg)),
                    ));
                }
                // Use spare vertical padding for a second line without moving
                // the artwork, close button or dismissal target.
                let extra = (l.padding as f32 * 0.4).min(7.);
                s.paragraph(
                    r(art, -extra, a, b * 0.54 + extra),
                    self.model
                        .timer_notice
                        .as_ref()
                        .map_or(self.model.notification.0.as_str(), |n| n.0),
                    size,
                    fg,
                );
                s.paragraph(
                    r(art, b * 0.54, a, b * 0.46 + extra),
                    self.model
                        .timer_notice
                        .as_ref()
                        .map_or(self.model.notification.1.as_str(), |n| n.1.as_str()),
                    size * 0.76,
                    accent,
                );
            }
            3 if live_power.is_some() => {
                let state = live_power.expect("live power state");
                let cell_width = (width - g) / 2.;
                for (index, choice) in crate::power::Choice::ALL.into_iter().enumerate() {
                    let x = (cell_width + g) * (index % 2) as f32;
                    let y = (b + g) * (index / 2) as f32;
                    let tile = r(x, y, cell_width, b);
                    let button = s.control(
                        tile,
                        Action::LivePower(choice),
                        self.pointer(),
                        false,
                        !state.pending,
                    );
                    button.panel(&mut s, t, [panel, t.background], radius, 2. * unit);
                    s.label(
                        r(x, y + b * 0.05, cell_width, b * 0.55),
                        choice.icon(),
                        size * 2.,
                        button.tint(t, muted),
                    );
                    s.label(
                        r(x, y + b * 0.56, cell_width, b * 0.4),
                        choice.label(),
                        size * 0.88,
                        button.tint(t, fg),
                    );
                }
                if power_footer > 0. {
                    s.label(
                        r(0., height - 28., width, 28.),
                        &state.status,
                        size * 0.82,
                        fg,
                    );
                }
            }
            _ => {
                for (j, (icon, name)) in self.model.power.iter().enumerate() {
                    let x = (a + g) * (j % 3) as f32;
                    let y = (b + g) * (j / 3) as f32;
                    let r = |x, dy, w, h| r(x, y + dy, w, h);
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
        if i != 2 {
            s.end_clip();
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

    fn live_notification(&self, notice: &crate::notifications::Notice, w: f32, h: f32) -> Scene {
        let (layout, theme) = &self.config.views[2];
        let mut scene = Scene::frame(w, h, theme);
        let gap = layout.gap as f32;
        let card_height = layout.item_height as f32;
        let width = layout.item_width as f32
            + if layout.show_art.unwrap_or(false) {
                card_height + gap
            } else {
                0.
            };
        let canvas = Canvas::new(
            layout,
            w,
            h,
            width,
            card_height + notice.extra_height() as f32,
        );
        let size = theme.size as f32 * canvas.scale;
        let radius = theme.radius as f32 * canvas.scale;
        let dismiss = Action::NotificationDismiss(notice.generation);
        let default = notice.actions.iter().position(|(key, _)| key == "default");
        let activate = default.map_or(dismiss, |index| {
            Action::NotificationInvoke(notice.generation, index)
        });
        scene.hits.push((Rect(0., 0., w, h), activate));
        let icon = notice
            .icon
            .as_ref()
            .filter(|_| layout.show_art.unwrap_or(false));
        let inset = if icon.is_some() {
            card_height + gap
        } else {
            0.
        };
        if let Some(icon) = icon {
            let bounds = canvas.rect(0., 0., card_height, card_height);
            scene.paint.push(Paint::NotificationIcon(
                bounds,
                format!("notification:{}", notice.generation),
                icon.clone(),
                radius,
            ));
        }
        let show_close = layout.show_close || default.is_some();
        let text_width = (width - inset - if show_close { 26. } else { 0. }).max(1.);
        let primary = self.model.notification_text.primary.text();
        let secondary = self.model.notification_text.secondary.text();
        let show_secondary = !notice.body.is_empty() || !secondary.is_empty();
        // Equal treatment of artist and title is specific to music
        // notifications; other applications retain their message hierarchy.
        if matches!(
            notice.app_name.as_str(),
            "Shell Lab Music" | "Shell Lab Spotify"
        ) && show_secondary
        {
            let line_height = card_height * 0.5;
            for (index, text) in [primary, secondary].into_iter().enumerate() {
                scene.paint.push(Paint::Flow(
                    canvas.rect(inset, index as f32 * line_height, text_width, line_height),
                    text.into(),
                    size,
                    theme.foreground,
                    false,
                ));
            }
        } else {
            scene.paragraph(
                canvas.rect(
                    inset,
                    0.,
                    text_width,
                    if show_secondary {
                        card_height * 0.58
                    } else {
                        card_height
                    },
                ),
                primary,
                size,
                theme.foreground,
            );
            if show_secondary {
                scene.paragraph(
                    canvas.rect(inset, card_height * 0.58, text_width, card_height * 0.42),
                    secondary,
                    size * 0.76,
                    theme.accent,
                );
            }
        }
        for (slot, (index, (_, label))) in notice
            .actions
            .iter()
            .enumerate()
            .filter(|(_, (key, _))| key != "default")
            .enumerate()
        {
            let button_width = (width - gap) / 2.;
            let bounds = canvas.rect(
                (slot % 2) as f32 * (button_width + gap),
                card_height + 4. + (slot / 2) as f32 * 34.,
                button_width,
                30.,
            );
            let action = Action::NotificationInvoke(notice.generation, index);
            scene.button(bounds, action, self.pointer(), false).panel(
                &mut scene,
                theme,
                [theme.panel, theme.panel],
                radius,
                1.,
            );
            scene.label(bounds, label, size * 0.82, theme.foreground);
        }
        if show_close {
            let bounds = canvas.rect(width - 26., 0., 26., 26.);
            let button = scene.button(bounds, dismiss, self.pointer(), false);
            scene.label(
                bounds,
                "×",
                size,
                if button.hot {
                    theme.hot()
                } else {
                    theme.foreground
                },
            );
        }
        scene
    }
}

#[test]
fn gallery_shares_one_cursor_between_pointer_and_keys() {
    use crate::input::Key;
    let cfg = Config::fixture();
    let mut model = MockProvider::default();
    let theme = &cfg.views[1].1;
    let check = |model: &MockProvider, hover, index| {
        let scene = View {
            config: &cfg,
            model: model.snapshot(),
            hover,
            pressed: None,
        }
        .preview(1, 820., 384.);
        let marked:Vec<_>=scene.hits.iter().filter_map(|(bounds,action)|{
            if let Action::Choose(1,id)=action && scene.paint.iter().any(|paint|matches!(paint,Paint::Box(r,_,_,_,_,color) if r==bounds && (*color==theme.active() || *color==theme.hot()))) {Some(*id)} else {None}
        }).collect();
        assert_eq!(marked, [index]);
        assert_eq!(model.snapshot().selected[1], index);
    };
    let hover = Some(Action::Choose(1, 6));
    model.point_at(hover);
    check(&model, hover, 6);
    model.move_grid(Key::Down, 5, 3);
    check(&model, None, 11);
    check(&model, hover, 11);
    model.point_at(hover);
    check(&model, hover, 6);
    model.move_grid(Key::PageDown, 5, 3);
    model.point_at(Some(Action::Choose(1, 19)));
    model.move_grid(Key::Left, 5, 3);
    check(&model, None, 18);
}
