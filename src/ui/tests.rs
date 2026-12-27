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
fn installed_launcher_matches_sample_geometry_and_uses_single_lines() {
    let config = Config::fixture();
    let mut model = MockProvider::default();
    let draw = |model: &MockProvider| {
        View {
            config: &config,
            model: model.snapshot(),
            hover: None,
            pressed: None,
        }
        .preview(0, 460., 400.)
    };
    let sample = draw(&model);
    let title = "An application with a long name";
    let detail = "A long description that must fit within one row of the launcher";
    model.set_installed_apps(
        vec![(title.into(), detail.into()); 6],
        vec![None; 6],
        None,
        6,
    );
    let installed = draw(&model);
    assert_eq!(installed.hits, sample.hits);
    assert!(installed.paint.iter().any(|paint| matches!(paint,
        Paint::Label(_, text, _, _) if text == "Search apps")));
    assert!(installed.paint.iter().any(|paint| matches!(paint,
        Paint::LeftLabel(_, label, _, _) if label == title)));
    assert!(installed.paint.iter().any(|paint| matches!(paint,
        Paint::Flow(_, label, _, _, false) if label == detail)));
    assert!(!installed.paint.iter().any(|paint| matches!(paint,
        Paint::Flow(_, label, _, _, true) if label == title || label == detail)));
    assert!(!installed.paint.iter().any(|paint| matches!(paint,
        Paint::Label(_, text, _, _) | Paint::Flow(_, text, _, _, _) if text.contains("Ctrl+"))));
    let mut compact_config = Config::fixture();
    compact_config.views[0].0.show_descriptions = Some(false);
    let compact = View {
        config: &compact_config,
        model: model.snapshot(),
        hover: None,
        pressed: None,
    }
    .preview(0, 460., 400.);
    assert_eq!(compact.hits, installed.hits);
    assert!(!compact.paint.iter().any(|paint| matches!(paint,
        Paint::Flow(_, text, _, _, _) if text == detail)));
    let title_bounds = |scene: &Scene| {
        scene
            .paint
            .iter()
            .find_map(|paint| match paint {
                Paint::LeftLabel(rect, text, _, _) if text == title => Some(*rect),
                _ => None,
            })
            .unwrap()
    };
    assert!(title_bounds(&compact).2 > title_bounds(&installed).2);
    compact_config.views[0].0.icon_text_padding = Some(24);
    let padded = View {
        config: &compact_config,
        model: model.snapshot(),
        hover: None,
        pressed: None,
    }
    .preview(0, 460., 400.);
    assert_eq!(padded.hits, compact.hits);
    assert!(title_bounds(&padded).0 > title_bounds(&compact).0);
    assert!(title_bounds(&padded).2 < title_bounds(&compact).2);
    model.launcher_status("No matching window".into());
    let error = draw(&model);
    assert!(error.paint.iter().any(|paint| matches!(paint,
        Paint::Flow(_, text, _, _, false) if text == "No matching window")));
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
        icon_color: Default::default(),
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

#[test]
fn live_media_uses_real_metadata_and_capabilities() {
    let config = Config::fixture();
    let mut model = MockProvider::default();
    model.update_media(crate::media::Reading::default(), 0, true);
    fn view<'a>(config: &'a Config, snapshot: &'a Snapshot) -> View<'a> {
        View {
            config,
            model: snapshot,
            hover: None,
            pressed: None,
        }
    }
    let empty = view(&config, model.snapshot()).preview(5, 460., 224.);
    assert!(empty.hits.is_empty());
    assert!(empty.paint.iter().any(|paint| matches!(
        paint, Paint::Label(_, text, _, _) if text == "No media player"
    )));
    model.update_media(
        crate::media::Reading {
            owner: ":1.42".into(),
            artist: "Real Artist".into(),
            title: "Actual Song".into(),
            playing: true,
            toggle: true,
            next: true,
            previous: false,
            ..Default::default()
        },
        0,
        true,
    );
    let bar = view(&config, model.snapshot()).live_bar(1920., 38., None, measure);
    assert!(bar.paint.iter().any(|paint| matches!(
        paint, Paint::Label(_, text, _, _) if text == "Real Artist - Actual Song"
    )));
    let panel = view(&config, model.snapshot()).preview(5, 460., 224.);
    assert!(panel.paint.iter().any(|paint| matches!(
        paint, Paint::Flow(_, text, ..) if text == "Actual Song"
    )));
    assert!(
        panel
            .hits
            .iter()
            .any(|(_, action)| *action == Action::Media)
    );
    assert!(
        panel
            .hits
            .iter()
            .any(|(_, action)| *action == Action::Track(1))
    );
    assert!(
        !panel
            .hits
            .iter()
            .any(|(_, action)| matches!(action, Action::Track(-1) | Action::Seek(_)))
    );
}

#[test]
fn live_title_animation_is_shared_and_panel_receives_new_track_immediately() {
    let config = Config::fixture();
    let mut model = MockProvider::default();
    let mut reading = crate::media::Reading {
        owner: ":1.42".into(),
        title: "abcdef".into(),
        playing: true,
        toggle: true,
        ..Default::default()
    };
    assert!(model.update_media(reading.clone(), 0, true));
    assert!(model.snapshot().deadline().is_none());
    reading.title = "XYZ".into();
    assert!(model.update_media(reading.clone(), 0, true));
    let render_bars = |model: &MockProvider, expected: &str| {
        for width in [1440., 2560.] {
            let bar = View {
                config: &config,
                model: model.snapshot(),
                hover: None,
                pressed: None,
            }
            .live_bar(width, 38., Some(&[]), measure);
            assert!(bar.paint.iter().any(|paint| matches!(
                paint, Paint::Label(_, text, ..) if text == expected
            )));
        }
    };
    render_bars(&model, "abcdef");
    let panel = View {
        config: &config,
        model: model.snapshot(),
        hover: None,
        pressed: None,
    }
    .preview(5, 460., 224.);
    assert!(panel.paint.iter().any(|paint| matches!(
        paint, Paint::Flow(_, text, ..) if text == "XYZ"
    )));
    let first = model.snapshot().deadline().unwrap();
    assert!(model.advance_media_title(first));
    render_bars(&model, "Xbcdef");
    assert!(!model.update_media(reading.clone(), 0, true));
    assert!(model.advance_media_title(first + std::time::Duration::from_millis(50)));
    render_bars(&model, "XYZ");
    assert!(model.snapshot().deadline().is_none());
    reading.title = "Another song".into();
    assert!(model.update_media(reading.clone(), 0, true));
    assert!(model.snapshot().deadline().is_some());
    reading.playing = false;
    assert!(model.update_media(reading, 0, true));
    render_bars(&model, "Another song");
    assert!(model.snapshot().deadline().is_none());
    assert!(model.update_media(crate::media::Reading::default(), 0, true));
    for width in [1440., 2560.] {
        let bar = View {
            config: &config,
            model: model.snapshot(),
            hover: None,
            pressed: None,
        }
        .live_bar(width, 38., Some(&[]), measure);
        assert!(!bar.hits.iter().any(|(_, action)| *action == Action::Media));
        assert!(!bar.paint.iter().any(|paint| matches!(
            paint, Paint::Label(_, text, ..) | Paint::StyledLabel(_, text, ..)
                if text == "No media" || text == "Paused" || text == "Another song"
        )));
    }
    assert!(model.snapshot().deadline().is_none());
}

#[test]
fn notification_replacement_animates_visible_text_and_updates_actions_immediately() {
    use crate::notifications::Notice;
    use std::time::{Duration, Instant};

    let config = Config::fixture();
    let mut model = MockProvider::default();
    let start = Instant::now();
    let notice = |generation, body: &str, summary: &str| Notice {
        id: generation as u32,
        generation,
        app_name: "Fixture".into(),
        summary: summary.into(),
        body: body.into(),
        icon: None,
        actions: vec![("default".into(), "Open".into())],
        resident: false,
    };
    let check = |model: &MockProvider, generation, expected: &[&str]| {
        let scene = View {
            config: &config,
            model: model.snapshot(),
            hover: None,
            pressed: None,
        }
        .preview(2, 356., 118.);
        let text: Vec<_> = scene
            .paint
            .iter()
            .filter_map(|paint| match paint {
                Paint::Flow(_, value, ..) => Some(value.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(text, expected);
        assert!(
            scene
                .hits
                .iter()
                .any(|(_, action)| *action == Action::NotificationInvoke(generation, 0))
        );
    };
    model.update_notification(Some(notice(1, "abcdef", "123456")), true, start);
    check(&model, 1, &["abcdef", "123456"]);
    assert!(model.snapshot().deadline().is_none());

    model.update_notification(Some(notice(2, "XYZ", "ABC")), true, start);
    check(&model, 2, &["abcdef", "123456"]);
    let step = start + Duration::from_millis(20);
    assert!(model.advance_notification_text(step));
    check(&model, 2, &["XYcdef", "AB3456"]);

    model.update_notification(Some(notice(3, "", "月é")), true, step);
    assert!(model.advance_notification_text(step + Duration::from_millis(10)));
    check(&model, 3, &["月Ycdef", "B3456"]);
    assert!(model.advance_notification_text(step + Duration::from_millis(60)));
    check(&model, 3, &["月é"]);
    assert!(model.snapshot().deadline().is_none());

    model.update_notification(Some(notice(4, "New body", "New summary")), true, step);
    assert!(model.snapshot().deadline().is_some());
    model.settle_notification_text();
    check(&model, 4, &["New body", "New summary"]);
    assert!(model.snapshot().deadline().is_none());
    model.update_notification(Some(notice(5, "Another", "Next")), true, step);
    model.update_notification(None, true, step);
    assert!(model.snapshot().deadline().is_none());
    assert!(!model.snapshot().open[2]);
    model.update_notification(Some(notice(6, "Fresh", "Card")), true, step);
    check(&model, 6, &["Fresh", "Card"]);
    assert!(model.snapshot().deadline().is_none());

    let mut music = notice(7, "Song title", "Artist name");
    music.app_name = "Shell Lab Music".into();
    music.icon = Some(crate::notifications::Icon::File(
        "assets/wallpapers/02.jpg".into(),
    ));
    model.update_notification(Some(music), false, step);
    let scene = View {
        config: &config,
        model: model.snapshot(),
        hover: None,
        pressed: None,
    }
    .preview(2, 356., 118.);
    let rows: Vec<_> = scene
        .paint
        .iter()
        .filter_map(|paint| match paint {
            Paint::Flow(bounds, text, size, color, wrap) => {
                Some((*bounds, text.as_str(), *size, *color, *wrap))
            }
            _ => None,
        })
        .collect();
    assert_eq!(rows.len(), 2);
    assert_eq!((rows[0].1, rows[1].1), ("Song title", "Artist name"));
    assert_eq!(
        (rows[0].2, rows[0].3, rows[0].4),
        (rows[1].2, rows[1].3, rows[1].4)
    );
    assert!(!rows[0].4 && rows[0].0.1 < rows[1].0.1);
    assert!(scene.paint.iter().any(|paint| matches!(
        paint, Paint::NotificationIcon(_, _, crate::notifications::Icon::File(path), _)
            if path == "assets/wallpapers/02.jpg"
    )));
}

#[test]
fn tray_color_modes_are_configurable_and_keep_hit_geometry() {
    use crate::config::TrayIconColor;
    let mut config = Config::fixture();
    config.bar.modules = vec![Module::Tray];
    let model = MockProvider::default();
    let draw = |config: &Config| {
        View {
            config,
            model: model.snapshot(),
            hover: None,
            pressed: None,
        }
        .bar(400., 38., measure)
    };
    let mut style: TrayStyle = toml::from_str("icon_size = 20\nicon_padding = 4\ngap = 2").unwrap();
    assert_eq!(style.icon_color, TrayIconColor::Original);
    config.bar.tray = Some(style);
    let baseline = draw(&config);
    assert_eq!(
        baseline
            .paint
            .iter()
            .filter(|p| matches!(p, Paint::Image(..)))
            .count(),
        2
    );
    let geometry: Vec<_> = baseline
        .paint
        .iter()
        .filter_map(|p| match p {
            Paint::Image(r, path, radius, _) => Some((*r, path.clone(), *radius)),
            _ => None,
        })
        .collect();
    for (name, mode, color) in [
        (
            "monochrome",
            TrayIconColor::Monochrome,
            config.theme.foreground,
        ),
        ("accent", TrayIconColor::Accent, config.theme.accent),
    ] {
        style = toml::from_str(&format!(
            "icon_size = 20\nicon_padding = 4\ngap = 2\nicon_color = \"{name}\""
        ))
        .unwrap();
        assert_eq!(style.icon_color, mode);
        config.bar.tray = Some(style);
        let scene = draw(&config);
        assert_eq!(scene.hits, baseline.hits);
        let tinted: Vec<_> = scene
            .paint
            .iter()
            .filter_map(|p| match p {
                Paint::TintedImage(r, path, radius, tint, bg) => {
                    assert_eq!(*tint, color);
                    assert_eq!(*bg, config.theme.background);
                    Some((*r, path.clone(), *radius))
                }
                _ => None,
            })
            .collect();
        assert_eq!(tinted, geometry);
    }
    assert!(toml::from_str::<TrayStyle>("icon_size = 20\nicon_color = \"invalid\"").is_err());
}

#[test]
fn tray_overlay_draws_in_icon_corner_without_changing_hit_target() {
    use crate::{
        images::Source,
        tray::{Item, Snapshot as TraySnapshot},
    };
    let mut config = Config::fixture();
    config.bar.modules = vec![Module::Tray];
    config.bar.tray = Some(toml::from_str("icon_size = 20\nicon_color = 'monochrome'").unwrap());
    let mut model = MockProvider::default();
    let item = Item {
        id: 81,
        app_id: "fixture".into(),
        title: "Fixture".into(),
        icon: Some(Source::File("assets/icons/Mail.svg".into())),
        overlay: Some(Source::File("assets/icons/Timer.svg".into())),
        tooltip: None,
        icon_revision: 1,
        attention: false,
        passive: false,
    };
    model.update_tray(
        TraySnapshot {
            items: vec![item.clone()],
            ..Default::default()
        },
        &config.bar.modules,
    );
    let draw = |model: &MockProvider| {
        View {
            config: &config,
            model: model.snapshot(),
            hover: None,
            pressed: None,
        }
        .live_bar(400., 38., None, measure)
    };
    let with_overlay = draw(&model);
    let icons: Vec<_> = with_overlay
        .paint
        .iter()
        .filter_map(|paint| match paint {
            Paint::TraySource(bounds, key, _, _, tint) => Some((*bounds, key, *tint)),
            _ => None,
        })
        .collect();
    assert_eq!(icons.len(), 2);
    assert!(icons[1].1.starts_with("tray-overlay:"));
    assert_eq!(icons[0].2, icons[1].2);
    let (base, badge) = (icons[0].0, icons[1].0);
    assert!((base.0 + base.2 - badge.0 - badge.2).abs() < 0.01);
    assert!((base.1 + base.3 - badge.1 - badge.3).abs() < 0.01);
    assert!((badge.2 - base.2 * 0.55).abs() < 0.01);
    model.update_tray(
        TraySnapshot {
            items: vec![Item {
                overlay: None,
                ..item
            }],
            ..Default::default()
        },
        &config.bar.modules,
    );
    assert_eq!(with_overlay.hits, draw(&model).hits);
}

#[test]
fn live_tray_uses_registered_ids_and_native_menu_rows() {
    use crate::{
        images::Source,
        tray::{Item, Menu, MenuRow, Snapshot as TraySnapshot},
    };
    let mut config = Config::fixture();
    config.bar.modules = vec![Module::Space, Module::Tray];
    config.bar.brackets.reserve_space = Some(false);
    config.bar.hover.utility_size = Some(24);
    config.bar.tray = Some(toml::from_str("icon_size = 20\nicon_color = 'accent'").unwrap());
    let mut model = MockProvider::default();
    let item = |id, passive| Item {
        id,
        app_id: format!("item-{id}"),
        title: format!("Item {id}"),
        icon: Some(Source::File("assets/icons/Mail.svg".into())),
        overlay: None,
        tooltip: None,
        icon_revision: 1,
        attention: false,
        passive,
    };
    let items = vec![
        item(31, false),
        item(32, true),
        item(33, false),
        item(34, false),
        item(35, false),
    ];
    model.update_tray(
        TraySnapshot {
            items: items.clone(),
            menu: None,
            ..Default::default()
        },
        &config.bar.modules,
    );
    let view = View {
        config: &config,
        model: model.snapshot(),
        hover: Some(Action::TrayBarItem(31)),
        pressed: None,
    };
    let bar = view.live_bar(500., 38., None, measure);
    let visible: Vec<_> = bar
        .hits
        .iter()
        .filter_map(|(bounds, action)| {
            if let Action::TrayBarItem(id) = action {
                Some((*bounds, *id))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(
        visible.iter().map(|(_, id)| *id).collect::<Vec<_>>(),
        vec![31, 33, 34, 35]
    );
    for (bounds, id) in &visible {
        assert_eq!(
            bar.hit(bounds.0 + bounds.2 / 2., bounds.1 + bounds.3 / 2.),
            Some(Action::TrayBarItem(*id))
        );
        assert!(crate::bar_menu::Anchor::read_tray_item(1, *id, &bar, 500, 38).is_some());
    }
    assert!(
        !bar.hits
            .iter()
            .any(|(_, action)| *action == Action::Toggle(6))
    );
    let idle = View {
        hover: None,
        ..view
    }
    .live_bar(500., 38., None, measure);
    let hovered = visible[0].0;
    let idle_bounds = idle.hits[0].0;
    assert_eq!(idle_bounds.2, 20.);
    assert!(hovered.2 > idle_bounds.2);
    assert_eq!(
        bar.hit(idle_bounds.0 + 10., idle_bounds.1 + 15.),
        view.hover
    );
    assert_eq!(bar.hits[1..], idle.hits[1..]);
    for (scene, size) in [(&idle, 20.), (&bar, 24.)] {
        assert!(scene.paint.iter().any(|paint| matches!(paint,
            Paint::TraySource(r, key, ..) if key == "tray:31:1" && r.2 == size && r.3 == size)));
    }
    let colors = |scene: &Scene| {
        scene
            .paint
            .iter()
            .filter_map(|paint| match paint {
                Paint::TraySource(_, _, _, _, Some((color, _))) => Some(*color),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(colors(&idle), vec![config.theme.accent; 4]);
    let (text, accent) = config.bar.resolved_colors(&config.theme, true);
    let (text, accent) = (text.value, accent.value);
    assert_eq!(
        colors(&bar),
        vec![
            text,
            config.theme.accent,
            config.theme.accent,
            config.theme.accent
        ]
    );
    for mark in ["[", "]"] {
        assert!(bar.paint.iter().any(|paint| matches!(paint,
            Paint::StyledLabel(r, glyph, _, color, ..)
                if glyph == mark && *color == accent && r.0 >= hovered.0 && r.0 + r.2 <= hovered.0 + hovered.2)));
    }
    let pressed = View {
        pressed: view.hover,
        ..view
    }
    .live_bar(500., 38., None, measure);
    assert_eq!(pressed.hits, bar.hits);
    assert_ne!(pressed.paint, bar.paint);
    for (bounds, id) in &visible {
        let anchor =
            |scene| crate::bar_menu::Anchor::read_tray_item(1, *id, scene, 500, 38).unwrap();
        assert_eq!(anchor(&bar), anchor(&pressed));
        assert_eq!(
            anchor(&pressed).tray_item,
            Some((*id, bounds.0 + bounds.2 / 2.))
        );
    }
    // Hovering the last item pushes the earlier ones left in a right-aligned tray.
    let last = View {
        hover: Some(Action::TrayBarItem(35)),
        ..view
    }
    .live_bar(500., 38., None, measure);
    assert!(last.hits[0].0.0 < idle_bounds.0);
    assert_eq!(last.hits[0].0.2, idle_bounds.2);
    assert_eq!(
        last.hit(idle.hits[3].0.0 + 10., idle_bounds.1 + 15.),
        Some(Action::TrayBarItem(35))
    );
    let mut no_fill = Config::fixture();
    no_fill.bar.modules = vec![Module::Tray];
    no_fill.bar.effects.hover_background = Some([0.; 4]);
    no_fill.bar.effects.hover = Effect::Round;
    let draw = |config: &Config| View { config, ..view }.live_bar(500., 38., None, measure);
    let round = draw(&no_fill);
    assert!(
        !round
            .paint
            .iter()
            .any(|p| matches!(p, Paint::Box(Rect(_, 4., _, _), ..)))
    );
    assert!(
        round
            .paint
            .iter()
            .any(|p| matches!(p, Paint::StyledLabel(_, mark, ..) if mark == "("))
    );
    no_fill.bar.effects.hover = Effect::Underline;
    let underlined = draw(&no_fill);
    assert!(
        underlined
            .paint
            .iter()
            .any(|p| matches!(p, Paint::Box(Rect(_, 32., _, 2.), color, ..) if *color == accent))
    );
    no_fill.bar.effects.hover = Effect::TextOnly;
    let text_only = draw(&no_fill);
    assert_eq!(colors(&text_only)[0], text);
    assert!(!text_only.paint.iter().any(|p| matches!(
        p,
        Paint::StyledLabel(..) | Paint::Box(Rect(_, 4., _, _), ..)
    )));
    let panel = view.preview(6, 396., 296.);
    assert!(
        panel
            .hits
            .iter()
            .any(|(_, action)| *action == Action::TrayActivate(31))
    );
    assert!(
        !panel
            .hits
            .iter()
            .any(|(_, action)| *action == Action::TrayActivate(32))
    );
    model.activate(Action::Toggle(6), 0);
    let request = model.open_tray_item(31);
    model.update_tray(
        TraySnapshot {
            items,
            menu: Some(Menu {
                item: 31,
                generation: 8,
                nested: false,
                rows: vec![
                    MenuRow {
                        id: 5,
                        label: "Open actual app".into(),
                        enabled: true,
                        separator: false,
                        submenu: false,
                        toggle: None,
                    },
                    MenuRow {
                        id: 6,
                        label: "Disabled".into(),
                        enabled: false,
                        separator: false,
                        submenu: false,
                        toggle: None,
                    },
                ],
            }),
            context_ack: Some(request),
        },
        &config.bar.modules,
    );
    assert!(model.snapshot().open[6]);
    let panel = View {
        config: &config,
        model: model.snapshot(),
        hover: None,
        pressed: None,
    }
    .preview(6, 396., 296.);
    assert!(
        panel
            .hits
            .iter()
            .any(|(_, action)| *action == Action::TrayMenuRow(8, 5))
    );
    assert!(
        !panel
            .hits
            .iter()
            .any(|(_, action)| *action == Action::TrayMenuRow(8, 6))
    );
    assert!(
        !panel
            .hits
            .iter()
            .any(|(_, action)| matches!(action, Action::Command(_)))
    );
    let items = model.snapshot().live_tray.as_ref().unwrap().items.clone();
    model.update_tray(
        TraySnapshot {
            items,
            context_ack: Some(request),
            menu: None,
        },
        &config.bar.modules,
    );
    assert!(!model.snapshot().open[6]);
}

#[test]
fn live_timer_status_survives_closing_its_window() {
    use crate::tools::Tool;
    let mut config = Config::fixture();
    config.bar.modules = vec![Module::Timer];
    let mut model = MockProvider::default();
    let draw = |model: &MockProvider| {
        View {
            config: &config,
            model: model.snapshot(),
            hover: None,
            pressed: None,
        }
        .live_bar(800., 38., None, measure)
    };
    assert!(draw(&model).hits.is_empty());
    for action in [
        Action::Toggle(9),
        Action::Time(Tool::Run),
        Action::Time(Tool::Page(1)),
        Action::Time(Tool::Watch),
        Action::Time(Tool::Page(2)),
        Action::Time(Tool::Arm),
        Action::Close(9),
    ] {
        model.activate(action, 0);
    }
    let scene = draw(&model);
    assert!(!model.snapshot().open[9]);
    assert!(scene.paint.iter().any(|paint| match paint {
        Paint::Label(_, text, _, _) | Paint::StyledLabel(_, text, _, _, _, _) => {
            text.contains("Timer ") && text.contains("SW ") && text.contains("Alarm ")
        }
        _ => false,
    }));
    let (bounds, action) = scene
        .hits
        .iter()
        .find(|(_, action)| *action == Action::Toggle(9))
        .unwrap();
    assert_eq!(
        scene.hit(bounds.0 + bounds.2 / 2., bounds.1 + bounds.3 / 2.),
        Some(*action)
    );
    model.activate(*action, 0);
    assert!(model.snapshot().open[9]);
    assert!(model.snapshot().timer.end.is_some());
    assert!(model.snapshot().timer.watch.is_some());
    assert!(model.snapshot().timer.alarm_at.is_some());
}

#[test]
fn volume_status_image_matches_dedicated_tray_alignment() {
    use crate::{
        images::Source,
        tray::{Item, Snapshot as TraySnapshot},
    };
    let mut config = Config::fixture();
    config.bar.utility_glyphs = false;
    config.theme.size = 20;
    config.bar.modules = vec![Module::Network, Module::Bluetooth, Module::Volume];
    config.bar.tray = Some(toml::from_str("icon_size = 20\nicon_color = 'monochrome'").unwrap());
    let mut model = MockProvider::default();
    model.set_volume_icons(crate::audio::VolumeIcons::fixture("assets/icons/Audio.svg"));
    model.update_tray(
        TraySnapshot {
            items: [(11, "nm-applet"), (12, "blueman")]
                .map(|(id, app_id)| Item {
                    id,
                    app_id: app_id.into(),
                    title: app_id.into(),
                    icon: Some(Source::File("assets/icons/Mail.svg".into())),
                    overlay: None,
                    tooltip: None,
                    icon_revision: 1,
                    attention: false,
                    passive: false,
                })
                .into(),
            ..Default::default()
        },
        &config.bar.modules,
    );
    config.bar.utility_glyphs = true;
    let scene = View {
        config: &config,
        model: model.snapshot(),
        hover: None,
        pressed: None,
    }
    .live_bar(400., 38., None, measure);
    for (glyph, action) in [
        ("\u{f1eb}", Action::TrayDedicated(11)),
        ("\u{f00af}", Action::TrayDedicated(12)),
        ("\u{f028}", Action::Volume),
    ] {
        assert!(scene.paint.iter().any(|paint| matches!(paint,
            Paint::StyledLabel(_, text, _, _, font, _) if text == glyph && font == "JetBrainsMono Nerd Font Propo"
        )));
        assert!(scene.hits.iter().any(|(_, hit)| *hit == action));
    }
    assert!(
        !scene
            .paint
            .iter()
            .any(|paint| matches!(paint, Paint::TraySource(..) | Paint::TintedImage(..)))
    );
    config.bar.utility_glyphs = false;
    for offset in [-2, 2] {
        config.bar.text_y_offset = offset;
        let scene = View {
            config: &config,
            model: model.snapshot(),
            hover: None,
            pressed: None,
        }
        .live_bar(400., 38., None, measure);
        let icons: Vec<_> = scene
            .paint
            .iter()
            .filter_map(|paint| match paint {
                Paint::TraySource(bounds, _, _, _, tint) => {
                    assert_eq!(
                        *tint,
                        Some((config.theme.foreground, config.theme.background))
                    );
                    Some(bounds)
                }
                Paint::TintedImage(bounds, _, _, color, background) => {
                    assert_eq!(
                        (*color, *background),
                        (config.theme.foreground, config.theme.background)
                    );
                    Some(bounds)
                }
                _ => None,
            })
            .collect();
        assert_eq!(icons.len(), 3);
        for bounds in icons {
            assert_eq!((bounds.1, bounds.2, bounds.3), (9., 20., 20.));
        }
        assert!(
            scene
                .hits
                .iter()
                .any(|(_, action)| *action == Action::Volume)
        );
    }
}

#[test]
fn dedicated_network_and_bluetooth_items_are_routed_without_duplicates() {
    use crate::tray::{Item, Menu, Snapshot as TraySnapshot};
    let mut config = Config::fixture();
    config.bar.modules = vec![
        Module::Tray,
        Module::Network,
        Module::Bluetooth,
        Module::Volume,
    ];
    let make = |id, app_id: &str| Item {
        id,
        app_id: app_id.into(),
        title: app_id.into(),
        icon: None,
        overlay: None,
        tooltip: None,
        icon_revision: 1,
        attention: false,
        passive: false,
    };
    let items = vec![
        make(11, "nm-applet"),
        make(12, "blueman"),
        make(13, "discord"),
    ];
    let mut model = MockProvider::default();
    model.update_tray(
        TraySnapshot {
            items: items.clone(),
            ..Default::default()
        },
        &config.bar.modules,
    );
    let view = View {
        config: &config,
        model: model.snapshot(),
        hover: None,
        pressed: None,
    };
    let scene = view.live_bar(600., 38., None, measure);
    let actions: Vec<_> = scene.hits.iter().map(|(_, action)| *action).collect();
    assert!(
        actions.contains(&Action::TrayDedicated(11))
            && actions.contains(&Action::TrayDedicated(12))
    );
    assert!(actions.contains(&Action::TrayBarItem(13)));
    assert!(
        !actions.contains(&Action::TrayBarItem(11)) && !actions.contains(&Action::TrayBarItem(12))
    );
    assert!(actions.contains(&Action::Volume));
    assert!(!actions.contains(&Action::Network) && !actions.contains(&Action::Bluetooth));
    let panel = view.preview(6, 396., 296.);
    assert!(
        panel
            .hits
            .iter()
            .any(|(_, action)| *action == Action::TrayActivate(13))
    );
    assert!(
        !panel
            .hits
            .iter()
            .any(|(_, action)| matches!(action, Action::TrayActivate(11 | 12)))
    );

    model.activate(Action::Toggle(6), 0);
    let request = model.open_tray_item(11);
    let menu = Menu {
        item: 11,
        generation: 4,
        nested: false,
        rows: vec![],
    };
    model.update_tray(
        TraySnapshot {
            items: items.clone(),
            menu: Some(menu),
            context_ack: Some(request),
        },
        &config.bar.modules,
    );
    assert!(model.snapshot().open[6]);
    model.update_tray(
        TraySnapshot {
            items: items.clone(),
            context_ack: Some(request),
            ..Default::default()
        },
        &config.bar.modules,
    );
    assert!(!model.snapshot().open[6]);
    config
        .bar
        .modules
        .retain(|module| *module != Module::Bluetooth);
    let scene = View {
        config: &config,
        model: model.snapshot(),
        hover: None,
        pressed: None,
    }
    .live_bar(600., 38., None, measure);
    assert!(
        scene
            .hits
            .iter()
            .any(|(_, action)| *action == Action::TrayBarItem(12))
    );
    model.update_tray(
        TraySnapshot {
            items: vec![make(13, "discord")],
            ..Default::default()
        },
        &config.bar.modules,
    );
    let scene = View {
        config: &config,
        model: model.snapshot(),
        hover: None,
        pressed: None,
    }
    .live_bar(600., 38., None, measure);
    assert!(
        scene
            .hits
            .iter()
            .any(|(_, action)| *action == Action::Network)
    );
}

#[test]
fn real_media_panel_draws_cover_duration_position_and_seek_capability() {
    use crate::media::{Position, Reading};
    let config = Config::fixture();
    let mut model = MockProvider::default();
    let mut reading = Reading {
        owner: ":1.42".into(),
        track_id: Some("/track/1".into()),
        title: "Local song".into(),
        artist: "Actual artist".into(),
        rate_milli: 1000,
        length_us: Some(180_000_000),
        position: Some(Position {
            micros: 90_000_000,
            sampled_at: std::time::Instant::now(),
        }),
        artwork: Some("assets/wallpapers/02.jpg".into()),
        can_seek: true,
        ..Default::default()
    };
    model.update_media(reading.clone(), 0, false);
    let draw = |model: &MockProvider, pressed| {
        View {
            config: &config,
            model: model.snapshot(),
            hover: pressed,
            pressed,
        }
        .preview(5, 460., 224.)
    };
    let panel = draw(&model, None);
    assert!(panel.paint.iter().any(
        |paint| matches!(paint, Paint::Artwork { path, .. } if path == "assets/wallpapers/02.jpg")
    ));
    let metadata: Vec<_> = panel
        .paint
        .iter()
        .filter_map(|paint| match paint {
            Paint::Flow(bounds, text, size, color, wrap)
                if text == "Local song" || text == "Actual artist" =>
            {
                Some((*bounds, text.as_str(), *size, *color, *wrap))
            }
            _ => None,
        })
        .collect();
    assert_eq!(metadata.len(), 2);
    assert_eq!(
        (metadata[0].1, metadata[1].1),
        ("Local song", "Actual artist")
    );
    assert_eq!(
        (metadata[0].2, metadata[0].3, metadata[0].4),
        (metadata[1].2, metadata[1].3, metadata[1].4)
    );
    assert!(!metadata[0].4 && metadata[0].0.1 < metadata[1].0.1);
    for text in ["1:30", "3:00"] {
        assert!(
            panel
                .paint
                .iter()
                .any(|p| matches!(p, Paint::Label(_, label, ..) if label == text))
        );
    }
    let (visible, _, _, _) = panel.sliders[0];
    assert!(matches!(
        panel.hit(visible.0 + visible.2 * 0.5, visible.1 + visible.3 * 0.5),
        Some(Action::Seek(127 | 128))
    ));
    let drag = draw(&model, Some(Action::Seek(255)));
    assert_eq!(
        drag.paint
            .iter()
            .filter(|p| matches!(p, Paint::Label(_, label, ..) if label == "3:00"))
            .count(),
        2
    );
    // The first position read after release can still report the old time.
    model.preview_seek(153);
    reading.position.as_mut().unwrap().sampled_at = std::time::Instant::now();
    model.update_media(reading.clone(), 0, false);
    let released = draw(&model, None);
    assert!(
        released
            .paint
            .iter()
            .any(|p| matches!(p, Paint::Label(_, label, ..) if label == "1:48"))
    );
    assert_eq!(
        model
            .snapshot()
            .live_media
            .as_ref()
            .unwrap()
            .position
            .unwrap()
            .micros,
        90_000_000
    );
    reading.position.as_mut().unwrap().micros = 108_000_000;
    model.update_media(reading.clone(), 0, false);
    assert!(model.snapshot().seek_preview.is_none());
    model.preview_seek(20);
    let deadline = model.snapshot().seek_preview.unwrap().deadline;
    assert_eq!(model.snapshot().deadline(), Some(deadline));
    assert!(model.expire_seek(deadline));
    assert_eq!(model.snapshot().media_position(deadline), Some(108_000_000));
    model.preview_seek(20);
    reading.connection_generation += 1;
    model.update_media(reading.clone(), 0, false);
    assert!(model.snapshot().seek_preview.is_none());
    reading.can_seek = false;
    model.update_media(reading.clone(), 0, false);
    assert!(draw(&model, None).sliders.is_empty());
    reading.artwork = None;
    reading.position = None;
    model.update_media(reading, 0, false);
    let panel = draw(&model, None);
    assert!(panel.sliders.is_empty());
    assert!(
        !panel
            .paint
            .iter()
            .any(|p| matches!(p, Paint::Artwork { .. }))
    );
}

#[test]
fn live_media_font_is_used_for_measurement_ellipsis_and_paint() {
    let mut config = Config::fixture();
    config.bar.modules = vec![Module::Media];
    config.bar.media_font = Some("Noto Sans Mono".into());
    config.bar.media_font_size = Some(18);
    config.bar.widths.insert(Module::Media, 100);
    let mut model = MockProvider::default();
    let mut reading = crate::media::Reading {
        owner: ":1.42".into(),
        artist: "Artist".into(),
        title: "A much longer title".into(),
        playing: true,
        ..Default::default()
    };
    let measure = |text: &str, size: f32, font: &str, _: bool| {
        if matches!(text, "\u{f040a}" | "\u{f03e4}") {
            assert_eq!(font, "JetBrainsMono Nerd Font Propo");
            assert_eq!(size, 18. * 1.15);
            // Give the two icons different widths to verify their shared slot.
            return size * if text == "\u{f040a}" { 0.7 } else { 0.6 };
        }
        if text != "[" && text != "]" {
            assert_eq!(font, "Noto Sans Mono");
            assert_eq!(size, 18.);
        }
        text.chars().count() as f32 * size * 0.6
    };
    let mut first = None;
    for (playing, glyph) in [(true, "\u{f040a}"), (false, "\u{f03e4}")] {
        reading.playing = playing;
        model.update_media(reading.clone(), 0, false);
        let scene = View {
            config: &config,
            model: model.snapshot(),
            hover: None,
            pressed: None,
        }
        .live_bar(400., 38., Some(&[]), measure);
        let title_bounds = scene
            .paint
            .iter()
            .find_map(|p| match p {
                Paint::StyledLabel(bounds, text, 18., _, font, false)
                    if text.ends_with('…') && font == "Noto Sans Mono" =>
                {
                    Some(*bounds)
                }
                _ => None,
            })
            .unwrap();
        let bounds = scene
            .paint
            .iter()
            .find_map(|p| match p {
                Paint::StyledLabel(bounds, text, size, _, font, false)
                    if text == glyph
                        && font == "JetBrainsMono Nerd Font Propo"
                        && *size == 18. * 1.15 =>
                {
                    Some(*bounds)
                }
                _ => None,
            })
            .unwrap();
        assert!(
            (bounds.0
                - title_bounds.0
                - title_bounds.2
                - measure("  ", 18., "Noto Sans Mono", false))
            .abs()
                < 0.01
        );
        assert!((bounds.1 - title_bounds.1 - 2.).abs() < 0.01);
        assert_eq!(scene.hits[0].1, Action::Media);
        if let Some((previous_bounds, previous_hit)) = first {
            assert_eq!(bounds, previous_bounds);
            assert_eq!(scene.hits[0], previous_hit);
        } else {
            first = Some((bounds, scene.hits[0]));
        }
    }
}

#[test]
fn long_native_menu_uses_one_continuous_list() {
    use crate::tray::{Menu, MenuRow, Snapshot as TraySnapshot};
    let config = Config::fixture();
    let mut model = MockProvider::default();
    model.update_tray(
        TraySnapshot {
            menu: Some(Menu {
                item: 1,
                generation: 2,
                nested: false,
                rows: (0..17)
                    .map(|id| MenuRow {
                        id,
                        label: format!("Item {id}"),
                        enabled: true,
                        separator: false,
                        submenu: false,
                        toggle: None,
                    })
                    .collect(),
            }),
            ..Default::default()
        },
        &config.bar.modules,
    );
    let layout = &config.views[6].0;
    let height = crate::tray::menu_content_height(17)
        + layout.padding * 2
        + if layout.title || layout.show_close {
            46
        } else {
            0
        };
    let panel = View {
        model: model.snapshot(),
        config: &config,
        hover: None,
        pressed: None,
    }
    .preview(6, layout.width as f32, height as f32);
    assert_eq!(
        panel
            .hits
            .iter()
            .filter(|(_, a)| matches!(a, Action::TrayMenuRow(2, _)))
            .count(),
        17
    );
    assert!(
        !panel
            .hits
            .iter()
            .any(|(_, a)| matches!(a, Action::TrayPage(_)))
    );
    let capacity = crate::tray::menu_capacity(200, 17);
    assert!(capacity < 17);
    model.page_tray(1, &config.bar.modules, capacity);
    assert_eq!(model.snapshot().tray_menu_scroll, 1);
}

#[test]
fn sound_popup_survives_tray_refresh() {
    let config = Config::fixture();
    let mut model = MockProvider::default();
    model.update_audio(Default::default());
    model.open_sound();
    model.activate(Action::Toggle(6), 0);
    model.update_tray(Default::default(), &config.bar.modules);
    assert!(model.snapshot().sound_open && model.snapshot().open[6]);
    let panel = View {
        model: model.snapshot(),
        config: &config,
        hover: None,
        pressed: None,
    }
    .preview(6, 396., 296.);
    assert!(
        panel
            .hits
            .iter()
            .any(|(_, action)| *action == Action::SoundMixer)
    );
    model.activate(Action::Close(6), 0);
    assert!(!model.snapshot().sound_open);
}

#[test]
fn live_wallpaper_output_targets_and_pending_state() {
    let config = Config::fixture();
    let mut model = MockProvider::default();
    model.set_wallpapers(vec!["assets/wallpapers/00.webp".into()], String::new());
    let state = model.wallpaper_state().unwrap();
    state.outputs = vec!["DP-1".into(), "DP-2".into()];
    let scene = |model: &MockProvider| {
        View {
            model: model.snapshot(),
            config: &config,
            hover: None,
            pressed: None,
        }
        .preview(1, 820., 384.)
    };
    let available = scene(&model);
    assert!(!available.paint.iter().any(|paint| matches!(paint, Paint::Label(_, text, _, _) if text.is_empty() || text.contains("wallpaper"))));
    model.wallpaper_state().unwrap().status = "Cannot apply wallpaper".into();
    assert!(scene(&model).paint.iter().any(
        |paint| matches!(paint, Paint::Label(_, text, _, _) if text == "Cannot apply wallpaper")
    ));
    for action in [
        Action::WallpaperOutput(0),
        Action::WallpaperOutput(1),
        Action::WallpaperOutput(2),
        Action::Choose(1, 0),
    ] {
        assert!(available.hits.iter().any(|(_, target)| *target == action));
    }
    let state = model.wallpaper_state().unwrap();
    state.status.clear();
    state.pending = true;
    assert!(!scene(&model).paint.iter().any(|paint| matches!(paint, Paint::Label(_, text, _, _) if text.is_empty() || text.contains("wallpaper"))));
    assert!(
        !scene(&model)
            .hits
            .iter()
            .any(|(_, action)| matches!(action, Action::Choose(1, _) | Action::WallpaperOutput(_)))
    );
}

#[test]
fn live_power_menu_exposes_only_the_four_agreed_actions() {
    use crate::power::Choice;
    let config = Config::fixture();
    let mut model = MockProvider::default();
    let draw = |model: &MockProvider| {
        View {
            model: model.snapshot(),
            config: &config,
            hover: None,
            pressed: None,
        }
        .preview(3, 540., 296.)
    };
    let demo = draw(&model);
    assert_eq!(
        demo.hits
            .iter()
            .filter(|(_, action)| matches!(action, Action::Choose(3, _)))
            .count(),
        6
    );
    assert!(
        !demo
            .hits
            .iter()
            .any(|(_, action)| matches!(action, Action::LivePower(_)))
    );
    model.enable_live_power();
    let live = draw(&model);
    let choices: Vec<_> = live
        .hits
        .iter()
        .filter_map(|(_, action)| {
            if let Action::LivePower(choice) = action {
                Some(*choice)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(choices, Choice::ALL);
    assert!(
        !live
            .hits
            .iter()
            .any(|(_, action)| matches!(action, Action::Choose(3, _)))
    );
    model.power_state().unwrap().pending = true;
    assert!(
        !draw(&model)
            .hits
            .iter()
            .any(|(_, action)| matches!(action, Action::LivePower(_)))
    );
}
