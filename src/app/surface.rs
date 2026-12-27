//! Surface lifecycle, rendering coordination and live configuration.
use super::*;

impl App {
    pub(super) fn tray_popup_height(&self, config: &Config) -> u32 {
        let layout = &config.views[6].0;
        let model = self.model.snapshot();
        let content = if model.sound_open {
            crate::audio::content_height(
                model
                    .live_audio
                    .as_ref()
                    .map_or(0, |audio| audio.outputs.len()),
            )
        } else if let Some(menu) = model
            .live_tray
            .as_ref()
            .and_then(|tray| tray.menu.as_ref())
            .filter(|menu| model.tray_direct.is_none_or(|(id, _)| id == menu.item))
        {
            crate::tray::menu_content_height(menu.rows.len())
        } else {
            return layout.scale.pixels(layout.height);
        };
        let anchor = self.menu_anchors[6];
        let available = anchor
            .and_then(|anchor| self.globals.output_names.get(&anchor.output))
            .and_then(|output| self.live_workspaces.as_ref()?.usable_height(output))
            .unwrap_or(768);
        let top = anchor
            .map_or(
                layout.scale.signed(layout.margin as i32 + layout.y_offset),
                |anchor| anchor.placement(&config.bar, layout).top,
            )
            .max(0) as u32;
        let cap = available
            .saturating_sub(top + layout.scale.pixels(8))
            .max(layout.scale.pixels(112));
        let head = if layout.title || layout.show_close {
            46
        } else {
            0
        };
        (((content + 2 * layout.padding + head) as f32 * layout.scale.factor()).ceil() as u32)
            .min(cap)
    }
    pub(super) fn tray_menu_capacity(&self) -> usize {
        let layout = &self.config.views[6].0;
        let height = self
            .surfaces
            .get(&(PREVIEW + 6))
            .map_or(self.tray_popup_height(&self.config), |surface| {
                surface.height.max(1) as u32
            });
        let rows = self
            .model
            .snapshot()
            .live_tray
            .as_ref()
            .and_then(|tray| tray.menu.as_ref())
            .map_or(0, |menu| menu.rows.len());
        let head = if layout.title || layout.show_close {
            46
        } else {
            0
        };
        crate::tray::menu_capacity(
            (layout.scale.base(height as f32) as u32).saturating_sub(2 * layout.padding + head),
            rows,
        )
    }
    fn surface_scale(&self, config: &Config, id: Id) -> Scale {
        match surface_kind(id) {
            SurfaceKind::Bar => config.bar.scale,
            SurfaceKind::Tooltip => config.views[6].0.scale,
            SurfaceKind::Lab => {
                let layout = &config.views[10].0;
                if self.music_player.is_some() {
                    layout.music_scale.unwrap_or(layout.scale)
                } else if self.editor.is_some() {
                    layout.editor_scale.unwrap_or(layout.scale)
                } else {
                    layout.scale
                }
            }
            SurfaceKind::Preview(i) => config.views[i].0.scale,
        }
    }

    pub(super) fn bring_to_front(&mut self, id: Id) {
        let Some(surface) = self.surfaces.get(&id) else {
            return;
        };
        if matches!(surface.role, Role::Overlay(_)) {
            // Layer surfaces belong to an output. Let the next draw recreate
            // the role on the compositor's current output with the same model.
            self.surfaces.remove(&id);
            return;
        }
        let app_id = if id == WINDOWS {
            crate::hyprland::windows::APP_ID.into()
        } else if id == 0 && self.music_player.is_some() {
            crate::music::APP_ID.into()
        } else if id == 0 && self.editor.is_some() {
            "hyprshell.theme".into()
        } else {
            let index = if id == 0 { 10 } else { (id - PREVIEW) as usize };
            window_identity(
                &self.config.views[index].0,
                index,
                "",
                self.model.snapshot().launcher_source,
                self.wallpaper_picker.is_some(),
            )
            .0
        };
        self.window_requests.reopen(app_id);
    }

    pub(super) fn create(&mut self, id: Id, q: &Q) {
        let tray_height = (id == PREVIEW + 6).then(|| self.tray_popup_height(&self.config));
        let ui_scale = self.surface_scale(&self.config, id);
        let g = &self.globals;
        let wl = g.compositor.as_ref().unwrap().create_surface(q, id);
        let slot = id.saturating_sub(PREVIEW) as usize;
        let (role, width, height) = if id == TOOLTIP {
            let display = self.tooltip.display.as_ref().expect("tooltip display");
            let shell = g.shell.as_ref().expect("layer-shell required");
            let surface = shell.get_layer_surface(
                &wl,
                g.outputs.get(&display.anchor.output),
                layers::Layer::Overlay,
                "hyprshell-tray-tooltip".into(),
                q,
                id,
            );
            surface.set_keyboard_interactivity(layer::KeyboardInteractivity::None);
            surface.set_anchor(layer::Anchor::Top | layer::Anchor::Left);
            surface.set_exclusive_zone(0);
            display.configure(&surface);
            // Empty input region lets pointer events pass through the tooltip.
            let region = g.compositor.as_ref().unwrap().create_region(q, ());
            wl.set_input_region(Some(&region));
            region.destroy();
            (
                Role::Overlay(surface),
                display.placement.width as i32,
                display.height as i32,
            )
        } else if id >= PREVIEW
            && !(slot == 1 && self.wallpaper_picker.is_some())
            && !(slot == 0
                && self.model.snapshot().launcher_source != crate::state::LauncherSource::Demo)
            && let Some(shell) = g.shell.as_ref()
            && self.config.views[slot].0.position != Position::Window
            && (self.config.views[slot].0.position != Position::Bar
                || self.menu_anchors[slot].is_some())
        {
            let index = slot;
            let layout = &self.config.views[index].0;
            let anchor = self.menu_anchors[index];
            let b = shell.get_layer_surface(
                &wl,
                anchor.and_then(|v| g.outputs.get(&v.output)),
                layers::Layer::Overlay,
                layout
                    .namespace
                    .clone()
                    .unwrap_or_else(|| format!("hyprshell-{}", FILES[index])),
                q,
                id,
            );
            overlay_geometry(
                &b,
                layout,
                anchor.map(|a| a.placement(&self.config.bar, layout)),
            );
            if let Some(height) = tray_height {
                b.set_size(
                    anchor.map_or(layout.scale.pixels(layout.width), |anchor| {
                        anchor.placement(&self.config.bar, layout).width
                    }),
                    height,
                );
            }
            let extra_height = if index == 2 {
                self.model
                    .snapshot()
                    .live_notification
                    .as_ref()
                    .map_or(0, crate::notifications::Notice::extra_height)
            } else {
                0
            };
            if extra_height != 0 {
                b.set_size(
                    layout.scale.pixels(layout.width),
                    layout.scale.pixels(layout.height + extra_height),
                );
            }
            if index != 2 && b.version() >= 4 {
                b.set_keyboard_interactivity(layer::KeyboardInteractivity::OnDemand);
            }
            let (w, h) = layout.dimensions();
            (
                Role::Overlay(b),
                w,
                tray_height.map_or(h + layout.scale.pixels(extra_height) as i32, |height| {
                    height as i32
                }),
            )
        } else if id == 0 || id == WINDOWS || id >= PREVIEW {
            let x =
                g.wm.as_ref()
                    .expect("xdg-shell required")
                    .get_xdg_surface(&wl, q, id);
            let top = x.get_toplevel(q, id);
            let (title, key, w, h) = if id == WINDOWS {
                let (w, h) = self.config.views[0].0.dimensions();
                ("Window switcher", 0, w, h)
            } else if id == 0 && self.music_player.is_some() {
                (
                    "Music Player",
                    10,
                    ui_scale.signed(crate::music::WIDTH),
                    ui_scale.signed(crate::music::HEIGHT),
                )
            } else if id == 0 && self.editor.is_some() {
                (
                    "Theme editor",
                    10,
                    ui_scale.signed(880),
                    ui_scale.signed(668),
                )
            } else if id == 0 {
                {
                    let (w, h) = self.config.views[10].0.dimensions();
                    ("Rendering playground", 10, w, h)
                }
            } else {
                let i = (id - PREVIEW) as usize;
                let (w, h) = self.config.views[i].0.dimensions();
                (NAMES[i], i, w, h)
            };
            if id == WINDOWS {
                top.set_app_id(crate::hyprland::windows::APP_ID.into());
                top.set_title("Shell Lab • Window switcher".into());
                top.set_min_size(ui_scale.signed(160), ui_scale.signed(80));
            } else if id == 0 && self.music_player.is_some() {
                top.set_title(title.into());
                top.set_app_id(crate::music::APP_ID.into());
                top.set_min_size(ui_scale.signed(780), ui_scale.signed(540));
            } else if id == 0 && self.editor.is_some() {
                top.set_title(title.into());
                top.set_app_id("hyprshell.theme".into());
                top.set_min_size(ui_scale.signed(660), ui_scale.signed(501));
            } else {
                set_identity(
                    &top,
                    &self.config.views[key].0,
                    key,
                    title,
                    self.model.snapshot().launcher_source,
                    self.wallpaper_picker.is_some(),
                );
                top.set_min_size(ui_scale.signed(160), ui_scale.signed(80));
            }
            (
                Role::Lab(x, top),
                w,
                tray_height.map_or(h, |height| height as i32),
            )
        } else {
            let b = g.shell.as_ref().unwrap().get_layer_surface(
                &wl,
                Some(&g.outputs[&id]),
                layers::Layer::Top,
                self.config
                    .bar
                    .namespace
                    .clone()
                    .unwrap_or_else(|| "hyprshell-bar".into()),
                q,
                id,
            );
            b.set_anchor(layer::Anchor::Top | layer::Anchor::Left | layer::Anchor::Right);

            geometry(&b, &self.config.bar);
            (
                Role::Bar(b),
                0,
                ui_scale.pixels(self.config.bar.height) as i32,
            )
        };
        let (viewport, fraction) = match (&g.viewporter, &g.fractions) {
            (Some(v), Some(f)) => (
                Some(v.get_viewport(&wl, q, ())),
                Some(f.get_fractional_scale(&wl, q, id)),
            ),
            _ => (None, None),
        };
        wl.commit();
        if self.profile_startup {
            crate::startup::stage("surface_request");
        }
        self.surfaces.insert(
            id,
            Surface {
                wl,
                role,
                viewport,
                fraction,
                width,
                height,
                requested_tray_height: tray_height,
                scale: 1.,
                ui_scale,
                managed: false,
                ready: false,
                frames: pacing::Frames::default(),
                graphics_retry: None,
                stats: diagnostics::Stats::default(),
                waiting_images: false,
                window: None,
                scene: Scene::default(),
                nav: None,
                hover: None,
                pressed: None,
            },
        );
    }
    pub(super) fn graphics_deadline(&self) -> Option<std::time::Instant> {
        self.surfaces
            .values()
            .filter(|s| s.ready && s.frames.drawable() && s.width > 0 && s.height > 0)
            .filter_map(|s| s.graphics_retry.map(|retry| retry.at))
            .min()
    }

    fn recover_surface(&mut self, id: Id, q: &Q, error: egl::Error) -> Result<(), egl::Error> {
        let retry = GraphicsRetry::next(
            self.surfaces.get(&id).and_then(|s| s.graphics_retry),
            std::time::Instant::now(),
        );
        // A permanently broken standalone window should exit instead of
        // leaving an invisible application retrying forever.
        if !self.bars
            && (id == 0 || self.standalone.is_some_and(|i| id == PREVIEW + i as u32))
            && retry.failures >= 3
        {
            return Err(error);
        }
        eprintln!(
            "EGL surface recovery for {} id={id}, attempt {}: {error}",
            surface_name(id),
            retry.failures
        );
        if self.keyboard_focus == Some(id) {
            self.set_keyboard_focus(None);
        }
        if self.focus == Some(id) {
            self.leave();
        }
        // Discard the failed role and its uncommitted damage/frame callback.
        // Other surfaces keep their existing context and GPU resources.
        self.surfaces.remove(&id);
        self.create(id, q);
        if let Some(surface) = self.surfaces.get_mut(&id) {
            surface.graphics_retry = Some(retry);
        }
        Ok(())
    }

    fn recover_context(&mut self, conn: &Connection, error: egl::Error) -> Result<(), egl::Error> {
        let now = std::time::Instant::now();
        // Repeated resets in rapid succession indicate an unusable graphics
        // device. Report the error and exit cleanly instead of spinning.
        if self
            .last_graphics_reset
            .is_some_and(|previous| now.duration_since(previous).as_secs() < 5)
        {
            return Err(error);
        }
        self.last_graphics_reset = Some(now);
        eprintln!("EGL shared context recovery: {error}");
        self.renderer.take();
        // Release every EGL window before terminating the old display. Keep
        // compositor roles, geometry and the application model intact.
        for surface in self.surfaces.values_mut() {
            surface.window.take();
            surface.frames.invalidate();
            surface.waiting_images = false;
            surface.scene = Scene::default();
            surface.pressed = None;
            surface.hover = None;
            surface.nav = None;
        }
        self.display.take();
        self.display = Some(egl::Display::new(Some(conn.clone()))?);
        eprintln!("EGL shared context rebuilt");
        Ok(())
    }

    pub(super) fn toggle_bar(&mut self, output: &str) {
        let Some(id) = self.globals.output_names.iter().find_map(|(&id, name)| {
            (name == output && self.globals.outputs.contains_key(&id)).then_some(id)
        }) else {
            eprintln!("Cannot toggle bar: output {output} unavailable");
            return;
        };
        if self.hidden_bars.remove(&id) {
            eprintln!("Bar restored on {output}");
            // The normal draw pass recreates the layer with current settings.
            return;
        }
        self.hidden_bars.insert(id);
        if self.focus == Some(id) {
            self.leave();
            self.clear_tooltip();
        }
        self.close_output_menus(id);
        // Destroying the layer releases its exclusive zone and its input region.
        self.surfaces.remove(&id);
        eprintln!("Bar hidden on {output}");
    }

    pub(super) fn draw(
        &mut self,
        q: &Q,
        conn: &Connection,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let tray_height = self.tray_popup_height(&self.config);
        if let Some(surface) = self.surfaces.get_mut(&(PREVIEW + 6))
            && surface.requested_tray_height != Some(tray_height)
        {
            surface.requested_tray_height = Some(tray_height);
            if let Role::Overlay(layer) = &surface.role {
                let layout = &self.config.views[6].0;
                let width = self.menu_anchors[6]
                    .map_or(layout.scale.pixels(layout.width), |anchor| {
                        anchor.placement(&self.config.bar, layout).width
                    });
                layer.set_size(width, tray_height);
                surface.wl.commit();
            } else if !surface.managed {
                surface.height = tray_height as i32;
            }
            surface.frames.dirty = true;
        }
        for i in 0..10 {
            let id = PREVIEW + i;
            let notification_available = i != 2
                || self.notification_feed.is_none()
                || (!self.notification_suspended && !self.globals.outputs.is_empty());
            if !notification_available
                && self.model.snapshot().notification_text.deadline().is_some()
            {
                self.model.settle_notification_text();
            }
            if self.model.snapshot().open[i as usize]
                && self.globals.wm.is_some()
                && notification_available
            {
                if !self.surfaces.contains_key(&id) {
                    self.create(id, q)
                }
            } else if self.surfaces.remove(&id).is_some() && self.focus == Some(id) {
                self.focus = None
            }
        }
        if self.bars {
            let missing: Vec<_> = self
                .globals
                .outputs
                .keys()
                .filter(|k| {
                    !self.surfaces.contains_key(*k)
                        && !self.globals.closed.contains(*k)
                        && !self.hidden_bars.contains(*k)
                })
                .copied()
                .collect();
            for id in missing {
                self.create(id, q)
            }
        }
        self.sync_dismiss_layers(q);
        let lab_scale = self.surface_scale(&self.config, 0);
        let mut moved = [false; 10];
        let mut failures = Vec::new();
        let display = self.display.as_ref().ok_or("EGL display missing")?;
        for (&id, s) in &mut self.surfaces {
            if !s.ready
                || !s.frames.drawable()
                || s.width <= 0
                || s.height <= 0
                || s.graphics_retry
                    .is_some_and(|retry| std::time::Instant::now() < retry.at)
            {
                continue;
            }
            let name = if id == 0 && self.music_player.is_some() {
                "music"
            } else {
                surface_name(id)
            };
            if self.trace {
                eprintln!("begin {name} id={id}");
            }
            let started = std::time::Instant::now();
            let (w, h) = (
                (s.width as f32 * s.scale).round() as i32,
                (s.height as f32 * s.scale).round() as i32,
            );
            if let Some(v) = &s.viewport {
                v.set_destination(s.width, s.height)
            } else {
                s.wl.set_buffer_scale(s.scale as i32)
            }
            let window = if let Some(window) = s.window.as_mut() {
                Ok(window)
            } else {
                display
                    .window(&s.wl, w, h)
                    .map(|window| s.window.insert(window))
            };
            let window = match window.and_then(|window| {
                window.current(w, h)?;
                Ok(window)
            }) {
                Ok(window) => window,
                Err(error) => {
                    let shared_failure = error.recovery() != egl::Recovery::Surface;
                    failures.push((id, error));
                    if shared_failure {
                        break;
                    }
                    continue;
                }
            };
            if self.profile_startup {
                crate::startup::stage("egl_surface");
            }
            let renderer = if let Some(renderer) = self.renderer.as_mut() {
                renderer
            } else {
                let mut renderer =
                    render::Renderer::with_fonts(self.software, self.startup_fonts.take())?;
                // Use a catalog completed during renderer initialization
                // without waiting on a slow discovery or database read.
                runtime::finish_catalog(
                    &mut self.catalog_startup,
                    &mut self.desktop_launcher,
                    &mut self.model,
                    self.config.views[0].0.rows.unwrap_or(1) as usize,
                );
                if self.wallpaper_picker.is_some() {
                    renderer.preload_wallpapers(&self.model.snapshot().wallpapers);
                }
                self.renderer.insert(renderer)
            };
            if id == 0
                && let Some(e) = self.editor.as_mut()
            {
                renderer.load_editor_fonts(e);
            }
            let view = View {
                config: &self.config,
                model: if id == WINDOWS {
                    self.window_model
                        .as_ref()
                        .expect("window switcher model")
                        .snapshot()
                } else {
                    self.model.snapshot()
                },
                hover: s.hover,
                pressed: s.pressed,
            };
            let surface = surface_kind(id);
            s.ui_scale = match surface {
                SurfaceKind::Lab => lab_scale,
                SurfaceKind::Bar => self.config.bar.scale,
                SurfaceKind::Tooltip => self.config.views[6].0.scale,
                SurfaceKind::Preview(i) => self.config.views[i].0.scale,
            };
            let size = (
                s.ui_scale.base(s.width as f32),
                s.ui_scale.base(s.height as f32),
            );
            let theme = if self.music_player.is_some() {
                &self.config.shared_theme
            } else {
                surface.theme(&self.config)
            };
            let mut build = |v: View<'_>| {
                if let Some(player) = &self.music_player {
                    return player.scene(
                        size.0,
                        size.1,
                        theme,
                        crate::widgets::Pointer {
                            hover: v.hover,
                            pressed: v.pressed,
                        },
                        self.keyboard_focus == Some(id),
                    );
                }
                if surface == SurfaceKind::Tooltip {
                    return self
                        .tooltip
                        .display
                        .as_ref()
                        .expect("tooltip display")
                        .scene(size, theme);
                }
                if id == 0
                    && let Some(editor) = &self.editor
                {
                    return editor.scene(
                        size,
                        v.hover,
                        v.pressed,
                        theme,
                        |text, size, font, bold| renderer.measure(text, size, font, bold),
                    );
                }
                if surface == SurfaceKind::Bar
                    && let Some(snapshot) = &self.live_workspaces
                {
                    let labels = self
                        .globals
                        .output_names
                        .get(&id)
                        .and_then(|name| snapshot.labels(name));
                    return v.live_bar(size.0, size.1, labels, |text, size, font, bold| {
                        renderer.measure(text, size, font, bold)
                    });
                }
                surface.build(&v, size, |text, size, font, bold| {
                    renderer.measure(text, size, font, bold)
                })
            };
            s.scene = build(view);
            // A configuration edit or resize can move a target under a stationary pointer.
            let mut rehit = false;
            if self.focus == Some(id)
                && s.nav.is_none()
                && !Self::suppressed(self.suppress_hover, id)
            {
                let target = s.scene.hit(
                    s.ui_scale.base(self.pointer_xy.0),
                    s.ui_scale.base(self.pointer_xy.1),
                );
                rehit = s.hover != target;
                s.hover = target;
            }
            if rehit {
                let updated = View {
                    hover: s.hover,
                    ..view
                };
                s.scene = build(updated);
            }
            if self.keyboard_focus == Some(id)
                && let Some(target) = s.nav
                && !s.scene.focus_ring(target, theme.foreground)
            {
                s.nav = None;
            }
            self.debug.annotate(&mut s.scene, size, s.hover, &s.stats);
            s.scene.apply_scale(s.ui_scale);
            if matches!(surface, SurfaceKind::Bar) {
                for (index, slot) in self.menu_anchors.iter_mut().enumerate() {
                    if let Some(old) = *slot
                        && old.output == id
                        && let Some(anchor) = match old.tray_item {
                            _ if old.sound_center.is_some() => {
                                bar_menu::Anchor::read_sound(id, &s.scene, s.width, s.height)
                            }
                            Some((item, _)) => bar_menu::Anchor::read_tray_item(
                                id, item, &s.scene, s.width, s.height,
                            ),
                            None => bar_menu::Anchor::read(id, index, &s.scene, s.width, s.height),
                        }
                        && old != anchor
                    {
                        let layout = &self.config.views[index].0;
                        moved[index] = old.placement(&self.config.bar, layout)
                            != anchor.placement(&self.config.bar, layout);
                        *slot = Some(anchor);
                    }
                }
            }
            if self.profile_startup {
                crate::startup::stage("scene");
            }
            renderer.draw(&s.scene.paint, w, h, s.scale, &theme.font);
            if self.profile_startup {
                crate::startup::stage("first_draw");
            }
            s.waiting_images = renderer.waiting;
            s.wl.damage_buffer(0, 0, w, h);
            if id == 0 && self.trace && self.music_player.is_none() {
                eprintln!(
                    "playground {w}x{h}, animating={} {}",
                    s.scene.animating,
                    self.model.snapshot().samples()
                );
            }
            // eglSwapBuffers performs the commit. Request the callback first.
            self.frame_token = self.frame_token.wrapping_add(1);
            s.wl.frame(q, (id, self.frame_token));
            if let Some(presentation) = &self.globals.presentation {
                presentation.feedback(&s.wl, q, self.frame_token);
            }
            let swap_start = std::time::Instant::now();
            if let Err(error) = window.swap() {
                let shared_failure = error.recovery() != egl::Recovery::Surface;
                failures.push((id, error));
                if shared_failure {
                    break;
                }
                continue;
            }
            if self.profile_startup {
                self.profile_startup = false;
                if self.globals.presentation.is_some() {
                    self.globals.presentation_start = Some(crate::startup::finish());
                } else {
                    crate::startup::finish();
                    eprintln!("startup presentation=unavailable");
                }
            }
            s.frames.submitted(self.frame_token);
            if s.graphics_retry.take().is_some() {
                eprintln!("EGL surface recovered: {name} id={id}");
            }
            let elapsed = started.elapsed();
            if self.debug.render {
                s.stats.frames += 1;
                s.stats.ms = elapsed.as_secs_f32() * 1000.;
                s.stats.calls = renderer.calls;
                (s.stats.glyphs, s.stats.textures) = renderer.counts();
                eprintln!(
                    "render {} #{} {}x{} {:.3}ms swap={:?} draws={} glyphs={} textures={}",
                    name,
                    s.stats.frames,
                    w,
                    h,
                    s.stats.ms,
                    swap_start.elapsed(),
                    s.stats.calls,
                    s.stats.glyphs,
                    s.stats.textures
                );
            }
            if self.trace || elapsed.as_millis() >= 100 {
                eprintln!(
                    "frame {} id={id} total={elapsed:?} swap={:?}",
                    name,
                    swap_start.elapsed()
                );
            }
        }
        for (id, error) in failures {
            match error.recovery() {
                egl::Recovery::Surface => self.recover_surface(id, q, error)?,
                egl::Recovery::Context => {
                    self.recover_context(conn, error)?;
                    return Ok(true);
                }
                egl::Recovery::Fatal => return Err(error.into()),
            }
        }
        // Only commit new margins when the measured position changes.
        for (index, changed) in moved.into_iter().enumerate() {
            if changed
                && let Some(anchor) = self.menu_anchors[index]
                && let Some(s) = self.surfaces.get(&(PREVIEW + index as u32))
                && let Role::Overlay(layer) = &s.role
            {
                let layout = &self.config.views[index].0;
                overlay_geometry(
                    layer,
                    layout,
                    Some(anchor.placement(&self.config.bar, layout)),
                );
                if index == 6 {
                    layer.set_size(
                        anchor.placement(&self.config.bar, layout).width,
                        tray_height,
                    );
                }
                s.wl.commit();
            }
        }
        Ok(false)
    }
    pub(super) fn reload(&mut self) {
        let candidate = Config::read();
        // Keep the draft and its original file snapshots intact for conflict detection.
        if self.host.is_none() && (self.editor.is_some() || self.music_player.is_some()) {
            // Refresh the window frame and controls, but never replace the in-memory draft.
            if let Ok(c) = candidate {
                if let Some(editor) = &mut self.editor {
                    editor.reload_bar();
                }
                let old_scale = self.surface_scale(&self.config, 0);
                let new_scale = self.surface_scale(&c, 0);
                let mut resize = Vec::new();
                if let Some(s) = self.surfaces.get_mut(&0) {
                    if old_scale != new_scale {
                        let (app_id, w, h, min_w, min_h) = if self.music_player.is_some() {
                            (
                                crate::music::APP_ID,
                                crate::music::WIDTH,
                                crate::music::HEIGHT,
                                780,
                                540,
                            )
                        } else {
                            ("hyprshell.theme", 880, 668, 660, 501)
                        };
                        resize.push((app_id.into(), (new_scale.signed(w), new_scale.signed(h))));
                        if let Role::Lab(_, top) = &s.role {
                            top.set_min_size(new_scale.signed(min_w), new_scale.signed(min_h));
                        }
                        if !s.managed {
                            (s.width, s.height) = (new_scale.signed(w), new_scale.signed(h));
                        }
                    }
                    s.frames.dirty = true;
                }
                self.config = c;
                self.window_requests.request(resize);
                eprintln!("Configuration reloaded");
            } else if let Err(e) = candidate {
                eprintln!("Reload rejected, keeping last configuration. {e}");
            }
            return;
        }
        match candidate {
            Err(e) => eprintln!("Reload rejected, keeping last configuration. {e}"),
            Ok(c) => {
                self.clear_tooltip();
                if let Some(editor) = &mut self.editor {
                    editor.reload_bar();
                }
                if c.bar.modules != self.config.bar.modules
                    && let Some(tray) = self.model.snapshot().live_tray.clone()
                {
                    self.model.update_tray(tray, &c.bar.modules);
                    if !self.model.snapshot().open[6] {
                        self.menu_anchors[6] = None;
                        if let Some(feed) = &self.tray_feed {
                            feed.request(crate::tray::Intent::MenuClose);
                        }
                    }
                }
                if c.bar.max_title_chars != self.config.bar.max_title_chars
                    || c.theme.animation_ms == 0
                    || !c.bar.modules.contains(&crate::config::Module::Media)
                {
                    self.model.settle_media_title(c.bar.max_title_chars);
                }
                if c.views[2].1.animation_ms == 0 {
                    self.model.settle_notification_text();
                }
                // Role changes require a fresh wl_surface. Keep the mock model alive.
                if self.globals.shell.is_some() {
                    for index in 0..10 {
                        let bar_changed = (c.views[index].0.position == Position::Bar)
                            != (self.config.views[index].0.position == Position::Bar);
                        if bar_changed {
                            self.menu_anchors[index] = None;
                        }
                        if bar_changed
                            || c.views[index].0.namespace != self.config.views[index].0.namespace
                            || (c.views[index].0.position == Position::Window)
                                != (self.config.views[index].0.position == Position::Window)
                        {
                            let id = PREVIEW + index as u32;
                            if self.keyboard_focus == Some(id) {
                                self.set_keyboard_focus(None);
                            }
                            self.surfaces.remove(&id);
                            if self.focus == Some(id) {
                                self.focus = None
                            }
                        }
                    }
                }
                if c.bar.namespace != self.config.bar.namespace {
                    self.surfaces.retain(|_, s| !matches!(s.role, Role::Bar(_)));
                    if self
                        .focus
                        .is_some_and(|id| !self.surfaces.contains_key(&id))
                    {
                        self.focus = None;
                    }
                }
                let tray_height = self.tray_popup_height(&c);
                let mut resize = Vec::new();
                for (&id, s) in &mut self.surfaces {
                    if let Role::Lab(_, top) = &s.role {
                        if id == 0 && self.editor.is_some() {
                            let scale = c.views[10].0.editor_scale.unwrap_or(c.views[10].0.scale);
                            top.set_min_size(scale.signed(660), scale.signed(501));
                            if s.ui_scale != scale {
                                resize.push((
                                    "hyprshell.theme".into(),
                                    (scale.signed(880), scale.signed(668)),
                                ));
                                if !s.managed {
                                    (s.width, s.height) = (scale.signed(880), scale.signed(668));
                                }
                            }
                            s.frames.dirty = true;
                            continue;
                        }
                        let (i, title) = if id == 0 {
                            (10, "Rendering playground")
                        } else if id == WINDOWS {
                            (0, "Window switcher")
                        } else {
                            let i = (id - PREVIEW) as usize;
                            (i, NAMES[i])
                        };
                        let layout = &c.views[i].0;
                        let source = if id == WINDOWS {
                            crate::state::LauncherSource::Windows
                        } else {
                            self.model.snapshot().launcher_source
                        };
                        set_identity(
                            top,
                            layout,
                            i,
                            title,
                            source,
                            self.wallpaper_picker.is_some(),
                        );
                        if layout.scale != self.config.views[i].0.scale {
                            top.set_min_size(layout.scale.signed(160), layout.scale.signed(80));
                            let (app_id, _) = window_identity(
                                layout,
                                i,
                                title,
                                source,
                                self.wallpaper_picker.is_some(),
                            );
                            resize.push((app_id, layout.dimensions()));
                        }
                        if !s.managed && layout.dimensions() != self.config.views[i].0.dimensions()
                        {
                            (s.width, s.height) = layout.dimensions();
                        }
                    }
                    if let Role::Overlay(layer) = &s.role {
                        let index = (id - PREVIEW) as usize;
                        let layout = &c.views[index].0;
                        overlay_geometry(
                            layer,
                            layout,
                            self.menu_anchors[index].map(|v| v.placement(&c.bar, layout)),
                        );
                        if index == 6 {
                            layer.set_size(
                                self.menu_anchors[6]
                                    .map_or(layout.scale.pixels(layout.width), |anchor| {
                                        anchor.placement(&c.bar, layout).width
                                    }),
                                tray_height,
                            );
                            s.requested_tray_height = Some(tray_height);
                        }
                        if index == 2
                            && let Some(notice) = &self.model.snapshot().live_notification
                        {
                            layer.set_size(
                                layout.scale.pixels(layout.width),
                                layout.scale.pixels(layout.height + notice.extra_height()),
                            );
                        }
                        s.wl.commit();
                    }
                    if let Role::Bar(b) = &s.role
                        && (c.bar.height, c.bar.margin, c.bar.reserve_space, c.bar.scale)
                            != (
                                self.config.bar.height,
                                self.config.bar.margin,
                                self.config.bar.reserve_space,
                                self.config.bar.scale,
                            )
                    {
                        geometry(b, &c.bar);
                        s.wl.commit();
                    }
                    s.hover = None;
                    s.pressed = None;
                    s.frames.dirty = true;
                }
                self.config = c;
                self.window_requests.request(resize);
                self.model.fit_search(self.rows());
                let (cols, rows) = self.grid();
                self.model.fit_grid(cols, rows);
                eprintln!("Configuration reloaded");
            }
        }
    }
}
