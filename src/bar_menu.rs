//! Bar hit rectangles and layer-shell margins are both in logical pixels.
#![forbid(unsafe_code)]
use crate::{
    Id,
    config::{Bar, Layout},
    state::Action,
    widgets::Scene,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anchor {
    pub output: Id,
    pub bar_width: i32,
    pub bar_height: i32,
    from_right: bool,
    pub sound_center: Option<f32>,
    pub tray_item: Option<(u64, f32)>,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    pub left: i32,
    pub top: i32,
    pub width: u32,
}
pub fn button(index: usize) -> Option<Action> {
    match index {
        4 => Some(Action::Clock),
        5 => Some(Action::Media),
        6 => Some(Action::Toggle(6)),
        _ => None,
    }
}
pub fn click(action: Action, right: bool, left_opens: bool) -> Option<Action> {
    match action {
        Action::Clock | Action::Media if right != left_opens => {
            Some(Action::Toggle(if action == Action::Clock { 4 } else { 5 }))
        }
        Action::Clock | Action::Media => Some(action),
        _ if !right => Some(action),
        _ => None,
    }
}
impl Anchor {
    pub fn read(
        output: Id,
        index: usize,
        scene: &Scene,
        bar_width: i32,
        bar_height: i32,
    ) -> Option<Self> {
        let target = button(index)?;
        scene.hits.iter().find(|(r, a)| *a == target && r.2 > 0.)?;
        Some(Self {
            output,
            bar_width,
            bar_height,
            from_right: target != Action::Media,
            sound_center: None,
            tray_item: None,
        })
    }
    pub fn read_tray_item(
        output: Id,
        item: u64,
        scene: &Scene,
        bar_width: i32,
        bar_height: i32,
    ) -> Option<Self> {
        let (bounds, _) = scene.hits.iter().find(|(bounds, action)| {
            matches!(action, Action::TrayDedicated(id) | Action::TrayBarItem(id) if *id == item)
                && bounds.2 > 0.
        })?;
        Some(Self {
            output,
            bar_width,
            bar_height,
            from_right: true,
            sound_center: None,
            tray_item: Some((item, bounds.0 + bounds.2 / 2.)),
        })
    }
    pub fn read_sound(output: Id, scene: &Scene, bar_width: i32, bar_height: i32) -> Option<Self> {
        let (bounds, _) = scene
            .hits
            .iter()
            .find(|(bounds, action)| *action == Action::Volume && bounds.2 > 0.)?;
        Some(Self {
            output,
            bar_width,
            bar_height,
            from_right: true,
            tray_item: None,
            sound_center: Some(bounds.0 + bounds.2 / 2.),
        })
    }
    pub fn placement(self, bar: &Bar, menu: &Layout) -> Placement {
        let x_offset = if self.sound_center.is_some() || self.tray_item.is_some() {
            0
        } else {
            menu.x_offset
        };
        self.placement_for(
            bar,
            menu.scale.pixels(menu.width),
            menu.scale.signed(x_offset),
            menu.scale.signed(menu.y_offset),
        )
    }
    pub fn placement_for(self, bar: &Bar, width: u32, x_offset: i32, y_offset: i32) -> Placement {
        let width = width.min(self.bar_width.max(1) as u32);
        let room = (self.bar_width - width as i32).max(0);
        // Use the hit only to confirm the module exists. Text changes must never move a menu.
        let natural = if self.from_right { room } else { 0 };
        let position = self
            .sound_center
            .or(self.tray_item.map(|(_, center)| center))
            .map_or(natural, |center| {
                (center - width as f32 / 2.).round() as i32
            })
            + x_offset;
        let margin = bar.scale.signed(bar.margin);
        let left = margin + position.clamp(0, room);
        // A zero-exclusive-zone overlay already starts below reserved surfaces.
        let top = y_offset
            + if bar.reserve_space {
                0
            } else {
                margin + self.bar_height
            };
        Placement { left, top, width }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{config::Config, layout::Rect, mock::MockProvider, ui::View};

    #[test]
    fn independently_scaled_bar_and_popup_use_logical_anchors() {
        let mut c = Config::fixture();
        c.bar.scale = toml::Value::Float(1.25).try_into().unwrap();
        c.bar.margin = 8;
        c.bar.reserve_space = false;
        let menu = &mut c.views[6].0;
        menu.scale = toml::Value::Float(1.5).try_into().unwrap();
        menu.width = 300;
        menu.y_offset = 6;
        let mut scene = Scene::default();
        scene.hits.push((Rect(300., 0., 40., 38.), Action::Volume));
        scene.apply_scale(c.bar.scale);
        let anchor = Anchor::read_sound(1, &scene, 1000, 48).unwrap();
        assert_eq!(
            anchor.placement(&c.bar, menu),
            Placement {
                left: 185,
                top: 67,
                width: 450
            }
        );
        c.bar.reserve_space = true;
        assert_eq!(anchor.placement(&c.bar, menu).top, 9);
    }

    #[test]
    fn primary_click_opens_each_menu_and_secondary_keeps_quick_actions() {
        for index in 4..=6 {
            let target = button(index).unwrap();
            assert_eq!(click(target, false, true), Some(Action::Toggle(index)));
            assert_eq!(click(target, true, true), (index != 6).then_some(target));
            assert_eq!(click(target, false, false), Some(target));
            assert_eq!(
                click(target, true, false),
                (index != 6).then_some(Action::Toggle(index))
            );
        }
        assert_eq!(click(Action::Workspace(2), true, true), None);
        assert_eq!(
            click(Action::Workspace(2), false, true),
            Some(Action::Workspace(2))
        );
    }
    #[test]
    fn bar_margins_signed_offsets_and_reserved_space() {
        let mut c = Config::fixture();
        let b = &mut c.bar;
        b.margin = 8;
        b.reserve_space = true;
        let l = &mut c.views[4].0;
        l.width = 392;
        l.x_offset = -15;
        l.y_offset = 6;
        let mut s = Scene::default();
        s.hits.push((Rect(500., 4., 80., 30.), Action::Clock));
        let a = Anchor::read(7, 4, &s, 1904, 38).unwrap();
        assert_eq!(
            a.placement(b, l),
            Placement {
                left: 1505,
                top: 6,
                width: 392
            }
        );
        b.reserve_space = false;
        assert_eq!(a.placement(b, l).top, 52);
        l.y_offset = -3;
        assert_eq!(a.placement(b, l).top, 43);
        l.x_offset = 14;
        assert_eq!(a.placement(b, l).left, 1520);
        assert!(Anchor::read(7, 5, &s, 1904, 38).is_none());
    }
    #[test]
    fn offsets_start_at_the_visible_edge() {
        let mut c = Config::fixture();
        let l = &mut c.views[4].0;
        l.width = 392;
        l.x_offset = -12;
        c.bar.margin = 8;
        let a = Anchor {
            output: 1,
            bar_width: 1000,
            bar_height: 38,
            from_right: true,
            sound_center: None,
            tray_item: None,
        };
        assert_eq!(a.placement(&c.bar, l).left, 604);
        l.x_offset = 40;
        assert_eq!(a.placement(&c.bar, l).left, 616);
        let small = Anchor {
            bar_width: 350,
            ..a
        };
        assert_eq!(small.placement(&c.bar, l).width, 350);
        assert_eq!(small.placement(&c.bar, l).left, 8);
    }
    #[test]
    fn direct_menu_centers_below_its_icon_and_clamps_to_output() {
        let mut config = Config::fixture();
        config.bar.margin = 8;
        let layout = &mut config.views[6].0;
        layout.width = 396;
        layout.x_offset = -150;
        let mut scene = Scene::default();
        scene
            .hits
            .push((Rect(500., 4., 32., 30.), Action::TrayDedicated(9)));
        let anchor = Anchor::read_tray_item(1, 9, &scene, 1000, 38).unwrap();
        assert_eq!(anchor.placement(&config.bar, layout).left, 326);
        scene.hits[0].1 = Action::TrayBarItem(9);
        scene.hits[0].0.0 = 970.;
        let anchor = Anchor::read_tray_item(1, 9, &scene, 1000, 38).unwrap();
        assert_eq!(anchor.placement(&config.bar, layout).left, 612);
    }
    #[test]
    fn menu_anchors_ignore_module_position_and_width_on_each_output() {
        let mut c = Config::fixture();
        c.bar.modules.insert(3, crate::config::Module::Tray);
        let m = MockProvider::default();
        for (output, width) in [(22, 1904), (80, 2544)] {
            for index in 4..=6 {
                let target = button(index).unwrap();
                let scene = View {
                    model: m.snapshot(),
                    config: &c,
                    hover: Some(target),
                    pressed: None,
                }
                .bar(width as f32, 38., |s, n, _, _| {
                    s.chars().count() as f32 * n * 0.5
                });
                let a = Anchor::read(output, index, &scene, width, 38).unwrap();
                assert_eq!(a.output, output);
                let mut changed = scene;
                for (rect, action) in &mut changed.hits {
                    if *action == target {
                        rect.0 = 100.;
                        rect.2 = 900.;
                    }
                }
                assert_eq!(Anchor::read(output, index, &changed, width, 38), Some(a));
                assert_eq!(a.from_right, index != 5);
                let p = a.placement(&c.bar, &c.views[index].0);
                assert!(p.left >= c.bar.margin && p.left + p.width as i32 <= width + c.bar.margin);
            }
            c.bar.modules.reverse();
        }
    }
    #[test]
    fn tooltip_offsets_shift_centered_anchor_and_clamp_horizontally() {
        let mut config = Config::fixture();
        config.bar.margin = 8;
        config.bar.reserve_space = true;
        let mut scene = Scene::default();
        scene
            .hits
            .push((Rect(480., 4., 40., 30.), Action::TrayBarItem(9)));
        let anchor = Anchor::read_tray_item(1, 9, &scene, 1000, 38).unwrap();
        let base = anchor.placement_for(&config.bar, 200, 0, 6);
        let shifted = anchor.placement_for(&config.bar, 200, -20, 15);
        assert_eq!(shifted.left, base.left - 20);
        assert_eq!(shifted.top, base.top + 9);
        assert_eq!(anchor.placement_for(&config.bar, 200, -16384, 6).left, 8);
        assert_eq!(anchor.placement_for(&config.bar, 200, 16384, 6).left, 808);
        config.bar.reserve_space = false;
        assert_eq!(anchor.placement_for(&config.bar, 200, 0, -3).top, 43);
    }

    #[test]
    fn only_supported_panels_can_follow_the_bar() {
        let load = |name: &str, x: i32| {
            Config::load(|file| {
                let s = std::fs::read_to_string(format!("tests/defaults/{file}.toml")).unwrap();
                if file == name {
                    Ok(format!(
                        "x_offset = {x}\ny_offset = -4\n{}",
                        s.replace("position = \"window\"", "position = \"bar\"")
                    ))
                } else {
                    Ok(s)
                }
            })
        };
        for name in ["clock", "media", "tray"] {
            assert!(load(name, -14).is_ok())
        }
        assert!(load("clock", 16385).is_err());
        assert!(load("calculator", 0).is_err());
    }
}
