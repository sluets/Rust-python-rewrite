use super::*;

impl Panel<'_> {
    pub(super) fn tray(&mut self, m: &Snapshot, style: Option<&TrayStyle>) {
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
}
