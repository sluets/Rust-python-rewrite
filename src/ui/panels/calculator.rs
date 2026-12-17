use super::*;

impl Panel<'_> {
    pub(super) fn calculator(&mut self, m: &Snapshot, gap: f32) {
        use crate::tools::symbol;
        let c = &m.calc;
        let (w, h) = (self.width, self.height);
        let g = gap.min(w / 14.).min(h / 20.);
        let screen = h * 0.23;
        let r = self.rect(0., 0., w, screen);
        let t = self.theme;
        self.scene.shape(
            r,
            t.panel,
            t.background,
            t.radius as f32 * self.canvas.scale,
        );
        self.label(
            self.rect(0., 0., w, screen * 0.36),
            &c.history,
            0.85,
            t.secondary,
        );
        let value = c.value();
        let factor = (w / (value.len().max(1) as f32 * 0.69 * t.size as f32)).min(2.2);
        self.label(
            self.rect(0., screen * 0.31, w, screen * 0.66),
            value,
            factor,
            t.foreground,
        );
        let cw = (w - 3. * g) / 4.;
        let ch = (h - screen - 5. * g) / 5.;
        for (i, key) in "C±%/789*456-123+0.←=".chars().enumerate() {
            let r = self.rect(
                (i % 4) as f32 * (cw + g),
                screen + g + (i / 4) as f32 * (ch + g),
                cw,
                ch,
            );
            let b = self.scene.button(
                r,
                Action::Calc(key),
                self.pointer,
                c.pending.is_some_and(|(_, op)| op == key),
            );
            let fill = if b.pressed {
                t.secondary
            } else if key == '=' {
                t.accent
            } else {
                t.panel
            };
            b.panel(
                &mut self.scene,
                t,
                [fill; 2],
                t.radius as f32 * self.canvas.scale,
                1.5 * self.canvas.scale,
            );
            let color = if key == '=' {
                t.background
            } else if i % 4 == 3 {
                t.accent
            } else if i < 4 {
                t.secondary
            } else {
                t.foreground
            };
            self.label(r, &symbol(key).to_string(), 1.18, color);
        }
    }
}
