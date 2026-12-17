//! Startup, argument handling and event-driven runtime.
use super::*;

pub(crate) fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut theme_editor = false;
    let mut standalone = None;
    let mut log_memory = false;
    let mut debug = diagnostics::DebugOptions::default();
    let mut scenario = "normal".to_string();
    let mut args = std::env::args().skip(1);
    let (mut bars, mut lab, mut software) = (true, true, false);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--demo" => {
                theme_editor = false;
                standalone = None;
                bars = true;
                lab = true
            }
            "--app" => {
                theme_editor = false;
                match args.next().as_deref() {
                    Some("theme") => {
                        theme_editor = true;
                        standalone = None;
                        bars = false;
                        lab = true;
                    }
                    Some(name) if FILES[..10].contains(&name) => {
                        standalone = FILES[..10].iter().position(|v| *v == name);
                        bars = false;
                        lab = false;
                    }
                    Some("bar") => {
                        standalone = None;
                        lab = false;
                        bars = true
                    }
                    Some("playground") => {
                        standalone = None;
                        bars = false;
                        lab = true
                    }
                    _ => return Err("unknown app, see --help".into()),
                }
            }
            "--debug-layout" => debug.layout = true,
            "--debug-input" => debug.input = true,
            "--debug-render" => debug.render = true,
            "--debug-memory" => log_memory = true,
            "--scenario" => scenario = args.next().ok_or("--scenario needs a name")?,
            "--allow-software" => software = true,
            "--check-config" => {
                Config::read()?;
                println!("Configuration and active colors passed validation.");
                return Ok(());
            }
            "--help" => {
                println!(
                    "shell-lab [--demo | --app theme | --app bar | --app launcher | --app wallpaper | --app playground | --app clock | --app media | --app tray | --app burst | --app power | --app notifications | --app calculator | --app timer] [--scenario normal|empty|crowded|long-text|burst|wallpaper|animation] [--debug-layout] [--debug-render] [--debug-memory] [--debug-input] [--allow-software] [--check-config]"
                );
                return Ok(());
            }
            _ => return Err(format!("Unknown argument {arg}").into()),
        }
    }
    eprintln!("Shell Lab {}", env!("CARGO_PKG_VERSION"));
    let mut model = MockProvider::default();
    let initial = model.scenario(&scenario)?;
    let mut watch = events::Watch::new()?;
    let config = Config::read()?;
    let conn = Connection::connect_to_env()?;
    let mut queue = conn.new_event_queue();
    let q = queue.handle();
    conn.display().get_registry(&q, ());
    let mut app = App {
        editor: if theme_editor {
            Some(editor::ThemeEditor::open(
                std::path::Path::new("config"),
                None,
            )?)
        } else {
            None
        },
        surfaces: HashMap::new(),
        globals: Globals::default(),
        display: egl::Display::new(Some(conn.clone())),
        renderer: None,
        config,
        model,
        debug,
        menu_anchors: [None; 10],
        pointer_xy: (0., 0.),
        focus: None,
        keyboard_focus: None,
        keyboard: Default::default(),
        standalone,
        suppress_hover: [false; 2],
        wheel: 0.,
        bars,
        frame_token: 0,
        trace: std::env::var_os("SHELL_LAB_TRACE").is_some(),
        software,
        quit: false,
    };
    queue.roundtrip(&mut app)?;
    if app.globals.compositor.is_none() {
        return Err("wl_compositor v4 required".into());
    }
    if bars && app.globals.shell.is_none() {
        return Err("layer-shell unavailable. Try --app playground".into());
    }
    if let Some(i) = standalone {
        if app.globals.wm.is_none() {
            return Err("xdg-shell required".into());
        }
        app.dispatch(Action::Toggle(i));
    }
    if lab {
        if app.globals.wm.is_none() {
            return Err("xdg-shell required".into());
        }
        if bars {
            for &i in initial {
                app.dispatch(Action::Toggle(i));
            }
        }
        if scenario == "animation" {
            app.dispatch(Action::RunMotion);
        }
        app.create(0, &q)
    }
    let mut memory = log_memory.then(diagnostics::MemoryLog::new);
    loop {
        queue.dispatch_pending(&mut app)?;
        if let Some(log) = memory.as_mut() {
            log.sample(false);
        }
        if let Some(key) = app.keyboard.due() {
            app.on_key(key);
        }
        while let Some(a) = app.model.due(std::time::Instant::now()) {
            app.dispatch(a);
        }
        if app.quit {
            break;
        }
        if app
            .renderer
            .as_mut()
            .is_some_and(render::Renderer::collect_images)
        {
            for s in app.surfaces.values_mut() {
                s.frames.dirty |= s.waiting_images;
            }
        }
        app.draw(&q);
        // EGL uses the same connection. Dispatch events it may have read
        // into the client queue before going back to sleep.
        if queue.dispatch_pending(&mut app)? > 0 {
            continue;
        }
        if watch.wait(
            &conn,
            app.keyboard
                .deadline()
                .into_iter()
                .chain(app.model.snapshot().deadline())
                .chain(memory.as_ref().map(|log| log.next))
                .min(),
            app.renderer.as_ref().map_or(-1, render::Renderer::image_fd),
            app.model.snapshot().timer.alarm_at,
        )? {
            app.reload()
        }
    }
    if let Some(log) = memory.as_mut() {
        log.sample(true);
    }
    app.surfaces.clear();
    conn.flush()?;
    Ok(())
}
