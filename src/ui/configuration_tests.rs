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
fn bar_overrides_leave_the_shared_music_style_intact() {
    let baseline = Config::fixture();
    let local = edited(
        "bar",
        "[style]",
        "[style]\nsize = 21\nfont = 'Noto Sans Mono'\nbackground = '#10203080'\naccent = '#ff0000'\nanimation_ms = 0\nborder = 0",
    ).unwrap();
    assert_eq!(local.theme.size, 21);
    assert_eq!(local.theme.animation_ms, 0);
    assert_eq!(local.theme.accent, [1., 0., 0., 1.]);
    let music = &local.shared_theme;
    assert_eq!(music.size, baseline.shared_theme.size);
    assert_eq!(music.font, baseline.shared_theme.font);
    assert_eq!(music.background, baseline.shared_theme.background);
    assert_eq!(music.accent, baseline.shared_theme.accent);
    assert_eq!(music.border, baseline.shared_theme.border);
    assert_eq!(music.animation_ms, baseline.shared_theme.animation_ms);
    let changed = edited("theme", "animation_ms = 180", "animation_ms = 0").unwrap();
    assert_eq!(changed.shared_theme.animation_ms, 0);
}
#[test]
fn bar_color_sources_follow_the_effective_values() {
    let c = edited(
        "bar",
        "[style]",
        "[style]\naccent = '#123456'\nhover = '#efefef'",
    )
    .unwrap();
    let (text, accent) = c.bar.resolved_colors(&c.theme, false);
    assert_eq!(text.source, "bar.toml · style.accent");
    assert_eq!(accent.source, text.source);
    let (text, accent) = c.bar.resolved_colors(&c.theme, true);
    assert_eq!(text.source, "bar.toml · hover.text");
    assert_eq!(accent.source, "bar.toml · hover.brackets");
    let mut c = c;
    c.bar.hover.text = None;
    c.bar.hover.brackets = None;
    let (text, accent) = c.bar.resolved_colors(&c.theme, true);
    assert_eq!(text.source, "bar.toml · style.hover");
    assert_eq!(accent.source, text.source);
    c.bar.effects.hover_text = Some([1., 0., 0., 1.]);
    let (text, accent) = c.bar.resolved_colors(&c.theme, true);
    assert_eq!(text.source, "bar_effects · hover_text");
    assert_eq!(accent.value, text.value);
    assert_eq!(accent.source, text.source);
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

#[test]
fn wallpaper_awww_settings_are_optional_and_scoped() {
    assert!(Config::fixture().views[1].0.awww.is_none());
    let config = edited(
        "wallpaper",
        "[style]",
        "[awww]\ntransition_type = 'wipe'\ntransition_angle = 90\n[style]",
    )
    .unwrap();
    let settings = config.views[1].0.awww.as_ref().unwrap();
    assert_eq!(settings.transition_type, "wipe");
    assert_eq!(settings.transition_angle, 90.);
    assert_eq!(settings.transition_duration, 2.);
    assert!(
        edited(
            "wallpaper",
            "[style]",
            "[awww]\ntransition_fps = 0\n[style]"
        )
        .is_err()
    );
    assert!(
        edited(
            "media",
            "[style]",
            "[awww]\ntransition_type = 'fade'\n[style]"
        )
        .is_err()
    );
}

#[test]
fn bar_text_y_offset_is_signed_and_optional() {
    assert_eq!(Config::fixture().bar.text_y_offset, 0);
    for offset in [-3, 2] {
        let config = edited(
            "bar",
            "height = 38",
            &format!("height = 38\ntext_y_offset = {offset}"),
        )
        .unwrap();
        assert_eq!(config.bar.text_y_offset, offset);
    }
    assert!(edited("bar", "height = 38", "height = 38\ntext_y_offset = 101").is_err());
}

#[test]
fn screen_off_delay_is_scoped_to_power_config() {
    assert_eq!(Config::fixture().views[3].0.screen_off_delay_ms, None);
    let config = edited("power", "[style]", "screen_off_delay_ms = 4500\n[style]").unwrap();
    assert_eq!(config.views[3].0.screen_off_delay_ms, Some(4500));
    assert!(edited("power", "[style]", "screen_off_delay_ms = 0\n[style]").is_err());
    assert!(edited("media", "[style]", "screen_off_delay_ms = 4500\n[style]").is_err());
}

#[test]
fn tooltip_offsets_are_optional_and_scoped_to_tray() {
    let original = Config::fixture();
    assert_eq!(original.views[6].0.tooltip_x_offset, None);
    assert_eq!(original.views[6].0.tooltip_y_offset, None);
    let config = edited(
        "tray",
        "[style]",
        "tooltip_x_offset = -24\ntooltip_y_offset = 12\n[style]",
    )
    .unwrap();
    assert_eq!(config.views[6].0.tooltip_x_offset, Some(-24));
    assert_eq!(config.views[6].0.tooltip_y_offset, Some(12));
    assert!(edited("tray", "[style]", "tooltip_x_offset = 16385\n[style]").is_err());
    assert!(edited("clock", "[style]", "tooltip_y_offset = 12\n[style]").is_err());
}
