#![forbid(unsafe_code)]
#[cfg(test)]
use crate::mock::MockProvider;
use crate::{
    config::*,
    layout::*,
    state::{Action, Snapshot},
    widgets::*,
};
#[cfg(test)]
use std::fs;
/// Platform IDs are translated once, at the Wayland boundary.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SurfaceKind {
    Lab,
    Bar,
    Preview(usize),
}
impl SurfaceKind {
    pub fn theme(self, c: &Config) -> &Theme {
        match self {
            Self::Bar => &c.theme,
            Self::Lab => &c.views[10].1,
            Self::Preview(i) => &c.views[i].1,
        }
    }
    pub fn build(
        self,
        view: &View<'_>,
        (w, h): (f32, f32),
        measure: impl FnMut(&str, f32, &str, bool) -> f32,
    ) -> Scene {
        match self {
            Self::Bar => view.bar(w, h, measure),
            Self::Lab => view.lab(w, h),
            Self::Preview(i) => view.preview(i, w, h),
        }
    }
    /// Press and hover already dirty the originating surface. Only schedule
    /// additional work for views that display the changed snapshot fields.
    pub fn affected_by(self, action: Action) -> bool {
        use Action::*;
        match action {
            Calc(_) => self == Self::Preview(8),
            Time(_) | Tick => self == Self::Preview(9),
            LabPage(_) | ScrollSamples(_) | SampleChoice(_) | RunMotion | Round | Fade | Reset => {
                self == Self::Lab
            }
            Choose(0, _) => self == Self::Lab,
            Choose(i, _) => self == Self::Preview(i),
            Toggle(3) | Close(3) | Power => matches!(self, Self::Lab | Self::Bar),

            Seek(_) => self == Self::Preview(5),
            Media | Track(_) => matches!(self, Self::Bar | Self::Preview(5)),
            Level(_) => matches!(self, Self::Bar | Self::Preview(6)),
            Month(_) => self == Self::Preview(4),
            Menu(_) | HighlightCommand(_) | Command(_) => self == Self::Preview(6),
            Dismiss(_) | Replay => self == Self::Preview(7),
            Toggle(6) | Close(6) => matches!(self, Self::Bar | Self::Lab),
            Toggle(_) | Close(_) => self == Self::Lab,
            Workspace(_) | Clock => self == Self::Bar,
            Network | Bluetooth | Volume => false,
        }
    }
}
#[derive(Clone, Copy)]
pub struct View<'a> {
    pub config: &'a Config,
    pub model: &'a Snapshot,
    pub hover: Option<Action>,
    pub pressed: Option<Action>,
}
impl View<'_> {
    fn pointer(&self) -> Pointer {
        Pointer {
            hover: self.hover,
            pressed: self.pressed,
        }
    }
}
mod bar;
mod panels;
mod playground;
mod previews;
pub const NAMES: [&str; 10] = [
    "Launcher",
    "Wallpaper picker",
    "Notifications",
    "Power menu",
    "Clock",
    "Media",
    "Tray",
    "Notification burst",
    "Calculator",
    "Timer",
];
#[cfg(test)]
mod tests {
    use super::*;
    fn measure(text: &str, size: f32, _: &str, _: bool) -> f32 {
        text.len() as f32 * size * 0.5
    }
    #[test]
    fn filtered_pointer_and_keyboard_activate_same_original_app() {
        use crate::input::Key;
        let config = Config::fixture();
        let mut model = MockProvider::default();
        model.activate(Action::Toggle(0), 0);
        model.focus_search(true);
        for c in "fire".chars() {
            model.search_key(Key::Text(c), 6);
        }
        model.search_key(Key::Down, 6);
        let scene = View {
            config: &config,
            model: model.snapshot(),
            hover: None,
            pressed: None,
        }
        .preview(0, 460., 400.);
        assert_eq!(scene.hits.len(), 2);
        let Rect(x, y, w, h) = scene.hits[1].0;
        let click = scene.hit(x + w * 0.5, y + h * 0.5);
        assert_eq!(click, Some(Action::Choose(0, 8)));
        assert_eq!(click, model.search_key(Key::Enter, 6));
        model.activate(click.unwrap(), 0);
        assert!(!model.snapshot().open[0]);
    }
    #[test]
    fn updates_are_scoped_to_affected_views() {
        use SurfaceKind::*;
        assert!(Bar.affected_by(Action::Media));
        assert!(!Bar.affected_by(Action::Seek(50)));
        assert!(Preview(5).affected_by(Action::Seek(50)));
        assert!(!Lab.affected_by(Action::Media));
        assert!(!Bar.affected_by(Action::Network));
        assert!(Lab.affected_by(Action::Close(3)));
        assert!(Bar.affected_by(Action::Close(3)));
        assert!(!Bar.affected_by(Action::Close(1)));
        assert!(Preview(1).affected_by(Action::Choose(1, 2)));
        assert!(!Preview(0).affected_by(Action::Choose(1, 2)));
    }
    #[test]
    fn view_reads_alternate_snapshot_without_platform() {
        let mut c = Config::fixture();
        c.views[0].0.icons = Some(Icons {
            enabled: Some(false),
            size: None,
        });
        let mut snapshot = Snapshot::default();
        snapshot.apps.clear();
        snapshot.apps.push(("Éditeur".into(), "Text".into()));
        snapshot.tracks[0].0 = "Custom title";
        let v = View {
            config: &c,
            model: &snapshot,
            hover: None,
            pressed: None,
        };
        let labels = |scene: Scene| {
            scene
                .paint
                .into_iter()
                .filter_map(|p| match p {
                    Paint::Label(_, text, _, _) => Some(text),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        assert!(
            labels(v.bar(1440., 38., measure))
                .iter()
                .any(|s| s == "II  NoMeansNo - Custom title")
        );
        let launcher = v.preview(0, 460., 400.);
        assert_eq!(launcher.hits.len(), 1);
        assert!(labels(launcher).iter().any(|s| s == "É"));
    }
    #[test]
    fn long_track_and_tray_controls() {
        let mut c = Config::fixture();
        let m = Snapshot {
            track: 1,
            ..Snapshot::default()
        };
        let bar = |c: &Config| {
            View {
                config: c,
                model: &m,
                hover: None,
                pressed: None,
            }
            .bar(1440., 38., measure)
        };
        let title = |s: Scene| {
            s.paint
                .into_iter()
                .find_map(|p| match p {
                    Paint::Label(_, s, n, _) if s.starts_with("II") => Some((s, n)),
                    _ => None,
                })
                .unwrap()
        };
        assert_eq!(
            title(bar(&c)).0,
            format!("II  Sample artist - {}", m.tracks[1].0)
        );
        c.bar.max_title_chars = 8;
        assert_eq!(title(bar(&c)).0, "II  Sample artist - The Very…");
        c.bar.widths.insert(Module::Media, 110);
        let (label, size) = title(bar(&c));
        assert!(label.ends_with('…'));
        assert_eq!(size, c.theme.size as f32);
        c.bar.modules = vec![Module::Tray];
        c.bar.tray = Some(TrayStyle {
            icon_size: 16,
            icon_padding: 3,
            gap: 5,
        });
        let scene = bar(&c);
        let icons: Vec<_> = scene
            .paint
            .iter()
            .filter_map(|p| {
                if let Paint::Image(r, ..) = p {
                    Some(r)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(icons[0].2, 16.);
        assert_eq!(icons[1].0 - icons[0].0, 27.);
    }
    #[test]
    fn media_right_edge_survives_pause() {
        for width in [0, 210] {
            let mut c = Config::fixture();
            c.bar.widths.insert(Module::Media, width);
            let mut m = MockProvider::default();
            let scene = |model: &Snapshot| {
                View {
                    config: &c,
                    model,
                    hover: Some(Action::Media),
                    pressed: None,
                }
                .bar(1440., 38., measure)
            };
            let before = scene(m.snapshot());
            let r = before.hits.iter().find(|h| h.1 == Action::Media).unwrap().0;
            let x = r.0 + r.2 - 0.1;
            for playing in [false, true] {
                let current = scene(m.snapshot());
                assert_eq!(current.hit(x, 15.), Some(Action::Media));
                let rect = current
                    .hits
                    .iter()
                    .find(|h| h.1 == Action::Media)
                    .unwrap()
                    .0;
                assert_eq!((r.0, r.2), (rect.0, rect.2));
                m.activate(current.hit(x, 15.).unwrap(), c.theme.animation_ms);
                assert_eq!(m.snapshot().playing, playing);
            }
        }
    }
    #[test]
    fn utility_buttons_return_to_idle_after_click() {
        let config = Config::fixture();
        let mut model = MockProvider::default();
        let draw = |model: &Snapshot, hover, pressed| {
            View {
                config: &config,
                model,
                hover,
                pressed,
            }
            .bar(1440., 38., measure)
        };
        let idle = draw(model.snapshot(), None, None);
        for action in [Action::Network, Action::Bluetooth, Action::Volume] {
            let target = Some(action);
            let hover = draw(model.snapshot(), target, None);
            assert_ne!(hover.paint, idle.paint);
            assert_ne!(draw(model.snapshot(), target, target).paint, hover.paint);
            model.activate(action, config.theme.animation_ms);
            assert_eq!(draw(model.snapshot(), target, None).paint, hover.paint);
            let after = draw(model.snapshot(), None, None);
            assert_eq!(after.paint, idle.paint);
            assert_eq!(after.hits, idle.hits);
        }
    }
    #[test]
    fn hover_width_and_colors() {
        let mut c = Config::fixture();
        c.bar.modules = vec![Module::Network];
        c.bar.widths.insert(Module::Network, 42);
        let m = MockProvider::default();
        let v = View {
            config: &c,
            model: m.snapshot(),
            hover: Some(Action::Network),
            pressed: None,
        };
        let scene = v.bar(1440., 38., measure);
        assert_eq!(scene.hit(51.9, 15.), Some(Action::Network));
        assert_eq!(scene.hit(52., 15.), None);
        assert!(
            matches!(scene.paint[1],Paint::Box(Rect(10.,_,42.,_),bg,..) if Some(bg)==c.bar.hover.background)
        );
        assert!(matches!(scene.paint[2],Paint::Label(_,_,_,fg) if Some(fg)==c.bar.hover.text));
        assert!(
            matches!(scene.paint[3],Paint::StyledLabel(_,_,_,fg,_,true) if Some(fg)==c.bar.hover.brackets)
        );
    }
    #[test]
    fn workspace_expands_once_and_moves_its_neighbor() {
        let mut c = Config::fixture();
        c.bar.modules = vec![Module::Workspaces];
        c.bar.brackets.reserve_space = Some(false);
        c.bar.hover.workspace_size = Some(22);
        c.bar.hover.bold = Some(true);
        let m = MockProvider::default();
        let draw = |hover| {
            View {
                config: &c,
                model: m.snapshot(),
                hover,
                pressed: None,
            }
            .bar(1440., 38., measure)
        };
        let idle = draw(None);
        let hot = draw(Some(Action::Workspace(1)));
        assert!(hot.hits[0].0.2 > idle.hits[0].0.2);
        assert!(hot.hits[1].0.0 > idle.hits[1].0.0);
        assert_eq!(hot.hits[0].0.2, idle.hits[1].0.2);
        assert_eq!(draw(Some(Action::Workspace(2))).hits, idle.hits);
        assert_eq!(
            hot.paint
                .iter()
                .filter(|p| matches!(p, Paint::StyledLabel(_,s,22.,_,_,true) if s=="1" || s=="2"))
                .count(),
            2
        );
        assert_eq!(draw(None).hits, idle.hits);
    }
    #[test]
    fn auto_width_uses_glyphs_without_hidden_padding() {
        let mut c = Config::fixture();
        c.bar.modules = vec![Module::Network];
        let m = MockProvider::default();
        for enabled in [false, true] {
            c.bar.brackets.enabled = Some(enabled);
            let v = View {
                config: &c,
                model: m.snapshot(),
                hover: None,
                pressed: None,
            };
            let scene = v.bar(
                1440.,
                38.,
                |text, _, _, _| if text == "WiFi" { 31. } else { 6. },
            );
            assert_eq!(scene.hits[0].0.2, if enabled { 43. } else { 31. });
        }
    }
    #[test]
    fn reorder_and_hide() {
        let mut c = Config::fixture();
        let model = MockProvider::default();
        c.bar.modules = vec![Module::Power, Module::Space, Module::Volume];
        let v = View {
            config: &c,
            model: model.snapshot(),
            hover: None,
            pressed: None,
        };
        for w in [800., 1366., 1920., 2560.] {
            let scene = v.bar(w, 38., measure);
            assert_eq!(scene.hit(25., 14.), Some(Action::Power));
            assert_eq!(scene.hit(w - 25., 14.), Some(Action::Volume));
            assert_eq!(scene.hit(w / 2., 14.), None);
        }
    }
    #[test]
    fn hidden_close_has_no_label_or_hit_area() {
        let c = Config::fixture();
        let model = MockProvider::default();
        let view = View {
            config: &c,
            model: model.snapshot(),
            hover: None,
            pressed: None,
        };
        for (i, (layout, _)) in c.views.iter().take(8).enumerate() {
            let (w, h) = layout.dimensions();
            let scene = view.preview(i, w as f32, h as f32);
            assert!(!scene.hits.iter().any(|(_, a)| *a == Action::Toggle(i)));
            assert!(
                !scene
                    .paint
                    .iter()
                    .any(|p| matches!(p,Paint::Label(_,s,_,_) if s=="×"))
            );
        }
    }
    #[test]
    fn switches_and_close() {
        let mut c = Config::fixture();
        for (layout, _) in c.views.iter_mut().take(8) {
            layout.show_close = true;
        }
        let mut model = MockProvider::default();
        for (i, (l, _)) in c.views.iter().take(8).enumerate() {
            let (w, h) = l.dimensions();
            let v = View {
                config: &c,
                model: model.snapshot(),
                hover: None,
                pressed: None,
            };
            let lab = v.lab(780., 700.);
            let r = lab
                .hits
                .iter()
                .find(|(_, a)| *a == Action::Toggle(i))
                .unwrap()
                .0;
            let hit = lab.hit(r.0 + r.2 / 2., r.1 + r.3 / 2.);
            assert_eq!(hit, Some(Action::Toggle(i)));
            model.activate(hit.unwrap(), c.theme.animation_ms);
            assert!(model.snapshot().open[i]);
            let v = View {
                config: &c,
                model: model.snapshot(),
                hover: None,
                pressed: None,
            };
            let close = v.preview(i, w as f32, h as f32).hit(w as f32 - 30., 27.);
            assert_eq!(close, hit);
            model.activate(close.unwrap(), c.theme.animation_ms);
            assert!(!model.snapshot().open[i]);
        }
    }
    #[test]
    fn invalid() {
        let theme = include_str!("../tests/defaults/theme.toml");
        let bar = include_str!("../tests/defaults/bar.toml");
        assert!(Config::load(|_| Ok(theme.replace("fabd2f", "oops"))).is_err());
        assert!(
            Config::load(|n| Ok(if n == "theme" {
                theme.into()
            } else {
                bar.replace("media", "power")
            }))
            .is_err()
        );
    }
    #[test]
    fn interaction() {
        let c = Config::fixture();
        let mut m = MockProvider::default();
        let v = View {
            config: &c,
            model: m.snapshot(),
            hover: None,
            pressed: None,
        };
        assert_eq!(v.lab(780., 700.).hit(120., 250.), Some(Action::Round));
        assert_eq!(v.bar(1920., 38., measure).hit(0., 0.), None);
        m.activate(Action::Round, c.theme.animation_ms);
        assert!(m.snapshot().round);
        m.activate(Action::Reset, c.theme.animation_ms);
        assert!(!m.snapshot().round)
    }
}

#[cfg(test)]
mod configuration_tests {
    use super::*;
    fn edited(file: &str, from: &str, to: &str) -> Result<Config, String> {
        Config::load(|name| {
            let input = fs::read_to_string(format!("tests/defaults/{name}.toml")).unwrap();
            Ok(if name == file {
                assert!(input.contains(from));
                input.replace(from, to)
            } else {
                input
            })
        })
    }
    #[test]
    fn validate_dev10() {
        let c = edited(
            "theme",
            "size = 17",
            "size = 17\nradius_top_left = 0\nradius_bottom_right = 22",
        )
        .unwrap();
        assert_eq!(c.views[0].1.corners(), [Some(0), None, Some(22), None]);
        assert!(edited("theme", "size = 17", "size = 17\nradius_bottom_left = 65").is_err());
        assert!(
            edited(
                "bar",
                "modules =",
                "limits = { network = [60, 30] }\nmodules ="
            )
            .is_err()
        );
        assert!(
            edited(
                "bar",
                "modules =",
                "limits = { network = [30, 60] }\nmodules ="
            )
            .is_ok()
        );
    }
    #[test]
    fn inherits_global_and_scopes_overrides() {
        let shared = edited("theme", "size = 17", "size = 19").unwrap();
        assert!(shared.views.iter().all(|(_, t)| t.size == 19));
        let isolated = edited(
            "launcher",
            "[style]",
            "[style]\nsize = 20\nhover = \"#ff0000\"",
        )
        .unwrap();
        assert_eq!(isolated.views[0].1.size, 20);
        assert_eq!(isolated.views[0].1.hot(), [1., 0., 0., 1.]);
        assert_eq!(isolated.views[1].1.size, 17);
        assert_eq!(isolated.theme.size, 17);
    }
    #[test]
    fn gradient_is_optional() {
        let mut c = Config::fixture();
        let model = MockProvider::default();
        let frame = |config: &Config| {
            View {
                config,
                model: model.snapshot(),
                hover: None,
                pressed: None,
            }
            .bar(1440., 38., |_, _, _, _| 10.)
            .paint
            .remove(0)
        };
        assert!(matches!(frame(&c), Paint::GradientFrame(..)));
        c.theme.border_gradient.as_mut().unwrap().enabled = false;
        let solid = frame(&c);
        assert!(matches!(solid,Paint::Box(_,_,_,_,_,edge) if edge==c.theme.accent));
        c.theme.border_gradient = None;
        assert_eq!(frame(&c), solid);
    }
    #[test]
    fn shared_gradient_and_partial_overrides() {
        let c = edited("theme", "angle = 0", "angle = 45").unwrap();
        assert_eq!(c.theme.border_gradient.unwrap().angle, 45);
        assert!(
            c.views
                .iter()
                .all(|(_, t)| t.border_gradient == c.theme.border_gradient)
        );
        let c = edited(
            "notifications",
            "show_art = true",
            "show_art = true\n[border_gradient]\nangle = 90",
        )
        .unwrap();
        let mut expected = c.theme.border_gradient.unwrap();
        expected.angle = 90;
        assert_eq!(c.views[2].1.border_gradient, Some(expected));
        assert_eq!(c.views[1].1.border_gradient, c.theme.border_gradient);
        let c = edited(
            "bar",
            "reserve_space = true",
            "reserve_space = true\n[border_gradient]\nenabled = false",
        )
        .unwrap();
        assert!(!c.theme.border_gradient.unwrap().enabled);
        assert!(c.views[2].1.border_gradient.unwrap().enabled);
    }
    #[test]
    fn rejects_bad_candidates() {
        for (name, from, to) in [
            ("theme", "start = \"#fabd2f\"", "start = \"oops\""),
            ("bar", "network = 0", "network = 4000"),
            ("bar", "size = 19", "size = 0"),
            ("bar", "brackets = \"#fabd2f\"", "brackets = \"bad\""),
            ("wallpaper", "columns = 5", "columns = 0"),
            ("notifications", "top-right", "north"),
            ("power", "[style]", "[style]\naccent = \"#zz1234\""),
            ("launcher", "size = 36", "size = 200"),
            ("launcher", "rows = 6", "rows = 7"),
            ("playground", "gap = 16", "gapp = 16"),
        ] {
            assert!(edited(name, from, to).err().unwrap().contains(name));
        }
    }
    #[test]
    fn grid_and_hit_targets_resize_together() {
        let c = edited("wallpaper", "columns = 5", "columns = 3").unwrap();
        let m = MockProvider::default();
        let v = View {
            config: &c,
            model: m.snapshot(),
            hover: None,
            pressed: None,
        };
        for (w, h) in [(820., 384.), (350., 250.), (1300., 800.)] {
            let scene = v.preview(1, w, h);
            assert_eq!(scene.hits.len(), 9);
            for (r, a) in &scene.hits {
                assert_eq!(scene.hit(r.0 + r.2 / 2., r.1 + r.3 / 2.), Some(*a));
            }
        }
    }
    #[test]
    fn zero_duration_settles_on_click() {
        let c = edited("playground", "[style]", "[style]\nanimation_ms = 0").unwrap();
        let mut m = MockProvider::default();
        m.activate(Action::Round, c.views[10].1.animation_ms);
        assert_eq!(
            m.snapshot().rounding.sample(c.views[10].1.animation_ms).0,
            1.
        );
    }
}
#[cfg(test)]
#[test]
fn baseline_targets() {
    let mut report = String::new();
    let mut c = Config::fixture();
    let model = MockProvider::default();
    for close in [false, true] {
        for (l, _) in &mut c.views {
            l.show_close = close;
            l.title = close;
        }
        let v = View {
            config: &c,
            model: model.snapshot(),
            hover: None,
            pressed: None,
        };
        for (w, h) in [(320., 180.), (780., 560.), (1366., 768.), (2560., 1440.)] {
            let mut scenes = vec![
                v.lab(w, h),
                v.bar(w, 38., |text, size, _, _| {
                    text.chars().count() as f32 * size * 0.5
                }),
            ];
            for i in 0..4 {
                scenes.push(v.preview(i, w, h));
            }
            for (idx, scene) in scenes.into_iter().enumerate() {
                if matches!(idx, 0 | 4 | 5) {
                    continue;
                }
                report.push_str(&format!("{:?}\n", scene.hits));
            }
        }
    }
    // Playground, notification dismissal and power now have new targets.
    let old = include_str!("../tests/dev4c-targets.txt")
        .lines()
        .enumerate()
        .filter(|(i, _)| matches!(i % 6, 1..=3))
        .map(|(_, s)| format!("{s}\n"))
        .collect::<String>();
    assert_eq!(report, old);
}

#[cfg(test)]
mod scenario_tests {
    use super::*;
    fn view<'a>(config: &'a Config, m: &'a MockProvider) -> View<'a> {
        View {
            config,
            model: m.snapshot(),
            hover: None,
            pressed: None,
        }
    }
    #[test]
    fn all_scenarios_have_valid_targets() {
        let config = Config::fixture();
        for name in [
            "normal",
            "empty",
            "long-text",
            "crowded",
            "animation",
            "burst",
            "wallpaper",
        ] {
            let mut m = MockProvider::default();
            let open = m.scenario(name).unwrap();
            for &id in open {
                m.activate(Action::Toggle(id), 0);
            }
            let v = view(&config, &m);
            let mut scenes = vec![
                v.lab(780., 700.),
                v.bar(1440., 38., |s, n, _, _| s.len() as f32 * n * 0.5),
            ];
            for &i in open {
                scenes.push(v.preview(i, 460., 320.));
            }
            for s in scenes {
                for (r, _) in s.hits {
                    assert!(
                        r.2 >= 0. && r.3 >= 0. && r.0.is_finite() && r.1.is_finite(),
                        "{name} {r:?}"
                    );
                }
            }
            if name == "empty" {
                assert!(m.snapshot().deadline().is_none());
                assert_eq!(m.snapshot().apps.len(), 0);
                assert!(!m.snapshot().cards.contains(&true));
            }
        }
        assert!(MockProvider::default().scenario("bad").is_err());
    }
    #[test]
    fn traverse_real_views() {
        let c = Config::fixture();
        let mut m = MockProvider::default();
        let lab = view(&c, &m).lab(780., 700.);
        assert_eq!(lab.traverse(None, false), Some(Action::LabPage(0)));
        let power = view(&c, &m).preview(3, 540., 296.);
        assert_eq!(power.traverse(None, true), Some(Action::Choose(3, 5)));
        let media = view(&c, &m).preview(5, 460., 224.);
        assert_eq!(media.traverse(None, true), Some(Action::Seek(0)));
        m.activate(Action::Toggle(6), 0);
        m.activate(Action::Menu(Some(1)), 0);
        let tray = view(&c, &m).preview(6, 400., 350.);
        assert_eq!(tray.traverse(None, false), Some(Action::Command(0)));
        assert_eq!(tray.traverse(None, true), Some(Action::Command(2)));
    }
    #[test]
    fn samples_scroll_and_disabled_state() {
        let cfg = Config::fixture();
        let mut m = MockProvider::default();
        m.activate(Action::LabPage(1), 0);
        m.activate(Action::ScrollSamples(500), 0);
        let s = view(&cfg, &m).lab(780., 700.);
        assert_eq!(m.snapshot().scroll, 69);
        assert_eq!(s.hit(626., 370.), None);
        assert_eq!(
            s.hits
                .iter()
                .filter(|(_, a)| matches!(a, Action::SampleChoice(_)))
                .count(),
            2
        );
        assert!(
            s.paint
                .iter()
                .any(|p| matches!(p, Paint::Image(_,path,..) if path.ends_with("71.jpg")))
        );
        m.activate(Action::ScrollSamples(-500), 0);
        assert_eq!(m.snapshot().scroll, 0);
    }
    #[test]
    fn replay_and_dismiss_are_bounded() {
        let mut cfg = Config::fixture();
        cfg.views[7].1.animation_ms = 0;
        let mut m = MockProvider::default();
        m.activate(Action::Toggle(7), 0);
        for _ in 0..100 {
            m.activate(Action::Replay, 0);
            for id in [2, 0, 1] {
                m.activate(Action::Dismiss(id), 0);
            }
            let s = view(&cfg, &m).preview(7, 400., 358.);
            assert_eq!(s.hits.len(), 1);
            assert!(!s.animating && m.snapshot().deadline().is_none());
        }
    }
    #[test]
    fn zero_duration_disables_all_lab_motion() {
        let mut cfg = Config::fixture();
        cfg.views[10].1.animation_ms = 0;
        let mut m = MockProvider::default();
        for a in [
            Action::Round,
            Action::Fade,
            Action::Toggle(1),
            Action::LabPage(2),
            Action::RunMotion,
        ] {
            m.activate(a, 0);
            assert!(!view(&cfg, &m).lab(780., 700.).animating);
        }
    }
}
