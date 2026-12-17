//! Shared scene primitives. The same bounds drive paint and pointer targeting.
#![forbid(unsafe_code)]
use crate::{
    config::{BorderGradient, Color, Theme},
    layout::Rect,
    state::Action,
};
#[cfg_attr(test, derive(Debug, PartialEq))]
pub enum Paint {
    // The optional label remains visible while an image is pending or unavailable.
    Image(Rect, String, f32, Option<(String, f32, Color)>),
    Input(Rect, String, usize, f32, Color, Color, bool),
    GradientFrame(Rect, Color, f32, f32, BorderGradient),
    StyledLabel(Rect, &'static str, f32, Color, String, bool),
    Box(Rect, Color, Color, f32, f32, Color),
    Label(Rect, String, f32, Color),
}
type Slider = (Rect, u8, fn(u8) -> Action);
#[derive(Default)]
pub struct Scene {
    pub sliders: Vec<Slider>,
    pub paint: Vec<Paint>,
    pub(crate) hits: Vec<(Rect, Action)>,
    pub animating: bool,
}
impl Scene {
    pub fn hit(&self, x: f32, y: f32) -> Option<Action> {
        for (r, max, action) in &self.sliders {
            if r.contains(x, y) {
                let fraction = ((x - r.0) / r.2 - 0.025) / 0.95;
                return Some(action((fraction.clamp(0., 1.) * *max as f32).round() as u8));
            }
        }
        self.hits
            .iter()
            .rev()
            .find(|h| h.0.contains(x, y))
            .map(|h| h.1)
    }
    pub fn label(&mut self, r: Rect, s: &str, size: f32, c: Color) {
        self.paint.push(Paint::Label(r, s.into(), size, c))
    }
    pub fn shape(&mut self, r: Rect, a: Color, b: Color, radius: f32) {
        self.paint.push(Paint::Box(r, a, b, radius, 0., a))
    }
}
impl Scene {
    pub fn frame(w: f32, h: f32, t: &Theme) -> Scene {
        let mut scene = Scene::default();
        let bounds = Rect(0., 0., w, h);
        let radius = t.radius as f32;
        let border = t.border as f32;
        scene.paint.push(
            match t.border_gradient.filter(|g| g.enabled && border > 0.) {
                Some(g) => Paint::GradientFrame(bounds, t.background, radius, border, g),
                None => Paint::Box(bounds, t.background, t.background, radius, border, t.accent),
            },
        );
        scene
    }

    pub fn button(&mut self, bounds: Rect, id: Action, pointer: Pointer, selected: bool) -> Button {
        let hot = pointer.hover == Some(id);
        self.hits.push((bounds, id));
        Button {
            bounds,
            hot,
            pressed: hot && pointer.pressed == Some(id),
            selected,
        }
    }
}
#[derive(Clone, Copy, Default)]
pub struct Pointer {
    pub hover: Option<Action>,
    pub pressed: Option<Action>,
}
pub struct Button {
    pub bounds: Rect,
    pub hot: bool,
    pub pressed: bool,
    pub selected: bool,
}
impl Button {
    pub fn tint(&self, t: &Theme, idle: Color) -> Color {
        if self.hot {
            t.hot()
        } else if self.selected {
            t.active()
        } else {
            idle
        }
    }
    pub fn panel(&self, s: &mut Scene, t: &Theme, fill: [Color; 2], radius: f32, stroke: f32) {
        s.paint.push(Paint::Box(
            self.bounds,
            fill[0],
            fill[1],
            radius,
            stroke,
            self.tint(t, t.panel),
        ));
    }
}
