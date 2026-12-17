use super::*;

impl Panel<'_> {
    pub(super) fn burst(&mut self, m: &Snapshot, gap: f32) {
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
