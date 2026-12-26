//! Shared scene primitives. The same bounds drive paint and pointer targeting.
#![forbid(unsafe_code)]
use crate::{
    config::{BorderGradient, Color, Theme, TrayIconColor, TrayStyle},
    layout::Rect,
    state::Action,
};
#[cfg_attr(test, derive(Debug, PartialEq))]
pub enum Paint {
    Corners([Option<u32>; 4]),
    PushClip(Rect),
    PopClip,
    // The optional label remains visible while an image is pending or unavailable.
    Image(Rect, String, f32, Option<(String, f32, Color)>),
    TintedImage(Rect, String, f32, Color, Color),
    NotificationIcon(Rect, String, crate::notifications::Icon, f32),
    TraySource(
        Rect,
        String,
        crate::images::Source,
        f32,
        Option<(Color, Color)>,
    ),
    Artwork {
        bounds: Rect,
        path: String,
        key: String,
        radius: f32,
        fallback_size: f32,
        fallback_color: Color,
    },
    Input(Rect, String, usize, f32, Color, Color, bool),
    GradientFrame(Rect, Color, f32, f32, BorderGradient),
    StyledLabel(Rect, String, f32, Color, String, bool),
    Box(Rect, Color, Color, f32, f32, Color),
    Flow(Rect, String, f32, Color, bool),
    Label(Rect, String, f32, Color),
    LeftLabel(Rect, String, f32, Color),
    RightLabel(Rect, String, f32, Color),
}
type Slider = (Rect, Rect, u8, fn(u8) -> Action);
#[derive(Default)]
pub struct Scene {
    pub sliders: Vec<Slider>,
    pub paint: Vec<Paint>,
    pub(crate) hits: Vec<(Rect, Action)>,
    pub animating: bool,
    clips: Vec<(Rect, usize, usize)>,
}
impl Scene {
    /// Convert design coordinates to Wayland logical pixels once, so hit
    /// regions, slider tracks, text and painted geometry use the same zoom.
    pub fn apply_scale(&mut self, scale: crate::config::Scale) {
        let factor = scale.factor();
        if factor == 1. {
            return;
        }
        let rect = |r: &mut Rect| {
            r.0 *= factor;
            r.1 *= factor;
            r.2 *= factor;
            r.3 *= factor;
        };
        for (bounds, _) in &mut self.hits {
            rect(bounds);
        }
        for (visible, track, _, _) in &mut self.sliders {
            rect(visible);
            rect(track);
        }
        for paint in &mut self.paint {
            match paint {
                Paint::Corners(corners) => {
                    for radius in corners.iter_mut().flatten() {
                        *radius = scale.pixels(*radius);
                    }
                }
                Paint::PushClip(bounds) => rect(bounds),
                Paint::PopClip => (),
                Paint::Image(bounds, _, radius, fallback) => {
                    rect(bounds);
                    *radius *= factor;
                    if let Some((_, size, _)) = fallback {
                        *size *= factor;
                    }
                }
                Paint::TintedImage(bounds, _, radius, _, _)
                | Paint::NotificationIcon(bounds, _, _, radius)
                | Paint::TraySource(bounds, _, _, radius, _) => {
                    rect(bounds);
                    *radius *= factor;
                }
                Paint::Artwork {
                    bounds,
                    radius,
                    fallback_size,
                    ..
                } => {
                    rect(bounds);
                    *radius *= factor;
                    *fallback_size *= factor;
                }
                Paint::GradientFrame(bounds, _, radius, border, _)
                | Paint::Box(bounds, _, _, radius, border, _) => {
                    rect(bounds);
                    *radius *= factor;
                    *border *= factor;
                }
                Paint::Input(bounds, _, _, size, _, _, _)
                | Paint::StyledLabel(bounds, _, size, _, _, _)
                | Paint::Flow(bounds, _, size, _, _)
                | Paint::Label(bounds, _, size, _)
                | Paint::LeftLabel(bounds, _, size, _)
                | Paint::RightLabel(bounds, _, size, _) => {
                    rect(bounds);
                    *size *= factor;
                }
            }
        }
    }

    pub fn begin_clip(&mut self, r: Rect) {
        let r = self.clips.last().map_or(r, |c| c.0.intersect(r));
        self.clips.push((r, self.hits.len(), self.sliders.len()));
        self.paint.push(Paint::PushClip(r));
    }
    pub fn end_clip(&mut self) {
        let (clip, start, sliders) = self.clips.pop().expect("balanced viewport");
        for (r, _) in &mut self.hits[start..] {
            *r = r.intersect(clip)
        }
        for (r, _, _, _) in &mut self.sliders[sliders..] {
            *r = r.intersect(clip)
        }
        self.paint.push(Paint::PopClip);
    }
    pub fn hit(&self, x: f32, y: f32) -> Option<Action> {
        for (visible, r, max, action) in &self.sliders {
            if visible.contains(x, y) {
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
    pub fn tray_icon(
        &mut self,
        r: Rect,
        path: String,
        radius: f32,
        theme: &Theme,
        style: Option<&TrayStyle>,
    ) {
        match style.map_or(TrayIconColor::Original, |style| style.icon_color) {
            TrayIconColor::Original => self.paint.push(Paint::Image(r, path, radius, None)),
            mode => {
                let color = if mode == TrayIconColor::Monochrome {
                    theme.foreground
                } else {
                    theme.accent
                };
                self.paint
                    .push(Paint::TintedImage(r, path, radius, color, theme.background));
            }
        }
    }
    pub fn live_tray_icon(
        &mut self,
        bounds: Rect,
        item: &crate::tray::Item,
        radius: f32,
        theme: &Theme,
        style: Option<&TrayStyle>,
        hover_tint: Option<Color>,
    ) {
        let tint = if let Some(color) = hover_tint {
            Some((color, theme.background))
        } else {
            match style.map_or(TrayIconColor::Original, |style| style.icon_color) {
                TrayIconColor::Original => None,
                TrayIconColor::Monochrome => Some((theme.foreground, theme.background)),
                TrayIconColor::Accent => Some((theme.accent, theme.background)),
            }
        };
        if let Some(source) = &item.icon {
            self.paint.push(Paint::TraySource(
                bounds,
                format!("tray:{}:{}", item.id, item.icon_revision),
                source.clone(),
                radius,
                tint,
            ));
        } else {
            let initial = item.title.chars().next().unwrap_or('?').to_string();
            self.label(
                bounds,
                &initial,
                bounds.3 * 0.75,
                hover_tint.unwrap_or(theme.foreground),
            );
        }
        if let Some(overlay) = &item.overlay {
            let size = bounds.2.min(bounds.3) * 0.55;
            self.paint.push(Paint::TraySource(
                Rect(
                    bounds.0 + bounds.2 - size,
                    bounds.1 + bounds.3 - size,
                    size,
                    size,
                ),
                format!("tray-overlay:{}:{}", item.id, item.icon_revision),
                overlay.clone(),
                radius * 0.55,
                tint,
            ));
        }
    }
    pub fn paragraph(&mut self, r: Rect, text: &str, size: f32, color: Color) {
        self.paint
            .push(Paint::Flow(r, text.into(), size, color, true));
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
        Self::frame_at(Rect(0., 0., w, h), t, 1.)
    }

    pub fn frame_at(bounds: Rect, t: &Theme, scale: f32) -> Scene {
        let mut scene = Scene::default();
        if t.corners().iter().any(Option::is_some) {
            scene.paint.push(Paint::Corners(
                t.corners()
                    .map(|v| v.map(|r| (r as f32 * scale).round() as u32)),
            ));
        }
        let radius = t.radius as f32 * scale;
        let border = t.border as f32 * scale;
        scene.paint.push(
            match t.border_gradient.filter(|g| g.enabled && border > 0.) {
                Some(g) => Paint::GradientFrame(bounds, t.background, radius, border, g),
                None => Paint::Box(bounds, t.background, t.background, radius, border, t.accent),
            },
        );
        scene
    }

    pub fn button(&mut self, bounds: Rect, id: Action, pointer: Pointer, selected: bool) -> Button {
        self.control(bounds, id, pointer, selected, true)
    }
    pub fn control(
        &mut self,
        bounds: Rect,
        id: Action,
        pointer: Pointer,
        selected: bool,
        enabled: bool,
    ) -> Button {
        let hot = enabled && pointer.hover == Some(id);
        if enabled {
            self.hits.push((bounds, id));
        }
        Button {
            enabled,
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
    enabled: bool,
    pub bounds: Rect,
    pub hot: bool,
    pub pressed: bool,
    pub selected: bool,
}
impl Button {
    pub fn tint(&self, t: &Theme, idle: Color) -> Color {
        if !self.enabled {
            let mut muted = idle;
            muted[3] *= 0.4;
            muted
        } else if self.hot {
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

// Store action identities across rebuilds, never indices into an old scene.
impl Scene {
    fn targets(&self) -> impl Iterator<Item = (Rect, Action)> + '_ {
        let modal = self
            .hits
            .iter()
            .any(|(_, a)| matches!(a, Action::Command(_)));
        self.hits
            .iter()
            .copied()
            .chain(self.sliders.iter().map(|(r, _, _, action)| (*r, action(0))))
            .filter(move |(r, a)| {
                r.2 > 0.
                    && r.3 > 0.
                    && !matches!(a, Action::Menu(None))
                    && (!modal || matches!(a, Action::Command(_)))
            })
    }
    pub fn traverse(&self, current: Option<Action>, reverse: bool) -> Option<Action> {
        let actions: Vec<_> = self.targets().map(|(_, a)| a).collect();
        let n = actions.len();
        if n == 0 {
            return None;
        }
        let i = actions.iter().position(|a| Some(*a) == current);
        Some(
            actions[match (i, reverse) {
                (None, true) => n - 1,
                (None, false) => 0,
                (Some(j), true) => (j + n - 1) % n,
                (Some(j), false) => (j + 1) % n,
            }],
        )
    }
    pub fn focus_ring(&mut self, target: Action, color: Color) -> bool {
        let bounds = self.targets().find(|(_, a)| *a == target);
        if let Some((r, _)) = bounds {
            self.paint
                .push(Paint::Box(r, [0.; 4], [0.; 4], 5., 2., color));
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nested_clips_restore_and_disable_unreachable_targets() {
        let mut s = Scene::default();
        let full = Rect(0., 0., 100., 100.);
        s.begin_clip(Rect(20., 0., 60., 100.));
        s.begin_clip(Rect(0., 20., 50., 60.));
        s.button(full, Action::Round, Pointer::default(), false);
        s.end_clip();
        s.button(
            Rect(60., 0., 40., 40.),
            Action::Fade,
            Pointer::default(),
            false,
        );
        s.end_clip();
        assert_eq!(s.hit(19., 25.), None);
        assert_eq!(s.hit(20., 25.), Some(Action::Round));
        assert_eq!(s.hit(50., 25.), None);
        assert_eq!(s.hit(70., 10.), Some(Action::Fade));
        assert_eq!(s.hit(80., 10.), None);
        assert_eq!(s.traverse(None, true), Some(Action::Fade));
        assert_eq!(s.traverse(Some(Action::Fade), false), Some(Action::Round));
    }
    #[test]
    fn clipped_slider_keeps_track_coordinates() {
        let mut scene = Scene::default();
        scene.begin_clip(Rect(50., 0., 50., 10.));
        let r = Rect(0., 0., 100., 10.);
        scene.sliders.push((r, r, 100, Action::Level));
        scene.end_clip();
        assert_eq!(scene.hit(49., 5.), None);
        assert_eq!(scene.hit(50., 5.), Some(Action::Level(50)));
    }
    #[test]
    fn disabled_and_modal_navigation() {
        let mut s = Scene::default();
        let r = Rect(0., 0., 30., 30.);
        let p = Pointer {
            hover: Some(Action::Reset),
            pressed: Some(Action::Reset),
        };
        let b = s.control(r, Action::Reset, p, false, false);
        assert!(!b.hot && !b.pressed);
        assert_eq!(s.hit(10., 10.), None);
        assert_eq!(s.traverse(None, false), None);
        s.button(r, Action::Menu(Some(0)), p, false);
        s.button(r, Action::Command(1), p, false);
        assert_eq!(s.traverse(None, false), Some(Action::Command(1)));
        assert!(!s.focus_ring(Action::Reset, [1.; 4]));
        assert!(s.focus_ring(Action::Command(1), [1.; 4]));
    }
}

#[test]
fn scale_preserves_slider_and_button_targets() {
    let scale: crate::config::Scale = toml::Value::Float(1.5).try_into().unwrap();
    let mut scene = Scene::default();
    let bounds = Rect(10., 20., 100., 40.);
    scene.hits.push((bounds, Action::Close(0)));
    scene.label(bounds, "Text", 20., [1.; 4]);
    scene.sliders.push((
        Rect(10., 70., 100., 20.),
        Rect(10., 70., 100., 20.),
        100,
        Action::Level,
    ));
    let initial = scene.hit(60., 80.);
    scene.apply_scale(scale);
    assert_eq!(scene.hit(30., 45.), Some(Action::Close(0)));
    assert_eq!(scene.hit(90., 120.), initial);
    assert_eq!(scene.hits[0].0, Rect(15., 30., 150., 60.));
    assert!(matches!(
        &scene.paint[0],
        Paint::Label(Rect(15., 30., 150., 60.), _, 30., _)
    ));
}
