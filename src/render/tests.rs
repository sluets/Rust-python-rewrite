use super::*;
use crate::{config::Config, mock::MockProvider, state::Action, ui::View};
fn settle(renderer: &mut Renderer, paint: &[Paint], w: i32, h: i32, font: &str, name: &str) {
    renderer.draw(paint, w, h, 1., font);
    let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while renderer.waiting {
        assert!(std::time::Instant::now() < until, "image timeout: {name}");
        if renderer.collect_images() {
            renderer.draw(paint, w, h, 1., font);
        } else {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }
}
#[test]
#[ignore = "requires Mesa surfaceless EGL"]
fn pixels() {
    let display = egl::Display::new(None).unwrap();
    let mut win = display.offscreen().unwrap();
    win.current(1440, 700).unwrap();
    let mut renderer = Renderer::new(true).unwrap();
    // GL readback begins in the lower left. Verify top-left vs bottom-left,
    // then two intersecting clips at non-integer output scale.
    let mut shape = crate::widgets::Scene::default();
    let white = [1.; 4];
    let area = Rect(0., 0., 32., 32.);
    shape
        .paint
        .push(Paint::Corners([Some(14), Some(0), Some(9), Some(0)]));
    shape.shape(area, white, white, 0.);
    let read = |renderer: &mut Renderer, commands: &[Paint]| {
        renderer.draw(commands, 48, 48, 1.5, "sans");
        let mut data = vec![0; 48 * 48 * 4];
        unsafe {
            renderer.gl.read_pixels(
                0,
                0,
                48,
                48,
                gl::RGBA,
                gl::UNSIGNED_BYTE,
                gl::PixelPackData::Slice(Some(&mut data)),
            );
        }
        move |x: usize, y: usize| data[((47 - y) * 48 + x) * 4 + 3]
    };
    let a = read(&mut renderer, &shape.paint);
    assert_eq!([a(0, 0), a(47, 0), a(47, 47), a(0, 47)], [0, 255, 0, 255]);
    shape.paint.clear();
    shape.begin_clip(Rect(8., 0., 24., 32.));
    shape.begin_clip(Rect(0., 8., 16., 16.));
    shape.shape(area, white, white, 0.);
    shape.end_clip();
    shape.end_clip();
    let a = read(&mut renderer, &shape.paint);
    assert_eq!(
        [a(11, 12), a(12, 12), a(23, 35), a(24, 35), a(23, 36)],
        [0, 255, 255, 0, 0]
    );
    let text = [Paint::RightLabel(area, "0".into(), 16., white)];
    let alpha = read(&mut renderer, &text);
    assert!((0..48).all(|y| (0..24).all(|x| alpha(x, y) == 0)));
    assert!((0..48).any(|y| (24..48).any(|x| alpha(x, y) > 0)));
    let mut asymmetric = Config::fixture();
    asymmetric.theme.radius_top_left = Some(0);
    asymmetric.theme.radius_bottom_left = Some(16);
    let scene = crate::widgets::Scene::frame(32., 32., &asymmetric.theme);
    let a = read(&mut renderer, &scene.paint);
    assert!(a(0, 0) > 200 && a(0, 47) == 0);
    let mut cfg = Config::fixture();
    cfg.bar.modules.insert(3, crate::config::Module::Tray);
    let model = MockProvider::default();
    let view = View {
        config: &cfg,
        model: model.snapshot(),
        hover: None,
        pressed: None,
    };
    let mut changed = MockProvider::default();
    changed.activate(Action::Round, cfg.theme.animation_ms);
    changed.activate(Action::Fade, cfg.theme.animation_ms);
    changed.settle();
    let after = View {
        model: changed.snapshot(),
        ..view
    };
    let mut vertical = Config::fixture();
    vertical.theme.border_gradient.as_mut().unwrap().angle = 90;
    let mut launcher = MockProvider::default();
    launcher.activate(Action::Toggle(0), 0);
    launcher.focus_search(true);
    for ch in "fire".chars() {
        launcher.search_key(crate::input::Key::Text(ch), 6);
    }
    launcher.search_key(crate::input::Key::Down, 6);
    let filtered = View {
        model: launcher.snapshot(),
        ..view
    }
    .preview(0, 460., 400.);
    launcher.search_key(crate::input::Key::Text('z'), 6);
    let empty = View {
        model: launcher.snapshot(),
        ..view
    }
    .preview(0, 460., 400.);
    launcher.search_key(crate::input::Key::Clear, 6);
    launcher.search_key(crate::input::Key::PageDown, 6);
    let scrolled = View {
        model: launcher.snapshot(),
        ..view
    }
    .preview(0, 460., 400.);
    let mut alt = MockProvider::default();
    alt.activate(Action::Toggle(6), 0);
    alt.activate(Action::Menu(Some(3)), 0);
    alt.activate(Action::Track(1), 0);
    let extra = View {
        model: alt.snapshot(),
        ..view
    };
    let mut demo = MockProvider::default();
    demo.activate(Action::LabPage(1), 0);
    let samples = View {
        model: demo.snapshot(),
        ..view
    }
    .lab(780., 700.);
    demo.activate(Action::LabPage(2), 0);
    let motion = View {
        model: demo.snapshot(),
        ..view
    }
    .lab(780., 700.);
    demo.scenario("crowded").unwrap();
    let crowded = View {
        model: demo.snapshot(),
        ..view
    }
    .preview(6, 396., 296.);
    let mut diagnostic = view.preview(5, 460., 224.);
    crate::diagnostics::DebugOptions {
        layout: true,
        input: true,
        render: false,
    }
    .annotate(&mut diagnostic, (460., 224.), None, &Default::default());
    asymmetric.views[3].1.radius_top_left = Some(0);
    asymmetric.views[3].1.radius_top_right = Some(36);
    asymmetric.views[3].1.radius_bottom_left = Some(36);
    asymmetric.views[3].1.radius_bottom_right = Some(0);
    let mut focus = View {
        config: &asymmetric,
        ..view
    }
    .preview(3, 540., 296.);
    assert!(focus.focus_ring(Action::Choose(3, 1), cfg.theme.foreground));
    let mut tool = MockProvider::default();
    use crate::tools::Tool;
    for k in "128*4=".chars() {
        tool.activate(Action::Calc(k), 0);
    }
    let window = |m: &MockProvider, i, w, h| {
        View {
            model: m.snapshot(),
            ..view
        }
        .preview(i, w, h)
    };
    let calc = window(&tool, 8, 360., 452.);
    tool.activate(Action::Time(Tool::Run), 0);
    let timer = window(&tool, 9, 444., 324.);
    tool.activate(Action::Time(Tool::Page(1)), 0);
    let stopwatch = window(&tool, 9, 444., 324.);
    tool.activate(Action::Time(Tool::Page(2)), 0);
    tool.activate(Action::Toggle(9), 0);
    tool.activate(Action::Time(Tool::Watch), 0);
    tool.activate(Action::Time(Tool::Edit), 0);
    for c in "3:30am".chars() {
        tool.activate(Action::Time(Tool::Type(crate::input::Key::Text(c))), 0);
    }
    let editing = window(&tool, 9, 444., 324.);
    tool.activate(Action::Time(Tool::Arm), 0);
    let alarm = window(&tool, 9, 444., 324.);
    let mut with_timer = Config::fixture();
    with_timer
        .bar
        .modules
        .insert(3, crate::config::Module::Timer);
    let timer_bar = View {
        config: &with_timer,
        model: tool.snapshot(),
        ..view
    }
    .bar(1440., 38., |s, n, f, b| renderer.measure(s, n, f, b));
    assert!(timer_bar.hits.iter().any(|(_, a)| *a == Action::Toggle(9)));

    tool.expire_timer();
    let done = window(&tool, 2, 356., 118.);
    assert_eq!(done.hit(128., 50.), Some(Action::Close(2)));
    // Optional visual check using actual module advances and the same margin calculation
    // as the Wayland adapter. This models one otherwise unreserved desktop.
    if let Ok(dir) = std::env::var("CAPTURE_MENUS") {
        let live = Config::read().unwrap();
        let b = &live.bar;
        let width = 1280 - 2 * b.margin;
        let height = b.height as i32;
        for index in 4..=6 {
            let mut snapshot = MockProvider::default();
            let button = crate::bar_menu::button(index).unwrap();
            let toggle = crate::bar_menu::click(button, false, b.left_click_menus).unwrap();
            assert_eq!(toggle, Action::Toggle(index));
            snapshot.activate(toggle, 0);
            let panel = View {
                config: &live,
                model: snapshot.snapshot(),
                hover: Some(button),
                pressed: None,
            };
            let bar = panel.bar(width as f32, height as f32, |s, z, f, b| {
                renderer.measure(s, z, f, b)
            });
            let (layout, style) = &live.views[index];
            let pos = crate::bar_menu::Anchor::read(1, index, &bar, width, height)
                .unwrap()
                .placement(b, layout);
            let top = pos.top
                + if b.reserve_space {
                    b.margin + height
                } else {
                    0
                };
            let menu = View {
                hover: None,
                ..panel
            }
            .preview(index, pos.width as f32, layout.height as f32);
            let mut output = image::RgbaImage::from_pixel(
                1280,
                (top + layout.height as i32 + 12) as u32,
                image::Rgba([22, 24, 28, 255]),
            );
            for (scene, x, y, w, h, font) in [
                (bar, b.margin, b.margin, width, height, &live.theme.font),
                (
                    menu,
                    pos.left,
                    top,
                    pos.width as i32,
                    layout.height as i32,
                    &style.font,
                ),
            ] {
                assert!(w <= 1440 && h <= 700 && y >= 0);
                settle(&mut renderer, &scene.paint, w, h, font, "bar menu");
                let mut pixels = image::RgbaImage::new(w as u32, h as u32);
                // SAFETY: the current test framebuffer covers this size and RGBA8
                // matches the tightly packed, four-byte aligned destination.
                unsafe {
                    renderer.gl.read_pixels(
                        0,
                        0,
                        w,
                        h,
                        gl::RGBA,
                        gl::UNSIGNED_BYTE,
                        gl::PixelPackData::Slice(Some(pixels.as_mut())),
                    )
                }
                image::imageops::flip_vertical_in_place(&mut pixels);
                image::imageops::overlay(&mut output, &pixels, x.into(), y.into());
            }
            output
                .save(format!("{dir}/{}.png", crate::config::FILES[index]))
                .unwrap();
        }
    }
    // Opt-in comparison using the shipped config and the same model/context.
    // Ordinary regression tests remain independent of personal TOML edits.
    if let Ok(dir) = std::env::var("CAPTURE_THEMES") {
        for palette in include_str!("../editor/bundled.txt").lines() {
            let themed = Config::load(|file| {
                let path = if file == "theme" {
                    format!("config/themes/{palette}.toml")
                } else {
                    format!("config/{file}.toml")
                };
                std::fs::read_to_string(path).map_err(|e| e.to_string())
            })
            .unwrap();
            let themed_view = View {
                config: &themed,
                ..view
            };
            let theme = &themed.views[3].1;
            assert!(
                themed
                    .views
                    .iter()
                    .all(|(_, t)| t.background == themed.theme.background
                        && t.accent == themed.theme.accent)
            );
            for (name, w, h, scene) in [
                (
                    "long-bar",
                    1440,
                    38,
                    View {
                        model: alt.snapshot(),
                        ..themed_view
                    }
                    .bar(1440., 38., |s, n, f, b| renderer.measure(s, n, f, b)),
                ),
                (
                    "long",
                    460,
                    224,
                    View {
                        model: alt.snapshot(),
                        ..themed_view
                    }
                    .preview(5, 460., 224.),
                ),
                ("tray", 396, 296, themed_view.preview(6, 396., 296.)),
                ("power", 540, 296, themed_view.preview(3, 540., 296.)),
                ("media", 460, 224, themed_view.preview(5, 460., 224.)),
                (
                    "bar",
                    1440,
                    38,
                    View {
                        hover: Some(Action::Network),
                        ..themed_view
                    }
                    .bar(1440., 38., |s, n, f, b| renderer.measure(s, n, f, b)),
                ),
            ] {
                settle(&mut renderer, &scene.paint, w, h, &theme.font, palette);
                let mut bytes = vec![0; (w * h * 4) as usize];
                unsafe {
                    renderer.gl.read_pixels(
                        0,
                        0,
                        w,
                        h,
                        gl::RGBA,
                        gl::UNSIGNED_BYTE,
                        gl::PixelPackData::Slice(Some(&mut bytes)),
                    );
                }
                let row = (h / 2 * w * 4) as usize;
                let gradient = theme.border_gradient.unwrap();
                for (pos, color) in [
                    (row, gradient.start),
                    (row + (w as usize - 1) * 4, gradient.end),
                ] {
                    for (byte, expected) in bytes[pos..pos + 3].iter().zip(color) {
                        assert!(
                            (*byte as f32 - expected * 255.).abs() < 2.,
                            "{palette} {name}"
                        );
                    }
                }
                std::fs::write(format!("{dir}/{palette}-{name}.rgba"), bytes).unwrap();
            }
        }
    }
    let mut editor =
        crate::editor::ThemeEditor::open(std::path::Path::new("tests/theme"), None).unwrap();
    renderer.load_editor_fonts(&mut editor);
    editor.click(crate::editor::Control::Tab(
        crate::editor::EditorTab::BarEffects,
    ));
    let effects_scene = editor.scene(
        (880., 668.),
        None,
        None,
        &cfg.theme,
        |text, size, font, bold| renderer.measure(text, size, font, bold),
    );
    editor.click(crate::editor::Control::BarEffect(false));
    let effects_menu = editor.scene(
        (880., 668.),
        None,
        None,
        &cfg.theme,
        |text, size, font, bold| renderer.measure(text, size, font, bold),
    );
    editor.key(crate::input::Key::Escape);
    editor.click(crate::editor::Control::BarEffect(true));
    editor.key(crate::input::Key::End);
    let hover_menu = editor.scene(
        (880., 668.),
        None,
        None,
        &cfg.theme,
        |text, size, font, bold| renderer.measure(text, size, font, bold),
    );
    editor.key(crate::input::Key::Escape);
    editor.click(crate::editor::Control::Tab(
        crate::editor::EditorTab::ThemeColors,
    ));
    editor.click(crate::editor::Control::Role(3));
    let selected_scene = editor.scene(
        (880., 668.),
        None,
        None,
        &cfg.theme,
        |text, size, font, bold| renderer.measure(text, size, font, bold),
    );
    editor.click(crate::editor::Control::Font);
    let fonts_scene = editor.scene(
        (880., 668.),
        None,
        None,
        &cfg.theme,
        |text, size, font, bold| renderer.measure(text, size, font, bold),
    );
    editor.click(crate::editor::Control::Presets);
    let presets_scene = editor.scene(
        (880., 668.),
        None,
        None,
        &cfg.theme,
        |text, size, font, bold| renderer.measure(text, size, font, bold),
    );
    let mut overflow = MockProvider::default();
    overflow.scenario("long-text").unwrap();
    let long = View {
        model: overflow.snapshot(),
        ..view
    };
    let mut baseline = vec![];
    for (name, w, h, scene) in [
        (
            "theme-editor",
            880,
            668,
            crate::editor::ThemeEditor::open(std::path::Path::new("tests/theme"), None)
                .unwrap()
                .scene(
                    (880., 668.),
                    None,
                    None,
                    &cfg.theme,
                    |text, size, font, bold| renderer.measure(text, size, font, bold),
                ),
        ),
        ("theme-presets", 880, 668, presets_scene),
        ("theme-bar-effects", 880, 668, effects_scene),
        ("theme-bar-effects-menu", 880, 668, effects_menu),
        ("theme-hover-menu", 880, 668, hover_menu),
        ("theme-selected", 880, 668, selected_scene),
        ("theme-fonts", 880, 668, fonts_scene),
        ("lab", 780, 700, view.lab(780., 700.)),
        ("calculator", 360, 452, calc),
        ("timer", 444, 324, timer),
        ("stopwatch", 444, 324, stopwatch),
        ("editing", 444, 324, editing),
        ("alarm", 444, 324, alarm),
        ("timer-done", 356, 118, done),
        ("timer-bar", 1440, 38, timer_bar),
        ("focus", 540, 296, focus),
        ("samples", 780, 700, samples),
        ("motion", 780, 700, motion),
        ("crowded", 396, 296, crowded),
        ("debug", 460, 224, diagnostic),
        ("after", 780, 700, after.lab(780., 700.)),
        ("filtered", 460, 400, filtered),
        ("empty", 460, 400, empty),
        ("scrolled", 460, 400, scrolled),
        ("long-launcher", 460, 400, long.preview(0, 460., 400.)),
        ("long-notice", 356, 118, long.preview(2, 356., 118.)),
        ("launcher", 460, 400, view.preview(0, 460., 400.)),
        ("wallpaper", 820, 384, view.preview(1, 820., 384.)),
        ("notifications", 356, 118, view.preview(2, 356., 118.)),
        ("power", 540, 296, view.preview(3, 540., 296.)),
        ("clock", 392, 440, view.preview(4, 392., 440.)),
        ("media", 460, 224, view.preview(5, 460., 224.)),
        ("tray", 396, 296, view.preview(6, 396., 296.)),
        ("menu", 396, 296, extra.preview(6, 396., 296.)),
        (
            "long-bar",
            1440,
            38,
            extra.bar(1440., 38., |s, z, f, b| renderer.measure(s, z, f, b)),
        ),
        ("long", 460, 224, extra.preview(5, 460., 224.)),
        ("burst", 400, 358, view.preview(7, 400., 358.)),
        (
            "bar",
            1440,
            38,
            view.bar(1440., 38., |s, z, f, b| renderer.measure(s, z, f, b)),
        ),
        (
            "vertical",
            1440,
            38,
            View {
                config: &vertical,
                ..view
            }
            .bar(1440., 38., |s, z, f, b| renderer.measure(s, z, f, b)),
        ),
        (
            "wifi",
            1440,
            38,
            View {
                hover: Some(Action::Network),
                ..view
            }
            .bar(1440., 38., |s, z, f, b| renderer.measure(s, z, f, b)),
        ),
    ] {
        settle(&mut renderer, &scene.paint, w, h, &cfg.theme.font, name);
        assert!(renderer.textures.values().all(|(tex, _)| tex.is_some()));
        let mut bytes = vec![0; (w * h * 4) as usize];
        unsafe {
            renderer.gl.read_pixels(
                0,
                0,
                w,
                h,
                gl::RGBA,
                gl::UNSIGNED_BYTE,
                gl::PixelPackData::Slice(Some(&mut bytes)),
            );
            assert_eq!(renderer.gl.get_error(), gl::NO_ERROR)
        }
        if name == "vertical" {
            let bottom = &bytes[720 * 4..][..4];
            let top = &bytes[(37 * 1440 + 720) * 4..][..4];
            assert!(top[0] > 240 && top[2] < 55 && bottom[0] < 140 && bottom[2] > 145);
        }
        if name != "vertical" {
            let row = (h / 2 * w * 4) as usize;
            let left = &bytes[row..][..4];
            let right = &bytes[row + (w as usize - 1) * 4..][..4];
            assert!(left[0] > 240 && left[2] < 55 && right[0] < 140 && right[2] > 145);
        }
        if name == "lab" {
            baseline = bytes.clone()
        }
        if name == "after" {
            for x in [32, 276] {
                let diff = (205..430)
                    .flat_map(|y| (x..x + 228).map(move |col| (y * 780 + col) * 4))
                    .filter(|&k| bytes[k] != baseline[k])
                    .count();
                assert!(diff > 1000, "sample at {x} changed only {diff} pixels");
            }
        }
        assert_eq!(bytes[3], 0);
        assert!(bytes.chunks_exact(4).filter(|p| p[0] > 200).count() > 100);
        assert!(renderer.atlas.len() > 10);
        let sizes = (renderer.atlas.len(), renderer.labels.len());
        renderer.draw(&scene.paint, w, h, 1., &cfg.theme.font);
        assert_eq!(sizes, (renderer.atlas.len(), renderer.labels.len()));
        if let Ok(dir) = std::env::var("CAPTURE") {
            std::fs::write(format!("{dir}/{name}.rgba"), bytes).unwrap()
        }
    }

    let paths = &model.snapshot().wallpapers;
    let tiles: Vec<_> = paths
        .iter()
        .map(|p| Paint::Image(Rect(0., 0., 48., 32.), p.clone(), 3., None))
        .collect();
    let font = &cfg.theme.font;
    for page in tiles.chunks(15) {
        renderer.draw(page, 64, 64, 1., font);
    }
    for page in tiles.chunks(15) {
        settle(&mut renderer, page, 64, 64, font, "scroll");
        assert!(renderer.textures.len() <= MAX_TEXTURES);
        assert!(renderer.textures.values().all(|(tex, _)| tex.is_some()));
    }
    assert_eq!(renderer.textures.len(), MAX_TEXTURES);
    assert!(!renderer.textures.contains_key(&paths[0]));
    let last = paths.last().unwrap();
    let handle = renderer.textures[last].0.unwrap().handle;
    renderer.draw(&tiles[60..], 64, 64, 1., font);
    assert!(!renderer.waiting);
    assert_eq!(handle, renderer.textures[last].0.unwrap().handle);
    settle(&mut renderer, &tiles[..1], 64, 64, font, "reload");
    assert!(renderer.textures[&paths[0]].0.is_some());
    let bad = "assets/missing.png";
    settle(
        &mut renderer,
        &[Paint::Image(Rect(0., 0., 48., 32.), bad.into(), 3., None)],
        64,
        64,
        font,
        "missing",
    );
    assert!(renderer.textures[bad].0.is_none());
    // SAFETY: the offscreen context remains current throughout the test.
    assert_eq!(unsafe { renderer.gl.get_error() }, gl::NO_ERROR);
}

#[test]
#[ignore = "requires Mesa surfaceless EGL"]
fn tray_icon_tint_preserves_alpha_contrast_and_texture() {
    let display = egl::Display::new(None).unwrap();
    let mut window = display.offscreen().unwrap();
    window.current(64, 64).unwrap();
    let mut renderer = Renderer::new(true).unwrap();
    let path = "assets/icons/Chat.svg".to_owned();
    let bounds = Rect(0., 0., 64., 64.);
    let original_scene = [Paint::Image(bounds, path.clone(), 4., None)];
    let pixels = |renderer: &Renderer| {
        let mut bytes = vec![0; 64 * 64 * 4];
        // SAFETY: the offscreen GL context is current and the slice matches
        // the readback dimensions and RGBA8 format.
        unsafe {
            renderer.gl.read_pixels(
                0,
                0,
                64,
                64,
                gl::RGBA,
                gl::UNSIGNED_BYTE,
                gl::PixelPackData::Slice(Some(&mut bytes)),
            );
        }
        bytes
    };
    settle(
        &mut renderer,
        &original_scene,
        64,
        64,
        "sans",
        "tray original",
    );
    let original = pixels(&renderer);
    let handle = renderer.textures[&path].0.unwrap().handle;
    let tinted_scene = [Paint::TintedImage(
        bounds,
        path.clone(),
        4.,
        [1., 0., 0., 1.],
        [0., 0., 0., 1.],
    )];
    renderer.draw(&tinted_scene, 64, 64, 1., "sans");
    let tinted = pixels(&renderer);
    assert!(!renderer.waiting);
    assert_eq!(renderer.textures[&path].0.unwrap().handle, handle);
    assert_ne!(original, tinted);
    let mut red_min = 255;
    let mut red_max = 0;
    for (before, after) in original.chunks_exact(4).zip(tinted.chunks_exact(4)) {
        assert_eq!(before[3], after[3]);
        assert_eq!((after[1], after[2]), (0, 0));
        if after[3] >= 250 {
            red_min = red_min.min(after[0]);
            red_max = red_max.max(after[0]);
        }
    }
    assert!(
        red_max > red_min + 20,
        "recolored pictogram lost internal contrast"
    );
    renderer.draw(&original_scene, 64, 64, 1., "sans");
    assert_eq!(original, pixels(&renderer));
    assert_eq!(renderer.textures[&path].0.unwrap().handle, handle);
    let raw = crate::images::Source::Pixels(std::sync::Arc::new(
        Pixels::from_tray_pixmap(1, 1, &[128, 200, 100, 50]).unwrap(),
    ));
    let raw_scene = [Paint::TraySource(
        bounds,
        "tray:1:1".into(),
        raw.clone(),
        0.,
        None,
    )];
    renderer.draw(&raw_scene, 64, 64, 1., "sans");
    let original = pixels(&renderer);
    let center = (32 * 64 + 32) * 4;
    assert_eq!(&original[center..center + 4], &[100, 50, 25, 128]);
    let handle = renderer.textures["tray:1:1"].0.unwrap().handle;
    let tinted = [Paint::TraySource(
        bounds,
        "tray:1:1".into(),
        raw,
        0.,
        Some(([0., 1., 0., 1.], [0., 0., 0., 1.])),
    )];
    renderer.draw(&tinted, 64, 64, 1., "sans");
    let image = pixels(&renderer);
    assert_eq!(&image[center..center + 4], &[0, 128, 0, 128]);
    assert_eq!(renderer.textures["tray:1:1"].0.unwrap().handle, handle);
}

#[test]
#[ignore = "requires a player with artwork, position and Mesa surfaceless EGL"]
fn current_player_media_panel_pixels() {
    use crate::media::Feed;
    let mut feed = Feed::start().unwrap();
    let mut event = libc::pollfd {
        fd: feed.fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    // SAFETY: the descriptor is borrowed and lives throughout the bounded wait.
    assert_eq!(unsafe { libc::poll(&mut event, 1, 2000) }, 1);
    let mut reading = feed.take().expect("player reading");
    if reading.spotify
        && reading
            .artwork
            .as_deref()
            .is_some_and(|s| s.starts_with("https://"))
    {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(6);
        while reading.cover.is_none() {
            assert!(
                std::time::Instant::now() < deadline,
                "Spotify cover unavailable"
            );
            if unsafe { libc::poll(&mut event, 1, 1000) } > 0 {
                reading = feed.take().expect("player update");
            }
        }
    }
    assert!(reading.artwork.is_some(), "Player has no album art");
    assert!(
        reading.position.is_some() && reading.length_us.is_some(),
        "Player has no seek timeline"
    );
    assert!(reading.seekable(), "Player does not permit seeking");
    let mut model = MockProvider::default();
    let config = Config::read().unwrap();
    model.update_media(reading, config.bar.max_title_chars, false);
    let (width, height) = config.views[5].0.dimensions();
    let scene = View {
        config: &config,
        model: model.snapshot(),
        hover: None,
        pressed: None,
    }
    .preview(5, width as f32, height as f32);
    let art_key = scene
        .paint
        .iter()
        .find_map(|paint| match paint {
            Paint::Artwork { key, .. } | Paint::TraySource(_, key, ..) => Some(key),
            _ => None,
        })
        .expect("art scene command");
    assert!(
        scene
            .sliders
            .iter()
            .any(|(_, _, _, action)| matches!(action(128), Action::Seek(128)))
    );
    let display = egl::Display::new(None).unwrap();
    let mut window = display.offscreen().unwrap();
    window.current(width, height).unwrap();
    let mut renderer = Renderer::new(true).unwrap();
    settle(
        &mut renderer,
        &scene.paint,
        width,
        height,
        &config.views[5].1.font,
        "live media",
    );
    assert!(
        renderer
            .textures
            .get(art_key)
            .is_some_and(|(texture, _)| texture.is_some())
    );
    if let Ok(path) = std::env::var("CAPTURE_MEDIA_PANEL") {
        let mut bytes = vec![0; (width * height * 4) as usize];
        // SAFETY: the offscreen GL context and matching RGBA8 allocation are live.
        unsafe {
            renderer.gl.read_pixels(
                0,
                0,
                width,
                height,
                gl::RGBA,
                gl::UNSIGNED_BYTE,
                gl::PixelPackData::Slice(Some(&mut bytes)),
            );
        }
        let mut image = image::RgbaImage::from_raw(width as u32, height as u32, bytes).unwrap();
        image::imageops::flip_vertical_in_place(&mut image);
        image.save(path).unwrap();
    }
    eprintln!("Verified media artwork texture, elapsed/duration labels and seek slider");
    // This is a read-only test; it never sends a control to the player.
}

#[test]
#[ignore = "requires Mesa surfaceless EGL"]
fn image_worker_failure_keeps_renderer_usable() {
    let display = egl::Display::new(None).unwrap();
    let mut window = display.offscreen().unwrap();
    window.current(64, 64).unwrap();
    let mut renderer = Renderer::new(true).unwrap();
    let bounds = Rect(0., 0., 64., 64.);
    let paint = [Paint::Image(bounds, "pending.png".into(), 0., None)];

    renderer.loader = Some(Loader::disconnected_fixture());
    assert!(renderer.collect_images());
    assert_eq!(renderer.image_fd(), -1);
    renderer.draw(&paint, 64, 64, 1., "sans");
    assert!(!renderer.waiting);
    assert!(renderer.image_worker_failed);
    renderer.draw(
        &[Paint::Image(bounds, "new.png".into(), 0., None)],
        64,
        64,
        1.,
        "sans",
    );
    assert!(!renderer.waiting);
    assert_eq!(renderer.image_fd(), -1);

    // Force socket creation failure in this isolated test process, then
    // restore its descriptor limit before exercising the remaining renderer.
    let mut fresh = Renderer::new(true).unwrap();
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    unsafe {
        assert_eq!(libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit), 0);
        let exhausted = libc::rlimit {
            rlim_cur: 0,
            rlim_max: limit.rlim_max,
        };
        assert_eq!(libc::setrlimit(libc::RLIMIT_NOFILE, &exhausted), 0);
    }
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        fresh.draw(&paint, 64, 64, 1., "sans");
    }));
    unsafe {
        assert_eq!(libc::setrlimit(libc::RLIMIT_NOFILE, &limit), 0);
    }
    result.unwrap();
    assert!(fresh.image_worker_failed);
    assert!(!fresh.waiting);
    assert_eq!(fresh.image_fd(), -1);
    fresh.draw(&[], 64, 64, 1., "sans");
}

#[test]
#[ignore = "requires Mesa surfaceless EGL"]
fn wallpaper_preload_retains_more_than_the_normal_texture_limit() {
    let display = egl::Display::new(None).unwrap();
    let mut window = display.offscreen().unwrap();
    window.current(64, 64).unwrap();
    let mut renderer = Renderer::new(true).unwrap();
    let paths: Vec<_> = (0..72)
        .map(|index| {
            format!(
                "assets/wallpapers/{index:02}.{}",
                ["webp", "png", "jpg"][index % 3]
            )
        })
        .collect();
    assert!(
        paths
            .iter()
            .all(|path| std::path::Path::new(path).is_file())
    );
    let mut catalog = paths.clone();
    catalog.push(paths[0].clone());
    catalog.push("assets/missing.png".into());
    renderer.preload_wallpapers(&catalog);
    let image = |path: &str| [Paint::Image(Rect(0., 0., 64., 64.), path.into(), 0., None)];

    // Draw only the first image while the rest of the catalog loads.
    settle(
        &mut renderer,
        &image(&paths[0]),
        64,
        64,
        "sans",
        "wallpaper preload",
    );
    assert_eq!(renderer.counts().1, paths.len());
    assert_eq!(renderer.textures.len(), paths.len() + 1); // Cache missing images too.
    assert!(renderer.preload.is_none());
    let before: HashMap<_, _> = renderer
        .textures
        .iter()
        .map(|(key, (entry, _))| (key.clone(), entry.map(|texture| texture.handle)))
        .collect();

    // Scrolling to the final page and back must reuse the same textures.
    for path in paths.iter().rev().chain(paths.iter()) {
        renderer.draw(&image(path), 64, 64, 1., "sans");
        assert!(!renderer.waiting);
        assert_eq!(
            renderer.textures[path].0.unwrap().handle,
            before[path].unwrap()
        );
    }
    assert_eq!(renderer.textures.len(), before.len());
}
