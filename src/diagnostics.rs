//! Observational overlays only. Diagnostics never schedule a frame.
#![forbid(unsafe_code)]
use crate::{
    layout::Rect,
    state::Action,
    widgets::{Paint, Scene},
};
#[derive(Default, Clone, Copy)]
pub struct DebugOptions {
    pub layout: bool,
    pub input: bool,
    pub render: bool,
}
#[derive(Default)]
pub struct Stats {
    pub frames: u64,
    pub ms: f32,
    pub calls: usize,
    pub glyphs: usize,
    pub textures: usize,
}
impl DebugOptions {
    pub fn annotate(self, s: &mut Scene, size: (f32, f32), hover: Option<Action>, stats: &Stats) {
        let (w, h) = size;
        let outline = |r, c| Paint::Box(r, [0.; 4], [0.; 4], 0., 1., c);
        if self.layout {
            let n = s.paint.len();
            for i in 1..n {
                let r = match &s.paint[i] {
                    Paint::Corners(_) | Paint::PushClip(_) | Paint::PopClip => continue,
                    Paint::Image(r, ..)
                    | Paint::Input(r, ..)
                    | Paint::GradientFrame(r, ..)
                    | Paint::StyledLabel(r, ..)
                    | Paint::Box(r, ..)
                    | Paint::Track(r, ..)
                    | Paint::Label(r, ..) => *r,
                };
                s.paint.push(outline(r, [0.2, 0.85, 1., 0.72]));
            }
        }
        if self.input {
            for &(r, action) in &s.hits {
                s.paint.push(outline(
                    r,
                    if Some(action) == hover {
                        [1., 1., 0.2, 1.]
                    } else {
                        [1., 0.25, 0.6, 1.]
                    },
                ));
            }
            for &(r, _, _, _) in &s.sliders {
                s.paint.push(outline(r, [1., 0.25, 0.6, 1.]));
            }
        }
        if self.render || self.input {
            let mut info = String::new();
            if self.render {
                info = format!(
                    "#{}  {:.2}ms  {} draws  {} glyphs  {} tex",
                    stats.frames, stats.ms, stats.calls, stats.glyphs, stats.textures
                );
            }
            if self.input {
                info.push_str(&format!("  hit {:?}", hover));
            }
            let width = (info.len() as f32 * 7.6 + 14.).min(w);
            let r = Rect((w - width) / 2., (h - 23.).max(0.), width, h.min(22.));
            s.shape(r, [0.025, 0.03, 0.06, 0.94], [0.025, 0.03, 0.06, 0.94], 4.);
            s.label(
                r,
                &info,
                (width / info.len() as f32 * 1.55).min(12.),
                [1.; 4],
            );
        }
    }
}
#[test]
fn overlays_preserve_targets_and_idle() {
    let mut scene = Scene::default();
    scene.hits.push((Rect(0., 0., 100., 80.), Action::Media));
    let hit = scene.hit(50., 70.);
    DebugOptions {
        layout: true,
        input: true,
        render: true,
    }
    .annotate(&mut scene, (100., 80.), hit, &Stats::default());
    assert_eq!(scene.hit(50., 70.), hit);
    assert_eq!(scene.hits.len(), 1);
    assert!(!scene.animating);
}
