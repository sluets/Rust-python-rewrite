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
        let inset = g.min(w * 0.05);
        let display_width = w - 2. * inset;
        let expression = c.expression();
        let history_size = (display_width / (expression.chars().count().max(1) as f32 * 0.69))
            .clamp(t.size as f32 * 0.55, t.size as f32 * 0.85);
        self.scene.paint.push(Paint::LeftLabel(
            self.rect(inset, 0., display_width, screen * 0.38),
            expression,
            history_size * self.canvas.scale,
            t.secondary,
        ));
        self.scene.paint.push(Paint::RightLabel(
            self.rect(inset, screen * 0.38, display_width, screen * 0.62),
            c.value().into(),
            t.size as f32 * self.canvas.scale * 2.2,
            t.foreground,
        ));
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

#[test]
fn calculator_separates_expression_from_right_aligned_result() {
    let config = Config::fixture();
    let mut model = MockProvider::default();
    for key in "0.1+0.2-0.3=".chars() {
        model.activate(Action::Calc(key), 0);
    }
    let scene = View {
        config: &config,
        model: model.snapshot(),
        hover: None,
        pressed: None,
    }
    .preview(8, 360., 452.);
    let expression = scene
        .paint
        .iter()
        .find_map(|paint| match paint {
            Paint::LeftLabel(bounds, text, ..) if text == "0.1 + 0.2 − 0.3 =" => Some(*bounds),
            _ => None,
        })
        .unwrap();
    let result = scene
        .paint
        .iter()
        .find_map(|paint| match paint {
            Paint::RightLabel(bounds, text, ..) if text == "0" => Some(*bounds),
            _ => None,
        })
        .unwrap();
    assert_eq!(expression.0, result.0);
    assert_eq!(expression.2, result.2);
    assert!((expression.1 + expression.3 - result.1).abs() < 0.01);
    assert_eq!(
        scene
            .hits
            .iter()
            .filter(|(_, action)| matches!(action, Action::Calc(_)))
            .count(),
        20
    );
}
