//! Additional mock views use the same input targets and GPU commands as the bar.
use super::*;

mod burst;
mod calculator;
mod clock;
mod media;
mod sound;
mod timer;
mod tray;

struct Panel<'a> {
    scene: Scene,
    bounds: Rect,
    canvas: Canvas,
    theme: &'a Theme,
    pointer: Pointer,
    width: f32,
    height: f32,
}
impl Panel<'_> {
    fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        self.canvas.rect(x, y, w, h)
    }
    fn label(&mut self, r: Rect, text: &str, factor: f32, c: Color) {
        self.scene.label(
            r,
            text,
            self.theme.size as f32 * self.canvas.scale * factor,
            c,
        )
    }
    fn button(&mut self, r: Rect, a: Action, text: &str, selected: bool) {
        let t = self.theme;
        let b = self.scene.button(r, a, self.pointer, selected);
        let fill = if b.pressed { t.background } else { t.panel };
        b.panel(
            &mut self.scene,
            t,
            [fill; 2],
            t.radius as f32 * self.canvas.scale,
            1.5 * self.canvas.scale,
        );
        self.label(r, text, 0.94, b.tint(t, t.foreground));
    }
    fn image(&mut self, r: Rect, path: String) {
        self.scene
            .paint
            .push(Paint::Image(r, path, 8. * self.canvas.scale, None));
    }
    fn slider(&mut self, r: Rect, value: u8, max: u8, action: fn(u8) -> Action) {
        self.slider_visual(r, value, max);
        // Use a continuous hit region, even when the visual track is very thin.
        self.scene.sliders.push((r, r, max, action));
    }
    fn slider_visual(&mut self, r: Rect, value: u8, max: u8) {
        let Rect(x, y, w, h) = r;
        let u = self.canvas.scale;
        let pos = (w - 14. * u) * value as f32 / max as f32;
        let cy = y + h / 2.;
        let t = self.theme;
        self.scene
            .shape(Rect(x, cy - 3. * u, w, 6. * u), t.panel, t.panel, 3. * u);
        self.scene.shape(
            Rect(x, cy - 3. * u, pos + 7. * u, 6. * u),
            t.accent,
            t.accent,
            3. * u,
        );
        self.scene.shape(
            Rect(x + pos, cy - 7. * u, 14. * u, 14. * u),
            t.foreground,
            t.foreground,
            7. * u,
        );
    }
}
impl View<'_> {
    pub fn panel_view(&self, i: usize, w: f32, h: f32) -> Scene {
        let (l, t) = &self.config.views[i];
        let head = if l.title || l.show_close { 46. } else { 0. };
        let dynamic_menu = i == 6
            && (self.model.sound_open
                || self
                    .model
                    .live_tray
                    .as_ref()
                    .and_then(|tray| tray.menu.as_ref())
                    .is_some_and(|menu| {
                        self.model.tray_direct.is_none_or(|(id, _)| id == menu.item)
                    }));
        let (width, height, mut canvas) = if dynamic_menu {
            let pad = l.padding as f32;
            let width = (w - 2. * pad).max(1.);
            let height = (h - 2. * pad - head).max(1.);
            (width, height, Canvas::unscaled(pad, pad))
        } else {
            let (width, height) = (l.item_width as f32, l.item_height as f32);
            (width, height, Canvas::new(l, w, h, width, height + head))
        };
        let mut scene = Scene::frame(w, h, t);
        if l.title {
            scene.label(
                canvas.rect(0., 0., width, 40.),
                NAMES[i],
                t.size as f32 * canvas.scale,
                t.foreground,
            );
        }
        canvas.offset_y(head);
        let mut p = Panel {
            scene,
            bounds: Rect(0., 0., w, h),
            canvas,
            theme: t,
            pointer: self.pointer(),
            width,
            height,
        };
        match i {
            4 => p.calendar(self.model),
            5 => p.media(self.model),
            6 if self.model.sound_open => p.sound(self.model),
            6 => p.tray(self.model, l.tray.as_ref(), &self.config.bar.modules),
            7 => p.burst(self.model, l.gap as f32),
            8 => p.calculator(self.model, l.gap as f32),
            9 => p.time_tools(self.model, l.gap as f32),
            _ => unreachable!(),
        }
        if l.show_close {
            p.button(Rect(w - 49., 7., 40., 40.), Action::Toggle(i), "×", false);
        }
        p.scene
    }
}

#[test]
fn tray_menu_and_slider() {
    let cfg = Config::fixture();
    let mut m = MockProvider::default();
    let scene = |m: &MockProvider| {
        View {
            model: m.snapshot(),
            config: &cfg,
            hover: None,
            pressed: None,
        }
        .preview(6, 396., 296.)
    };
    m.activate(Action::Toggle(6), 0);
    let s = scene(&m);
    assert_eq!(s.hit(198., 250.), Some(Action::Level(50)));
    for i in 0..4 {
        m.activate(Action::Menu(Some(i)), 0);
        let menu = scene(&m);
        assert!(menu.sliders.is_empty());
        for (r, a) in menu
            .hits
            .iter()
            .filter(|(_, a)| matches!(a, Action::Command(_)))
        {
            assert!(r.0 >= 0. && r.0 + r.2 <= 396.);
            assert_eq!(menu.hit(r.0 + r.2 / 2., r.1 + r.3 / 2.), Some(*a));
        }
        m.activate(Action::Command(0), 0);
        assert_eq!(m.snapshot().menu, None);
    }
}

#[test]
fn absent_metadata_has_readable_fallbacks() {
    let config = Config::fixture();
    let mut provider = MockProvider::default();
    provider.activate(Action::Track(-1), 0);
    let scene = View {
        model: provider.snapshot(),
        config: &config,
        hover: None,
        pressed: None,
    }
    .preview(5, 460., 224.);
    for expected in ["Unknown track", "Unknown artist"] {
        assert!(
            scene
                .paint
                .iter()
                .any(|p| matches!(p,Paint::Label(_,s,_,_)|Paint::Flow(_,s,_,_,_) if s==expected))
        );
    }
}
