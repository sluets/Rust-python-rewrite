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
    let theme = include_str!("../../tests/defaults/theme.toml");
    let bar = include_str!("../../tests/defaults/bar.toml");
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
