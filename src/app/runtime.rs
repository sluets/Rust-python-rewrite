//! Startup, argument handling and event-driven runtime.
use super::*;

pub(crate) fn run() -> Result<(), Box<dyn std::error::Error>> {
    let started = std::time::Instant::now();
    let mut profile_startup = false;
    let mut rebuild_icons = false;
    let mut theme_editor = false;
    let mut music = false;
    let mut music_root = None;
    let mut live_workspaces = false;
    let mut notification_daemon = false;
    let mut switch_windows = false;
    let mut installed_apps = false;
    let mut live_wallpaper = false;
    let mut live_power = false;
    let mut bookmark_database = None;
    let mut standalone = None;
    let mut log_memory = false;
    let mut debug = diagnostics::DebugOptions::default();
    let mut scenario = "normal".to_string();
    let mut args = std::env::args().skip(1);
    let mut mode = String::from("demo");
    let (mut bars, mut lab, mut software) = (true, true, false);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--demo" => {
                mode = "demo".into();
                notification_daemon = false;
                live_workspaces = false;
                switch_windows = false;
                installed_apps = false;
                live_wallpaper = false;
                live_power = false;
                theme_editor = false;
                music = false;
                standalone = None;
                bars = true;
                lab = true
            }
            "--app" => {
                notification_daemon = false;
                theme_editor = false;
                music = false;
                live_workspaces = false;
                switch_windows = false;
                installed_apps = false;
                live_wallpaper = false;
                live_power = false;
                mode = args.next().ok_or("--app needs a name")?;
                match mode.as_str() {
                    "live-timer" | "timer" => {
                        mode = "timer".into();
                        standalone = Some(9);
                        bars = false;
                        lab = false;
                    }
                    "notification-daemon" => {
                        notification_daemon = true;
                        standalone = None;
                        bars = false;
                        lab = false;
                    }
                    "music" => {
                        music = true;
                        standalone = None;
                        bars = false;
                        lab = true;
                    }
                    "theme" => {
                        theme_editor = true;
                        standalone = None;
                        bars = false;
                        lab = true;
                    }
                    mode @ ("windows" | "applications") => {
                        standalone = Some(0);
                        bars = false;
                        lab = false;
                        switch_windows = mode == "windows";
                        installed_apps = mode == "applications";
                    }
                    "power-menu" => {
                        standalone = Some(3);
                        live_power = true;
                        bars = false;
                        lab = false;
                    }
                    "wallpapers" => {
                        standalone = Some(1);
                        live_wallpaper = true;
                        bars = false;
                        lab = false;
                    }
                    name if FILES[..10].contains(&name) => {
                        standalone = FILES[..10].iter().position(|v| *v == name);
                        bars = false;
                        lab = false;
                    }
                    name @ ("bar" | "live-bar" | "live-shell") => {
                        standalone = None;
                        lab = false;
                        bars = true;
                        live_workspaces = name != "bar";
                        notification_daemon = name == "live-shell";
                    }
                    "playground" => {
                        standalone = None;
                        bars = false;
                        lab = true
                    }
                    _ => return Err("unknown app, see --help".into()),
                }
            }
            "--toggle-bar" => {
                timer::request_bar_toggle()
                    .map_err(|error| format!("Could not toggle resident bar: {error}"))?;
                return Ok(());
            }
            "--profile-startup" => profile_startup = true,
            "--rebuild-launcher-cache" => rebuild_icons = true,
            "--debug-layout" => debug.layout = true,
            "--debug-input" => debug.input = true,
            "--debug-render" => debug.render = true,
            "--debug-memory" => log_memory = true,
            "--scenario" => scenario = args.next().ok_or("--scenario needs a name")?,
            "--firefox-bookmarks" => {
                bookmark_database = Some(std::path::PathBuf::from(
                    args.next()
                        .ok_or("--firefox-bookmarks needs a database path")?,
                ));
            }
            "--music-root" => {
                music_root = Some(std::path::PathBuf::from(
                    args.next().ok_or("--music-root needs a directory")?,
                ));
            }
            "--allow-software" => software = true,
            "--check-config" => {
                Config::read()?;
                println!("Configuration and active colors passed validation.");
                return Ok(());
            }
            "--hyprland-monitors" | "--hyprland-workspaces" => {
                let query = if arg == "--hyprland-monitors" {
                    crate::hyprland::Query::Monitors
                } else {
                    crate::hyprland::Query::Workspaces
                };
                println!("{}", crate::hyprland::snapshot(query)?.trim());
                return Ok(());
            }
            "--help" => {
                println!(
                    "shell-lab [--demo | --app theme | --app bar | --app launcher | --app wallpaper | --app playground | --app clock | --app media | --app tray | --app burst | --app power | --app notifications | --app calculator | --app timer] [--scenario normal|empty|crowded|long-text|burst|wallpaper|animation] [--debug-layout] [--debug-render] [--debug-memory] [--debug-input] [--allow-software] [--check-config]"
                );
                println!("shell-lab --hyprland-monitors | --hyprland-workspaces");
                println!("shell-lab --app live-shell | --app live-bar | --toggle-bar");
                println!("shell-lab --app notification-daemon");
                println!("shell-lab --app live-timer");
                println!("shell-lab --app music [--music-root PATH]");
                println!(
                    "shell-lab --app windows | --app applications | --app wallpapers | --app power-menu"
                );
                println!("shell-lab --app applications [--firefox-bookmarks PATH]");
                println!(
                    "Use --app applications --rebuild-launcher-cache to refresh icon lookups."
                );
                println!(
                    "Add --profile-startup to --app applications, launcher or windows for first-frame timings."
                );
                return Ok(());
            }
            _ => return Err(format!("Unknown argument {arg}").into()),
        }
    }
    if profile_startup {
        let mode = match mode.as_str() {
            "applications" => "applications",
            "launcher" => "launcher",
            "windows" => "windows",
            _ => {
                return Err(
                    "--profile-startup requires --app applications, launcher or windows".into(),
                );
            }
        };
        crate::startup::begin(mode, started);
    }
    if music_root.is_some() && !music {
        return Err("--music-root requires --app music".into());
    }
    if bookmark_database.is_some() && !installed_apps {
        return Err("--firefox-bookmarks requires --app applications".into());
    }
    if rebuild_icons && !installed_apps {
        return Err("--rebuild-launcher-cache requires --app applications".into());
    }
    let combined = mode == "live-shell";
    if !profile_startup && !rebuild_icons && bookmark_database.is_none() && host::forward(&mode)? {
        return Ok(());
    }
    if let Some(index @ (3 | 9)) = standalone
        && (live_power || index == 9)
    {
        match timer::request_open(index) {
            Ok(()) => return Ok(()),
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::ConnectionRefused | std::io::ErrorKind::NotFound
                ) =>
            {
                // Keep the standalone mode when no live bar is available.
            }
            Err(error) => return Err(format!("Could not reach the resident bar: {error}").into()),
        }
    }
    let Some(instance) = instance::Instance::claim(if combined { "live-bar" } else { &mode })?
    else {
        if combined {
            return Err("A bar already owns this session".into());
        }
        if profile_startup {
            return Err(
                "Startup profile requires a fresh launch. The existing window was reopened.".into(),
            );
        }
        return Ok(());
    };
    let timer_control = live_workspaces.then(timer::Control::start).transpose()?;
    let music_player = music
        .then(|| crate::music::Player::open(music_root))
        .transpose()?;
    eprintln!("Shell Lab {}", env!("CARGO_PKG_VERSION"));
    let mut model = MockProvider::default();
    let initial = model.scenario(&scenario)?;
    crate::startup::stage("setup");
    let window_switcher = switch_windows
        .then(crate::hyprland::windows::Switcher::open)
        .transpose()?;
    if let Some(switcher) = &window_switcher {
        let rows = switcher.rows();
        eprintln!("Window switcher loaded {} windows", rows.len());
        model.set_open_windows(rows, switcher.destination_name().map(str::to_owned));
        crate::startup::stage("window_catalog_ready");
    }
    let mut watch = events::Watch::new()?;
    let config = Config::read()?;
    crate::startup::stage("configuration");
    let startup_fonts = (standalone == Some(0))
        .then(|| {
            crate::startup::spawn("launcher-fonts", || {
                let fonts = cosmic_text::FontSystem::new();
                crate::startup::stage("font_init");
                fonts
            })
        })
        .transpose()?;
    let catalog_startup = installed_apps
        .then(|| crate::desktop::CatalogStartup::start(bookmark_database, rebuild_icons))
        .transpose()?;
    if installed_apps {
        model.set_installed_apps(
            Vec::new(),
            Vec::new(),
            None,
            config.views[0].0.rows.unwrap_or(1) as usize,
        );
        model.launcher_status("Loading applications…".into());
    }
    let wallpaper_picker = if live_wallpaper {
        let (picker, status) = crate::wallpaper::Picker::open(None)?;
        eprintln!("Wallpaper picker: {status}");
        model.set_wallpapers(picker.previews(), status);
        Some(picker)
    } else {
        None
    };
    let power_feed = if live_power || live_workspaces {
        model.enable_live_power();
        Some(crate::power::Feed::start()?)
    } else {
        None
    };
    let media_feed = live_workspaces
        .then(crate::media::Feed::start_bar)
        .transpose()?;
    if media_feed.is_some() {
        model.update_media(Default::default(), config.bar.max_title_chars, false);
    }
    let workspace_feed = live_workspaces
        .then(crate::hyprland::workspaces::Feed::start)
        .transpose()?;
    let audio_feed = if live_workspaces {
        model.set_volume_icons(crate::audio::VolumeIcons::discover());
        model.update_audio(Default::default());
        match crate::audio::Feed::start() {
            Ok(feed) => Some(feed),
            Err(error) => {
                eprintln!("Audio unavailable: {error}");
                None
            }
        }
    } else {
        None
    };
    let tray_feed = if live_workspaces {
        model.update_tray(Default::default(), &config.bar.modules);
        match crate::tray::Feed::start() {
            Ok(feed) => Some(feed),
            Err(error) => {
                eprintln!("StatusNotifier unavailable: {error}");
                None
            }
        }
    } else {
        None
    };
    let mut minute_timer = live_workspaces
        .then(events::MinuteTimer::start)
        .transpose()?;
    if minute_timer.is_some() {
        let clock = crate::clock::Reading::local_at(events::wall_seconds())?;
        if std::env::var_os("SHELL_LAB_TRACE").is_some() {
            eprintln!("Live clock: {}", clock.bar_label(true));
        }
        model.update_clock(clock);
    }
    crate::startup::stage("before_wayland");
    let conn = Connection::connect_to_env()?;
    crate::startup::stage("wayland_connect");
    let mut queue = conn.new_event_queue();
    let q = queue.handle();
    conn.display().get_registry(&q, ());
    let display = egl::Display::new(Some(conn.clone()))?;
    crate::startup::stage("egl_display");
    let mut app = App {
        host: None,
        window_model: None,
        close_launcher: false,
        close_switcher: false,
        profile_startup,
        editor: if theme_editor {
            Some(editor::ThemeEditor::open(
                std::path::Path::new("config"),
                None,
            )?)
        } else {
            None
        },
        music_player,
        window_requests: Default::default(),
        surfaces: HashMap::new(),
        globals: Globals::default(),
        display: Some(display),
        renderer: None,
        startup_fonts,
        last_graphics_reset: None,
        config,
        model,
        live_workspaces: live_workspaces.then(Default::default),
        workspace_feed,
        media_feed,
        notification_feed: None,
        audio_feed,
        timer_control,
        instance,
        tray_feed,
        tooltip: Default::default(),
        notification_suspended: false,
        window_switcher,
        desktop_launcher: None,
        catalog_startup,
        wallpaper_picker,
        wallpaper_recovery: None,
        power_feed,
        debug,
        menu_anchors: [None; 10],
        dismiss: Default::default(),
        pointer_xy: (0., 0.),
        focus: None,
        keyboard_focus: None,
        keyboard: Default::default(),
        clipboard: Default::default(),
        standalone,
        suppress_hover: [false; 2],
        wheel: 0.,
        bars,
        hidden_bars: HashSet::new(),
        frame_token: 0,
        trace: std::env::var_os("SHELL_LAB_TRACE").is_some(),
        software,
        quit: false,
    };
    queue.roundtrip(&mut app)?;
    crate::startup::stage("registry_roundtrip");
    if app.globals.compositor.is_none() {
        return Err("wl_compositor v4 required".into());
    }
    if bars && app.globals.shell.is_none() {
        return Err("layer-shell unavailable. Try --app playground".into());
    }
    if notification_daemon {
        if app.globals.shell.is_none() || app.globals.wm.is_none() {
            return Err("Notification daemon requires layer-shell and xdg-shell".into());
        }
        app.model
            .update_notification(None, false, std::time::Instant::now());
        app.notification_feed = Some(crate::notifications::Feed::start()?);
        eprintln!("Notification daemon listening on org.freedesktop.Notifications");
    }
    if combined {
        app.wallpaper_recovery = Some(crate::wallpaper::Recovery::start(
            &app.globals.output_names,
        )?);
        app.host = Some(host::Host::start()?);
        eprintln!("Resident shell ready");
    }
    if let Some(i) = standalone {
        if app.globals.wm.is_none() {
            return Err("xdg-shell required".into());
        }
        app.dispatch(Action::Toggle(i));
        if i == 0 && !switch_windows && !installed_apps {
            crate::startup::stage("mock_catalog_ready");
        }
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
    let mut media_progress_deadline: Option<std::time::Instant> = None;
    let mut music_progress_deadline: Option<std::time::Instant> = None;
    let mut music_checkpoint_deadline: Option<std::time::Instant> = None;
    let application_move = loop {
        queue.dispatch_pending(&mut app)?;
        if let Some(host) = &mut app.host {
            for request in host.take() {
                if let Err(error) = app.open_host_window(request) {
                    eprintln!("Could not open shell utility: {error}");
                }
            }
        }
        app.finish_paste();
        if finish_catalog(
            &mut app.catalog_startup,
            &mut app.desktop_launcher,
            &mut app.model,
            app.config.views[0].0.rows.unwrap_or(1) as usize,
        ) && let Some(surface) = app.surfaces.get_mut(&PREVIEW)
        {
            surface.pressed = None;
            surface.hover = None;
            surface.nav = None;
            surface.frames.dirty = true;
        }
        let presentation_deadline = app
            .globals
            .presentation_start
            .map(|start| start + std::time::Duration::from_secs(1));
        if presentation_deadline.is_some_and(|deadline| deadline <= std::time::Instant::now()) {
            app.globals.presentation_start = None;
            if let Some(presentation) = app.globals.presentation.take() {
                presentation.destroy();
            }
            eprintln!("startup presentation=timeout");
        }
        let open = app.instance.take_open();
        if open && !app.quit {
            if let Some(index) = app.standalone {
                app.bring_to_front(PREVIEW + index as u32);
            } else if lab {
                app.bring_to_front(0);
            }
        }
        let music_height = app
            .surfaces
            .get(&0)
            .map_or(crate::music::HEIGHT as f32, |surface| {
                surface.ui_scale.base(surface.height as f32)
            });
        if app
            .music_player
            .as_mut()
            .is_some_and(|player| player.take_import(music_height))
            && let Some(surface) = app.surfaces.get_mut(&0)
        {
            surface.frames.dirty = true;
        }
        let animate_music =
            app.config.shared_theme.animation_ms != 0 && app.surfaces.contains_key(&0);
        if let Some(player) = app.music_player.as_mut() {
            let now = std::time::Instant::now();
            let mut changed = player.take_playback(music_height, animate_music);
            changed |= player.advance_title(now, animate_music);
            changed |= player.expire_seek(now);
            let quitting = player.quit_requested();
            let resident = player.resident();
            let playing = player.playing();
            if playing {
                if music_checkpoint_deadline.is_some_and(|at| at <= now) {
                    player.checkpoint_position();
                    music_checkpoint_deadline = None;
                }
                music_checkpoint_deadline.get_or_insert(now + std::time::Duration::from_secs(30));
            } else {
                music_checkpoint_deadline = None;
            }
            if quitting {
                app.quit = true;
            }
            if open && !app.surfaces.contains_key(&0) {
                app.create(0, &q);
                app.quit = false;
            }
            if let Some(surface) = app.surfaces.get_mut(&0) {
                surface.frames.dirty |= changed;
                if playing {
                    if music_progress_deadline.is_some_and(|at| at <= now) {
                        surface.frames.dirty = true;
                        music_progress_deadline = None;
                    }
                    music_progress_deadline.get_or_insert(now + std::time::Duration::from_secs(1));
                } else {
                    music_progress_deadline = None;
                }
            } else {
                music_progress_deadline = None;
                if !resident && !open {
                    app.quit = true;
                }
            }
        }
        if let Some(control) = &app.timer_control {
            let (open, power, toggles) = control.take_commands();
            let failed = control.failed_notice(app.model.snapshot().timer_notice_revision);
            if open {
                app.open_bar_utility(9);
            }
            if power {
                app.open_bar_utility(3);
            }
            for output in toggles {
                app.toggle_bar(&output);
            }
            if let Some(notice) = failed {
                app.model.show_timer_notice(notice);
                if let Some(surface) = app.surfaces.get_mut(&(PREVIEW + 2)) {
                    surface.frames.dirty = true;
                }
            }
        }
        if let Some(result) = app.power_feed.as_mut().and_then(|feed| feed.take())
            && let Some(state) = app.model.power_state()
        {
            state.pending = false;
            match result {
                Ok(()) => {
                    state.status.clear();
                    if app.model.snapshot().open[3] {
                        app.dispatch(Action::Close(3));
                    }
                }
                Err(error) => {
                    eprintln!("{error}");
                    state.status = error;
                    if let Some(surface) = app.surfaces.get_mut(&(PREVIEW + 3)) {
                        surface.frames.dirty = true;
                    }
                }
            }
        }
        if let Some(picker) = app.wallpaper_picker.as_mut() {
            if let Some(state) = app.model.wallpaper_state() {
                let mut outputs: Vec<_> = app.globals.output_names.values().cloned().collect();
                outputs.sort();
                outputs.dedup();
                if state.outputs != outputs {
                    state.outputs = outputs;
                    if let Some(surface) = app.surfaces.get_mut(&WALL) {
                        surface.pressed = None;
                        surface.nav = None;
                        surface.frames.dirty = true;
                    }
                }
            }
            if let Some(update) = picker.take() {
                if let Some(state) = app.model.wallpaper_state() {
                    state.pending = false;
                    state.status = update.message;
                }
                if update.close {
                    app.dispatch(Action::Close(1));
                } else if let Some(surface) = app.surfaces.get_mut(&WALL) {
                    surface.frames.dirty = true;
                }
            }
        }
        if let Some(snapshot) = app.audio_feed.as_mut().and_then(|feed| feed.take()) {
            if app.trace {
                eprintln!(
                    "Live audio refreshed: connected={} outputs={}",
                    snapshot.connected,
                    snapshot.outputs.len()
                );
            }
            let changed = app
                .model
                .snapshot()
                .live_audio
                .as_ref()
                .and_then(|audio| audio.default)
                != snapshot.default;
            let glyph_changed =
                crate::audio::volume_glyph(app.model.snapshot().live_audio.as_ref())
                    != crate::audio::volume_glyph(Some(&snapshot));
            let icon_changed = app
                .model
                .snapshot()
                .volume_icons
                .as_ref()
                .is_some_and(|icons| {
                    icons.path(app.model.snapshot().live_audio.as_ref())
                        != icons.path(Some(&snapshot))
                });
            app.model.update_audio(snapshot);
            if glyph_changed || icon_changed {
                for (&id, surface) in &mut app.surfaces {
                    surface.frames.dirty |= surface_kind(id) == SurfaceKind::Bar;
                }
            }
            if app.model.snapshot().sound_open
                && let Some(surface) = app.surfaces.get_mut(&(PREVIEW + 6))
            {
                if changed {
                    surface.pressed = None;
                    surface.nav = None;
                }
                surface.frames.dirty = true;
            }
        }
        if let Some(snapshot) = app.tray_feed.as_mut().and_then(|feed| feed.take()) {
            if app.trace {
                eprintln!(
                    "Live tray refreshed: {} visible of {} registered items, menu={}",
                    snapshot.visible().count(),
                    snapshot.items.len(),
                    snapshot.menu.is_some()
                );
            }
            app.model.update_tray(snapshot, &app.config.bar.modules);
            if !app.model.snapshot().open[6] {
                app.menu_anchors[6] = None;
            }
            for (&id, surface) in &mut app.surfaces {
                if surface_kind(id) == SurfaceKind::Bar
                    || (id == PREVIEW + 6 && !app.model.snapshot().sound_open)
                {
                    surface.pressed = None;
                    surface.hover = None;
                    surface.nav = None;
                    surface.frames.dirty = true;
                }
            }
        }
        if let Some(feed) = app.notification_feed.as_mut()
            && let Some(notice) = feed.take()?
        {
            app.notification_suspended = false;
            let previous_height = app
                .model
                .snapshot()
                .live_notification
                .as_ref()
                .map_or(0, crate::notifications::Notice::extra_height);
            let new_height = notice
                .as_ref()
                .map(crate::notifications::Notice::extra_height);
            let animate = app.config.views[2].1.animation_ms != 0
                && app
                    .surfaces
                    .get(&(PREVIEW + 2))
                    .is_some_and(|surface| surface.window.is_some() && !surface.frames.suspended);
            app.model
                .update_notification(notice, animate, std::time::Instant::now());
            if let Some(surface) = app.surfaces.get_mut(&(PREVIEW + 2)) {
                surface.pressed = None;
                surface.hover = None;
                surface.nav = None;
                surface.frames.dirty = true;
                if let Role::Overlay(layer) = &surface.role
                    && let Some(extra_height) = new_height
                    && extra_height != previous_height
                {
                    let layout = &app.config.views[2].0;
                    layer.set_size(
                        layout.scale.pixels(layout.width),
                        layout.scale.pixels(layout.height + extra_height),
                    );
                    surface.wl.commit();
                }
            }
        }
        if app
            .model
            .advance_notification_text(std::time::Instant::now())
            && let Some(surface) = app.surfaces.get_mut(&(PREVIEW + 2))
        {
            surface.frames.dirty = true;
            if app.trace {
                eprintln!(
                    "Live notification text step: active={}",
                    app.model.snapshot().notification_text.deadline().is_some()
                );
            }
        }
        if !app.quit
            && let Some(update) = app
                .window_switcher
                .as_mut()
                .and_then(|picker| picker.refresh())
        {
            if app.trace {
                eprintln!("Window switcher refreshed to {} windows", update.rows.len());
                eprintln!(
                    "Window switcher destination: {}",
                    update.destination.as_deref().unwrap_or("unavailable")
                );
            }
            let model = app.window_model.as_mut().unwrap_or(&mut app.model);
            model.refresh_open_windows(
                update.rows,
                &update.previous_indices,
                update.destination,
                app.config.views[0].0.rows.unwrap_or(1) as usize,
            );
            let id = if app.host.is_some() { WINDOWS } else { PREVIEW };
            if let Some(surface) = app.surfaces.get_mut(&id) {
                // A refresh can change which original window a row indexes.
                surface.pressed = None;
                surface.hover = None;
                surface.nav = None;
                surface.frames.dirty = true;
            }
        }
        if let Some(timer) = &mut minute_timer
            && let Some(seconds) = timer.take()?
            && app
                .model
                .update_clock(crate::clock::Reading::local_at(seconds)?)
        {
            if app.trace {
                eprintln!("Live clock: {}", app.model.snapshot().clock.bar_label(true));
            }
            for (&id, surface) in &mut app.surfaces {
                surface.frames.dirty |=
                    matches!(surface_kind(id), SurfaceKind::Bar | SurfaceKind::Preview(4));
            }
        }
        if let Some(reading) = app.media_feed.as_mut().and_then(|feed| feed.take()) {
            let track_changed = app
                .model
                .snapshot()
                .live_media
                .as_ref()
                .is_none_or(|previous| {
                    previous.connection_generation != reading.connection_generation
                        || !previous.same_track(&reading)
                });
            if app.model.update_media(
                reading,
                app.config.bar.max_title_chars,
                app.config.theme.animation_ms != 0
                    && app
                        .config
                        .bar
                        .modules
                        .contains(&crate::config::Module::Media),
            ) {
                if app.trace
                    && let Some(reading) = &app.model.snapshot().live_media
                {
                    eprintln!(
                        "Live media refreshed: player={}, playing={}, art={}, position={}, seek={}",
                        !reading.owner.is_empty(),
                        reading.playing,
                        reading.artwork.is_some(),
                        reading.position.is_some(),
                        reading.seekable()
                    );
                }
                for (&id, surface) in &mut app.surfaces {
                    let kind = surface_kind(id);
                    surface.frames.dirty |=
                        matches!(kind, SurfaceKind::Bar | SurfaceKind::Preview(5));
                    if track_changed && kind == SurfaceKind::Preview(5) {
                        surface.pressed = None;
                        surface.hover = None;
                        surface.nav = None;
                    }
                }
            }
        }
        if app.model.advance_media_title(std::time::Instant::now()) {
            if app.trace {
                eprintln!(
                    "Live media title step: active={}",
                    app.model.snapshot().live_title.deadline().is_some()
                );
            }
            for (&id, surface) in &mut app.surfaces {
                surface.frames.dirty |= surface_kind(id) == SurfaceKind::Bar;
            }
        }
        if let Some(snapshot) = app.workspace_feed.as_mut().and_then(|feed| feed.take())
            && app.live_workspaces.as_ref() != Some(&snapshot)
        {
            if app.trace {
                eprintln!("Live workspaces refreshed: {snapshot:?}");
            }
            app.live_workspaces = Some(snapshot);
            for (&id, surface) in &mut app.surfaces {
                surface.frames.dirty |= surface_kind(id) == SurfaceKind::Bar;
            }
        }
        if let Some(log) = memory.as_mut() {
            log.sample(false);
        }
        if let Some(key) = app.keyboard.due() {
            app.on_key(key);
        }
        while let Some(a) = app.model.due(std::time::Instant::now()) {
            app.dispatch(a);
        }
        if app.quit
            && app
                .music_player
                .as_ref()
                .is_some_and(|player| player.resident() && !player.quit_requested())
        {
            app.set_keyboard_focus(None);
            app.leave();
            app.surfaces.remove(&0);
            app.quit = false;
            music_progress_deadline = None;
        }
        if app.host.is_some() {
            app.finish_host_windows(&mut queue)?;
        }
        if app.quit {
            // Read the launcher and target while its Wayland window is still mapped.
            match app
                .desktop_launcher
                .as_mut()
                .and_then(crate::desktop::Catalog::prepare_move)
            {
                Some(Ok(plan)) => break Some(plan),
                Some(Err(error)) => {
                    eprintln!("Application move unavailable: {error}");
                    app.quit = false;
                    app.model.launcher_status(error.to_string());
                    if let Some(surface) = app.surfaces.get_mut(&PREVIEW) {
                        surface.frames.dirty = true;
                    }
                }
                None => break None,
            }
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
        // The panel uses the local playback clock between player events.
        let now = std::time::Instant::now();
        let seek_expired = app.model.expire_seek(now);
        let state = app.model.snapshot();
        if state.open[5]
            && let Some(surface) = app.surfaces.get_mut(&(PREVIEW + 5))
        {
            surface.frames.dirty |=
                seek_expired || media_progress_deadline.is_some_and(|at| now >= at);
            media_progress_deadline = state
                .live_media
                .as_ref()
                .filter(|_| state.seek_preview.is_none())
                .and_then(|reading| reading.progress_deadline(now));
        } else {
            media_progress_deadline = None;
        }
        app.update_tooltip(&q, now);
        if app.draw(&q, &conn)? {
            // Rebuilt graphics resources need an initial frame even when no
            // compositor event or existing frame callback is pending.
            continue;
        }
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
                .chain(app.clipboard.deadline())
                .chain(media_progress_deadline)
                .chain(music_progress_deadline)
                .chain(
                    app.music_player
                        .as_ref()
                        .and_then(crate::music::Player::seek_deadline),
                )
                .chain(
                    app.music_player
                        .as_ref()
                        .and_then(crate::music::Player::title_deadline),
                )
                .chain(music_checkpoint_deadline)
                .chain(app.tooltip.deadline())
                .chain(app.graphics_deadline())
                .chain(presentation_deadline)
                .chain(memory.as_ref().map(|log| log.next))
                .min(),
            events::SourceFds {
                images: app.renderer.as_ref().map_or(-1, render::Renderer::image_fd),
                host: app.host.as_ref().map_or(-1, host::Host::fd),
                desktop: app
                    .workspace_feed
                    .as_ref()
                    .map_or(-1, crate::hyprland::workspaces::Feed::fd),
                windows: app
                    .window_switcher
                    .as_ref()
                    .map_or(-1, crate::hyprland::windows::Switcher::fd),
                catalog: app
                    .catalog_startup
                    .as_ref()
                    .map_or(-1, crate::desktop::CatalogStartup::fd),
                clock: minute_timer.as_ref().map_or(-1, events::MinuteTimer::fd),
                media: app.media_feed.as_ref().map_or(-1, crate::media::Feed::fd),
                notifications: app
                    .notification_feed
                    .as_ref()
                    .map_or(-1, crate::notifications::Feed::fd),
                audio: app.audio_feed.as_ref().map_or(-1, crate::audio::Feed::fd),
                timer: app.timer_control.as_ref().map_or(-1, timer::Control::fd),
                music: app
                    .music_player
                    .as_ref()
                    .map_or(-1, crate::music::Player::fd),
                music_playback: app
                    .music_player
                    .as_ref()
                    .map_or(-1, crate::music::Player::playback_fd),
                instance: app.instance.fd(),
                clipboard: app.clipboard.fd(),
                power: app.power_feed.as_ref().map_or(-1, crate::power::Feed::fd),
                wallpaper: app
                    .wallpaper_picker
                    .as_ref()
                    .map_or(-1, crate::wallpaper::Picker::fd),
                tray: app.tray_feed.as_ref().map_or(-1, crate::tray::Feed::fd),
            },
            app.model.snapshot().timer.alarm_at,
        )? {
            app.reload()
        }
    };
    if let Some(log) = memory.as_mut() {
        log.sample(true);
    }
    if let Some(player) = app.music_player.as_mut() {
        player.finish();
    }
    if let Some(switcher) = &mut app.window_switcher {
        switcher.prepare_selection()?;
    }
    app.surfaces.clear();
    conn.flush()?;
    if let Some(switcher) = app.window_switcher.take() {
        // Let Wayland process the picker closure before requesting focus.
        queue.roundtrip(&mut app)?;
        switcher.apply_selection()?;
    }
    if let Some(mut launcher) = app.desktop_launcher.take() {
        queue.roundtrip(&mut app)?;
        launcher.finish(software, application_move)?;
    }
    Ok(())
}

pub(super) fn finish_catalog(
    startup: &mut Option<crate::desktop::CatalogStartup>,
    catalog: &mut Option<crate::desktop::Catalog>,
    model: &mut MockProvider,
    rows_per_page: usize,
) -> bool {
    let Some(result) = startup
        .as_mut()
        .and_then(crate::desktop::CatalogStartup::take)
    else {
        return false;
    };
    let origin = startup.take().and_then(|job| job.origin);
    let applied = std::time::Instant::now();
    match result {
        Ok(launcher) => {
            let rows = launcher.rows();
            let web_start = launcher.web_start();
            eprintln!(
                "Application launcher loaded {} entries",
                web_start.unwrap_or(rows.len())
            );
            model.refresh_installed_apps(
                crate::desktop::RowsUpdate {
                    rows,
                    icons: launcher.icons(),
                    previous_indices: Vec::new(),
                    hidden_only: false,
                    web_start,
                },
                rows_per_page,
            );
            *catalog = Some(launcher);
            crate::startup::catalog_ready(origin, applied);
        }
        Err(error) => {
            eprintln!("Application discovery failed: {error}");
            if origin.is_some() {
                eprintln!("startup catalog=failed");
            }
            model.launcher_status("Application discovery failed".into());
        }
    }
    true
}
