use super::*;

impl Panel<'_> {
    pub(super) fn tray(&mut self, m: &Snapshot, style: Option<&TrayStyle>, modules: &[Module]) {
        if let Some(tray) = &m.live_tray {
            self.live_tray(m, tray, style, modules);
            return;
        }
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
            self.scene.tray_icon(
                self.rect(x - size / 2., (side - size) / 2., size, size),
                format!("assets/icons/{icon}.svg"),
                8. * self.canvas.scale,
                t,
                style,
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

    fn live_tray(
        &mut self,
        m: &Snapshot,
        tray: &crate::tray::Snapshot,
        style: Option<&TrayStyle>,
        modules: &[Module],
    ) {
        let (w, h) = (self.width, self.height);
        let t = self.theme;
        let footer = 28.;
        let (page, count, per_page) = if let Some(menu) = tray
            .menu
            .as_ref()
            .filter(|menu| m.tray_direct.is_none_or(|(id, _)| id == menu.item))
        {
            let title = tray
                .items
                .iter()
                .find(|item| item.id == menu.item)
                .map_or("", |item| item.title.as_str());
            self.button(
                self.rect(0., 0., 42., 30.),
                if menu.nested {
                    Action::TrayMenuBack(menu.generation)
                } else {
                    Action::TrayMenuClose
                },
                if menu.nested { "‹" } else { "×" },
                false,
            );
            self.label(self.rect(48., 0., w - 48., 30.), title, 0.94, t.accent);
            let row_height = crate::tray::MENU_ROW_HEIGHT as f32;
            let capacity = crate::tray::menu_capacity(h as u32, menu.rows.len());
            let offset = m
                .tray_menu_scroll
                .min(menu.rows.len().saturating_sub(capacity));
            for (index, row) in menu.rows.iter().skip(offset).take(capacity).enumerate() {
                let y = 36. + index as f32 * row_height;
                let bounds = self.rect(0., y, w, row_height - 2.);
                if row.separator {
                    self.scene.shape(
                        self.rect(8., y + row_height / 2., w - 16., 1.),
                        t.secondary,
                        t.secondary,
                        0.,
                    );
                    continue;
                }
                let mut label = String::new();
                if let Some(checked) = row.toggle {
                    label.push_str(if checked { "✓  " } else { "○  " });
                }
                label.push_str(&row.label);
                if row.submenu {
                    label.push_str("  ›");
                }
                if row.enabled {
                    self.button(
                        bounds,
                        Action::TrayMenuRow(menu.generation, row.id),
                        &label,
                        false,
                    );
                } else {
                    self.label(bounds, &label, 0.85, t.secondary);
                }
            }
            if menu.rows.is_empty() {
                self.label(
                    self.rect(0., 40., w, h - 80.),
                    "No menu items",
                    0.9,
                    t.secondary,
                );
            }
            if menu.rows.len() > capacity {
                let scroll_height = crate::tray::MENU_SCROLL_FOOTER as f32;
                if offset > 0 {
                    self.button(
                        self.rect(0., h - scroll_height, w / 2. - 3., scroll_height),
                        Action::TrayPage(-1),
                        "↑",
                        false,
                    );
                }
                if offset + capacity < menu.rows.len() {
                    self.button(
                        self.rect(w / 2. + 3., h - scroll_height, w / 2. - 3., scroll_height),
                        Action::TrayPage(1),
                        "↓",
                        false,
                    );
                }
            }
            return;
        } else if let Some((id, _)) = m.tray_direct {
            let title = tray
                .items
                .iter()
                .find(|item| item.id == id)
                .map_or("", |item| item.title.as_str());
            self.label(self.rect(0., 0., w, h * 0.4), title, 1., t.accent);
            self.label(
                self.rect(0., h * 0.4, w, h * 0.3),
                "Loading menu…",
                0.85,
                t.secondary,
            );
            (0, 0, crate::tray::ITEM_PAGE)
        } else {
            let items: Vec<_> = tray
                .remaining(modules)
                .skip(m.tray_page * crate::tray::ITEM_PAGE)
                .take(crate::tray::ITEM_PAGE)
                .collect();
            let columns = items.len().clamp(1, 4);
            let rows = items.len().div_ceil(columns).max(1);
            let cw = w / columns as f32;
            let rh = (h - footer) / rows as f32;
            let auto = (cw - 8.).min(rh - 36.).max(1.);
            let (side, _, size) = style.map_or((auto, auto, auto * 0.64), |style| {
                style.metrics(1, cw - 8., rh - 36.)
            });
            for (index, item) in items.iter().enumerate() {
                let center = (index % columns) as f32 * cw + cw / 2.;
                let y = (index / columns) as f32 * rh + (rh - side - 26.) / 2.;
                self.button(
                    self.rect(center - side / 2., y, side, side),
                    Action::TrayActivate(item.id),
                    "",
                    item.attention,
                );
                self.scene.live_tray_icon(
                    self.rect(center - size / 2., y + (side - size) / 2., size, size),
                    item,
                    8. * self.canvas.scale,
                    t,
                    style,
                    None,
                );
                self.label(
                    self.rect(center - cw / 2., y + side + 2., cw, 24.),
                    &item.title,
                    0.72,
                    t.foreground,
                );
            }
            if items.is_empty() {
                self.label(self.rect(0., 0., w, h), "No tray items", 1., t.secondary);
            }
            (
                m.tray_page,
                tray.remaining(modules).count(),
                crate::tray::ITEM_PAGE,
            )
        };
        let pages = count.div_ceil(per_page);
        if pages > 1 {
            if page > 0 {
                self.button(
                    self.rect(0., h - footer, 44., footer),
                    Action::TrayPage(-1),
                    "‹",
                    false,
                );
            }
            if page + 1 < pages {
                self.button(
                    self.rect(w - 44., h - footer, 44., footer),
                    Action::TrayPage(1),
                    "›",
                    false,
                );
            }
            self.label(
                self.rect(48., h - footer, w - 96., footer),
                &format!("{} / {pages}", page + 1),
                0.75,
                t.secondary,
            );
        }
    }
}
