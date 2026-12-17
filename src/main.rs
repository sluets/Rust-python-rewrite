mod bar_menu;
mod config;
mod editor;
mod egl;
mod events;
mod images;
mod input;
mod keyboard;
mod layout;
mod tools;
use input::Key;
mod diagnostics;
mod mock;
mod motion;
mod pacing;
mod render;
mod state;
mod ui;
mod widgets;
use config::{Bar, Config, FILES, Layout, Position};
use mock::MockProvider;
use state::Action;
use widgets::Scene;

use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};
use ui::*;
use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle, WEnum, delegate_noop,
    protocol::{
        wl_callback, wl_compositor, wl_keyboard, wl_output, wl_pointer, wl_registry, wl_seat,
        wl_surface,
    },
};
use wayland_protocols::{
    wp::{
        cursor_shape::v1::client::{
            wp_cursor_shape_device_v1 as cursor, wp_cursor_shape_manager_v1 as cursors,
        },
        fractional_scale::v1::client::{
            wp_fractional_scale_manager_v1 as fraction_manager, wp_fractional_scale_v1 as fraction,
        },
        viewporter::client::{wp_viewport, wp_viewporter},
    },
    xdg::shell::client::{xdg_surface, xdg_toplevel, xdg_wm_base},
};
use wayland_protocols_wlr::layer_shell::v1::client::{
    zwlr_layer_shell_v1 as layers, zwlr_layer_surface_v1 as layer,
};
type Q = QueueHandle<App>;
type Id = u32; // Registry global name for each output. Zero is the playground.
// Keep the mock surfaces separate from compositor output names.
const WALL: Id = PREVIEW + 1;
const PREVIEW: Id = u32::MAX - 9;
enum Role {
    Overlay(layer::ZwlrLayerSurfaceV1),
    Lab(xdg_surface::XdgSurface, xdg_toplevel::XdgToplevel),
    Bar(layer::ZwlrLayerSurfaceV1),
}
struct Surface {
    wl: wl_surface::WlSurface,
    role: Role,
    window: Option<egl::Window>,
    viewport: Option<wp_viewport::WpViewport>,
    fraction: Option<fraction::WpFractionalScaleV1>,
    width: i32,
    height: i32,
    scale: f32,
    managed: bool,
    ready: bool,
    frames: pacing::Frames,
    stats: diagnostics::Stats,
    waiting_images: bool,
    scene: Scene,
    nav: Option<Action>,
    hover: Option<Action>,
    pressed: Option<Action>,
}
impl Drop for Surface {
    fn drop(&mut self) {
        self.window.take();
        if let Some(f) = &self.fraction {
            f.destroy()
        }
        if let Some(v) = &self.viewport {
            v.destroy()
        }
        match &self.role {
            Role::Lab(x, t) => {
                t.destroy();
                x.destroy()
            }
            Role::Bar(b) | Role::Overlay(b) => b.destroy(),
        }
        self.wl.destroy();
    }
}
fn overlay_geometry(
    surface: &layer::ZwlrLayerSurfaceV1,
    l: &Layout,
    placement: Option<bar_menu::Placement>,
) {
    if let Some(p) = placement {
        surface.set_anchor(layer::Anchor::Top | layer::Anchor::Left);
        surface.set_margin(p.top, 0, 0, p.left);
        surface.set_size(p.width, l.height);
        surface.set_exclusive_zone(0);
        return;
    }
    use layer::Anchor as A;
    let anchor = match l.position {
        Position::TopLeft => A::Top | A::Left,
        Position::TopRight => A::Top | A::Right,
        Position::BottomLeft => A::Bottom | A::Left,
        Position::BottomRight => A::Bottom | A::Right,
        _ => A::empty(),
    };
    let m = l.margin as i32;
    surface.set_anchor(anchor);
    surface.set_margin(
        m + l.y_offset,
        m - l.x_offset,
        m - l.y_offset,
        m + l.x_offset,
    );
    surface.set_size(l.width, l.height);
    surface.set_exclusive_zone(0);
}
fn geometry(b: &layer::ZwlrLayerSurfaceV1, c: &Bar) {
    b.set_exclusive_zone(if c.reserve_space { c.height as i32 } else { 0 });
    b.set_size(0, c.height);
    b.set_margin(c.margin, c.margin, 0, c.margin);
}
#[derive(Default)]
struct Globals {
    compositor: Option<wl_compositor::WlCompositor>,
    wm: Option<xdg_wm_base::XdgWmBase>,
    shell: Option<layers::ZwlrLayerShellV1>,
    outputs: HashMap<Id, wl_output::WlOutput>,
    closed: HashSet<Id>,
    fractions: Option<fraction_manager::WpFractionalScaleManagerV1>,
    viewporter: Option<wp_viewporter::WpViewporter>,
    cursors: Option<cursors::WpCursorShapeManagerV1>,
    cursor: Option<cursor::WpCursorShapeDeviceV1>,
    pointer: Option<wl_pointer::WlPointer>,
    keyboard: Option<wl_keyboard::WlKeyboard>,
    seat: Option<(u32, wl_seat::WlSeat)>,
}
struct App {
    surfaces: HashMap<Id, Surface>,
    globals: Globals,
    display: Rc<egl::Display>,
    renderer: Option<render::Renderer>,
    config: Config,
    model: MockProvider,
    menu_anchors: [Option<bar_menu::Anchor>; 10],
    pointer_xy: (f32, f32),
    focus: Option<Id>,
    keyboard_focus: Option<Id>,
    keyboard: keyboard::Keyboard,
    editor: Option<editor::ThemeEditor>,
    standalone: Option<usize>,
    suppress_hover: [bool; 2],
    wheel: f64,
    bars: bool,
    debug: diagnostics::DebugOptions,
    frame_token: u64,
    trace: bool,
    software: bool,
    quit: bool,
}
fn surface_name(id: Id) -> &'static str {
    match surface_kind(id) {
        SurfaceKind::Bar => "bar",
        SurfaceKind::Lab => "playground",
        SurfaceKind::Preview(i) => FILES[i],
    }
}
fn surface_kind(id: Id) -> SurfaceKind {
    match id {
        0 => SurfaceKind::Lab,
        PREVIEW.. => SurfaceKind::Preview((id - PREVIEW) as usize),
        _ => SurfaceKind::Bar,
    }
}
impl App {
    fn create(&mut self, id: Id, q: &Q) {
        let g = &self.globals;
        let wl = g.compositor.as_ref().unwrap().create_surface(q, id);
        let slot = id.saturating_sub(PREVIEW) as usize;
        let (role, width, height) = if id >= PREVIEW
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
            if index != 2 && b.version() >= 4 {
                b.set_keyboard_interactivity(layer::KeyboardInteractivity::OnDemand);
            }
            let (w, h) = layout.dimensions();
            (Role::Overlay(b), w, h)
        } else if id == 0 || id >= PREVIEW {
            let x =
                g.wm.as_ref()
                    .expect("xdg-shell required")
                    .get_xdg_surface(&wl, q, id);
            let top = x.get_toplevel(q, id);
            let (title, key, w, h) = if self.editor.is_some() {
                ("Theme editor", 10, 880, 668)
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
            if self.editor.is_some() {
                top.set_title(title.into());
                top.set_app_id("hyprshell.theme".into());
                top.set_min_size(660, 501);
            } else {
                set_identity(&top, &self.config.views[key].0, key, title);
                top.set_min_size(160, 80);
            }
            (Role::Lab(x, top), w, h)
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
            (Role::Bar(b), 0, self.config.bar.height as i32)
        };
        let (viewport, fraction) = match (&g.viewporter, &g.fractions) {
            (Some(v), Some(f)) => (
                Some(v.get_viewport(&wl, q, ())),
                Some(f.get_fractional_scale(&wl, q, id)),
            ),
            _ => (None, None),
        };
        wl.commit();
        self.surfaces.insert(
            id,
            Surface {
                wl,
                role,
                viewport,
                fraction,
                width,
                height,
                scale: 1.,
                managed: false,
                ready: false,
                frames: pacing::Frames::default(),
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
    fn draw(&mut self, q: &Q) {
        for i in 0..10 {
            let id = PREVIEW + i;
            if self.model.snapshot().open[i as usize] && self.globals.wm.is_some() {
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
                .filter(|k| !self.surfaces.contains_key(*k) && !self.globals.closed.contains(*k))
                .copied()
                .collect();
            for id in missing {
                self.create(id, q)
            }
        }
        let mut moved = [false; 10];
        for (&id, s) in &mut self.surfaces {
            if !s.ready || !s.frames.drawable() || s.width <= 0 || s.height <= 0 {
                continue;
            }
            if self.trace {
                eprintln!("begin {} id={id}", surface_name(id));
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
            let window = s
                .window
                .get_or_insert_with(|| self.display.window(&s.wl, w, h));
            window.current(w, h);
            let renderer = self
                .renderer
                .get_or_insert_with(|| render::Renderer::new(self.software));
            if let Some(e) = self.editor.as_mut() {
                renderer.load_editor_fonts(e);
            }
            let view = View {
                config: &self.config,
                model: self.model.snapshot(),
                hover: s.hover,
                pressed: s.pressed,
            };
            let size = (s.width as f32, s.height as f32);
            let surface = surface_kind(id);
            let mut build = |v: View<'_>| {
                if let Some(editor) = &self.editor {
                    return editor.scene(size, v.hover, v.pressed, surface.theme(&self.config));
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
                let target = s.scene.hit(self.pointer_xy.0, self.pointer_xy.1);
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
            if matches!(surface, SurfaceKind::Bar) {
                for (index, slot) in self.menu_anchors.iter_mut().enumerate() {
                    if let Some(old) = *slot
                        && old.output == id
                        && let Some(anchor) =
                            bar_menu::Anchor::read(id, index, &s.scene, s.width, s.height)
                        && old != anchor
                    {
                        let layout = &self.config.views[index].0;
                        moved[index] = old.placement(&self.config.bar, layout)
                            != anchor.placement(&self.config.bar, layout);
                        *slot = Some(anchor);
                    }
                }
            }
            let theme = surface.theme(&self.config);
            if self.keyboard_focus == Some(id)
                && let Some(target) = s.nav
                && !s.scene.focus_ring(target, theme.foreground)
            {
                s.nav = None;
            }
            self.debug.annotate(&mut s.scene, size, s.hover, &s.stats);
            renderer.draw(&s.scene.paint, w, h, s.scale, &theme.font);
            s.waiting_images = renderer.waiting;
            s.wl.damage_buffer(0, 0, w, h);
            if id == 0 && self.trace {
                eprintln!(
                    "playground {w}x{h}, animating={} {}",
                    s.scene.animating,
                    self.model.snapshot().samples()
                );
            }
            // eglSwapBuffers performs the commit. Request the callback first.
            self.frame_token = self.frame_token.wrapping_add(1);
            s.wl.frame(q, (id, self.frame_token));
            s.frames.submitted(self.frame_token);
            let swap_start = std::time::Instant::now();
            window.swap();
            let elapsed = started.elapsed();
            if self.debug.render {
                s.stats.frames += 1;
                s.stats.ms = elapsed.as_secs_f32() * 1000.;
                s.stats.calls = renderer.calls;
                (s.stats.glyphs, s.stats.textures) = renderer.counts();
                eprintln!(
                    "render {} #{} {}x{} {:.3}ms swap={:?} draws={} glyphs={} textures={}",
                    surface_name(id),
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
                    surface_name(id),
                    swap_start.elapsed()
                );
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
                s.wl.commit();
            }
        }
    }
    fn rows(&self) -> usize {
        self.config.views[0].0.rows.unwrap_or(1) as usize
    }
    fn set_keyboard_focus(&mut self, id: Option<Id>) {
        if id.is_none()
            && let Some(e) = self.editor.as_mut()
            && e.in_menu()
        {
            e.click(editor::Control::Dismiss);
        }
        if self.keyboard_focus == Some(PREVIEW + 6)
            && id != self.keyboard_focus
            && self.model.snapshot().menu.is_some()
        {
            self.dispatch(Action::Menu(None));
        }
        self.keyboard.cancel();
        for key in [self.keyboard_focus, id].into_iter().flatten() {
            if let Some(surface) = self.surfaces.get_mut(&key) {
                surface.frames.dirty = true;
            }
        }
        self.keyboard_focus = id;
        self.model.focus_search(id == Some(PREVIEW));
        if let Some(s) = self.surfaces.get_mut(&PREVIEW) {
            s.frames.dirty = true;
        }
    }
    fn grid(&self) -> (usize, usize) {
        let l = &self.config.views[1].0;
        (l.columns.unwrap() as usize, l.rows.unwrap() as usize)
    }
    fn suppressed(flags: [bool; 2], id: Id) -> bool {
        (PREVIEW..=WALL).contains(&id) && flags[(id - PREVIEW) as usize]
    }
    fn suppress_pointer(&mut self, id: Id) {
        self.suppress_hover[(id - PREVIEW) as usize] = true;
        if let Some(s) = self.surfaces.get_mut(&id) {
            s.hover = None;
            s.pressed = None;
            s.frames.dirty = true;
        }
    }
    fn on_key(&mut self, key: Key) {
        let Some(id) = self.keyboard_focus else {
            return;
        };
        let Some(s) = self.surfaces.get_mut(&id) else {
            return;
        };
        if let Some(editor) = self.editor.as_mut() {
            if editor.typing() {
                editor.key(key);
                s.frames.dirty = true;
                return;
            }
            if key == Key::Escape {
                self.quit = editor.click(editor::Control::Close);
                s.frames.dirty = true;
                return;
            }
            if !matches!(key, Key::Tab(_) | Key::Enter | Key::Text(' ')) {
                return;
            }
        }
        if id == PREVIEW + 9 && self.model.snapshot().timer.editor.is_some() {
            s.nav = None;
            self.dispatch(Action::Time(crate::tools::Tool::Type(key)));
            return;
        }
        if let Key::Tab(reverse) = key {
            s.nav = s.scene.traverse(s.nav, reverse);
            s.frames.dirty = true;
            s.hover = None;
            if let Some(a) = s.nav {
                self.model.point_at(Some(a));
                if matches!(id, PREVIEW | WALL) {
                    self.suppress_pointer(id);
                }
            }
            return;
        }
        if let Some(target) = s.nav {
            let m = self.model.snapshot();
            let delta = if key == Key::Left { -5 } else { 5 };
            match (target, key) {
                (Action::Seek(_), Key::Left | Key::Right) => {
                    self.dispatch(Action::Seek(m.seconds.saturating_add_signed(delta)));
                    return;
                }
                (Action::Level(_), Key::Left | Key::Right) => {
                    self.dispatch(Action::Level(m.level.saturating_add_signed(delta)));
                    return;
                }
                (Action::Seek(_) | Action::Level(_), Key::Enter | Key::Text(' ')) => return,
                (_, Key::Enter | Key::Text(' ')) => {
                    if matches!(target, Action::Menu(Some(_))) {
                        s.nav = Some(Action::Command(0));
                    }
                    self.dispatch(target);
                    if matches!(target, Action::Menu(Some(_))) {
                        self.dispatch(Action::HighlightCommand(0));
                    }
                    if matches!(target, Action::Choose(1, _)) {
                        self.dispatch(Action::Close(1));
                    }
                    return;
                }
                _ => {
                    s.nav = None;
                    s.frames.dirty = true;
                }
            }
        }
        match self.keyboard_focus {
            Some(id) if id == PREVIEW + 8 && key != Key::Escape => {
                let op = match key {
                    Key::Text(c) if "0123456789.+-*/=".contains(c) => c,
                    Key::Text('c' | 'C') | Key::Clear | Key::Delete => 'C',
                    Key::Text('%') => '%',
                    Key::Enter => '=',
                    Key::Backspace => '←',
                    _ => return,
                };
                self.dispatch(Action::Calc(op));
            }
            Some(PREVIEW) => {
                self.suppress_pointer(PREVIEW);
                if let Some(action) = self.model.search_key(key, self.rows()) {
                    self.dispatch(action);
                }
            }
            Some(WALL) if key != Key::Escape => {
                self.suppress_pointer(WALL);
                if key == Key::Enter {
                    self.dispatch(Action::Choose(1, self.model.snapshot().selected[1]));
                    self.dispatch(Action::Close(1));
                } else {
                    let (cols, rows) = self.grid();
                    self.model.move_grid(key, cols, rows);
                }
            }
            Some(id) if id == PREVIEW + 6 => {
                if let Some(action) = self.model.tray_key(key) {
                    self.dispatch(action);
                }
            }
            Some(id) if id == PREVIEW + 4 && matches!(key, Key::Right | Key::Left) => {
                self.dispatch(Action::Month(if key == Key::Right { 1 } else { -1 }))
            }
            Some(id) if id > PREVIEW && key == Key::Escape => {
                self.dispatch(Action::Close((id - PREVIEW) as usize))
            }
            _ => (),
        }
    }
    fn scroll_view(&mut self, value: f64) {
        if let Some(s) = self.focus.and_then(|id| self.surfaces.get_mut(&id)) {
            s.frames.dirty |= s.nav.take().is_some();
        }
        if let Some(e) = self.editor.as_mut()
            && e.in_menu()
        {
            self.wheel += value;
            let steps = (self.wheel / 10.).trunc();
            self.wheel -= steps * 10.;
            e.scroll_menu(steps as isize);
            if let Some(s) = self.surfaces.get_mut(&0) {
                s.frames.dirty = true;
            }
            return;
        }
        if self.focus == Some(0) && self.model.snapshot().page == 1 {
            self.wheel += value;
            let steps = (self.wheel / 10.).trunc();
            if steps != 0. {
                self.wheel -= steps * 10.;
                self.dispatch(Action::ScrollSamples(steps as isize));
            }
            return;
        }
        let Some(id @ (PREVIEW | WALL)) = self.focus else {
            return;
        };
        if !self.model.snapshot().open[(id - PREVIEW) as usize] {
            return;
        }
        self.wheel += value;
        let steps = (self.wheel / 10.).trunc();
        if steps != 0. {
            self.wheel -= steps * 10.;
            self.suppress_pointer(id);
            if id == WALL {
                let (cols, rows) = self.grid();
                self.model.scroll_grid(steps as isize, cols, rows);
            } else {
                self.model.scroll(steps as isize, self.rows());
            }
        }
    }
    fn bar_click(&mut self, button: Action, right: bool) {
        let Some(action) = bar_menu::click(button, right, self.config.bar.left_click_menus) else {
            return;
        };
        if let Action::Toggle(index @ 4..=6) = action
            && self.config.views[index].0.position == Position::Bar
            && let Some(output) = self.focus
            && let Some(bar) = self.surfaces.get(&output)
            && let Some(anchor) =
                bar_menu::Anchor::read(output, index, &bar.scene, bar.width, bar.height)
        {
            // An existing layer cannot be moved between outputs. Recreate it there.
            if self.model.snapshot().open[index]
                && self.menu_anchors[index].is_none_or(|old| old.output != output)
            {
                self.close_preview(PREVIEW + index as u32);
            }
            if !self.model.snapshot().open[index] {
                self.menu_anchors[index] = Some(anchor);
                if self.debug.input {
                    eprintln!(
                        "{} output={output} {:?}",
                        FILES[index],
                        anchor.placement(&self.config.bar, &self.config.views[index].0)
                    );
                }
            }
        }
        self.dispatch(action);
    }
    fn close_output_menus(&mut self, output: Id) {
        for index in 4..=6 {
            if self.menu_anchors[index].is_some_and(|a| a.output == output) {
                self.close_preview(PREVIEW + index as u32);
            }
        }
    }
    fn close_preview(&mut self, id: Id) {
        self.dispatch(Action::Close((id - PREVIEW) as usize));
        self.surfaces.remove(&id);
        if self.focus == Some(id) {
            self.focus = None
        }
    }
    fn dispatch(&mut self, action: Action) {
        if let Some(editor) = self.editor.as_mut() {
            if let Action::Theme(control) = action {
                self.quit = editor.click(control);
                if let Some(s) = self.surfaces.get_mut(&0) {
                    s.frames.dirty = true;
                }
            }
            return;
        }
        if matches!(action, Action::Menu(None) | Action::Command(_))
            && let Some(icon) = self.model.snapshot().menu
            && self.keyboard_focus == Some(PREVIEW + 6)
            && let Some(s) = self.surfaces.get_mut(&(PREVIEW + 6))
        {
            s.nav = Some(Action::Menu(Some(icon)));
        }
        if self.debug.input {
            eprintln!(
                "input action={action:?} focus={:?}",
                self.focus.map(surface_name)
            );
        }
        // Avoid repainting the bar, lab and notification on each stopwatch tick.
        let before = self.model.snapshot();
        let old_timer = before.timer.bar_state();
        let old_notice = before.timer_notice.clone();
        self.model.activate_timed(
            action,
            self.config.views[10].1.animation_ms,
            self.config.views[7].1.animation_ms,
        );
        if self.standalone == Some(0) && !self.model.snapshot().open[0] {
            self.standalone = (8..10).find(|i| self.model.snapshot().open[*i]).or(Some(0));
        }
        if self
            .standalone
            .is_some_and(|i| !self.model.snapshot().open[i])
        {
            self.quit = true;
        }
        for i in 0..2 {
            if !self.model.snapshot().open[i] {
                self.suppress_hover[i] = false;
            }
        }
        if let Some(id) = self.keyboard_focus
            && id >= PREVIEW
            && !self.model.snapshot().open[(id - PREVIEW) as usize]
        {
            self.set_keyboard_focus(None);
        }
        let now = self.model.snapshot();
        for index in 4..=6 {
            if !now.open[index] {
                self.menu_anchors[index] = None;
            }
        }
        let timer_changed = old_timer != now.timer.bar_state();
        let notice_changed = old_notice != now.timer_notice;
        for (&id, s) in &mut self.surfaces {
            let kind = surface_kind(id);
            s.frames.dirty |= kind.affected_by(action)
                || (timer_changed && kind == SurfaceKind::Bar)
                || (notice_changed && matches!(kind, SurfaceKind::Lab | SurfaceKind::Preview(2)));
        }
    }
    fn reload(&mut self) {
        // Keep the draft and its original file snapshots intact for conflict detection.
        if self.editor.is_some() {
            // Refresh the window frame and controls, but never replace the in-memory draft.
            if let Ok(c) = Config::read() {
                self.config = c;
                if let Some(s) = self.surfaces.get_mut(&0) {
                    s.frames.dirty = true;
                }
            }
            return;
        }
        match Config::read() {
            Err(e) => eprintln!("Reload rejected, keeping last configuration. {e}"),
            Ok(c) => {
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
                for (&id, s) in &mut self.surfaces {
                    if let Role::Lab(_, top) = &s.role {
                        let (i, title) = if id == 0 {
                            (10, "Rendering playground")
                        } else {
                            let i = (id - PREVIEW) as usize;
                            (i, NAMES[i])
                        };
                        let layout = &c.views[i].0;
                        set_identity(top, layout, i, title);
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
                        s.wl.commit();
                    }
                    if let Role::Bar(b) = &s.role
                        && (c.bar.height, c.bar.margin, c.bar.reserve_space)
                            != (
                                self.config.bar.height,
                                self.config.bar.margin,
                                self.config.bar.reserve_space,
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
                self.model.fit_search(self.rows());
                let (cols, rows) = self.grid();
                self.model.fit_grid(cols, rows);
                eprintln!("Configuration reloaded");
            }
        }
    }
    fn motion(&mut self, x: f64, y: f64, moved: bool) {
        let moved = moved && (x as f32, y as f32) != self.pointer_xy;
        self.pointer_xy = (x as f32, y as f32);
        if let Some(id) = self.focus
            && Self::suppressed(self.suppress_hover, id)
        {
            if !moved {
                return;
            }
            self.suppress_hover[(id - PREVIEW) as usize] = false;
        }
        if let Some(s) = self.focus.and_then(|id| self.surfaces.get_mut(&id)) {
            if !moved && s.nav.is_some() {
                return;
            }
            let next = s.scene.hit(x as f32, y as f32);
            if self.debug.input && next != s.hover {
                eprintln!("pointer {x:.1},{y:.1} target={next:?}");
            }
            let previous = self.model.snapshot().selected[1];
            let old_command = self.model.snapshot().highlighted;
            if moved {
                s.frames.dirty |= s.nav.take().is_some();
                self.model.point_at(next);
            }
            s.frames.dirty |= old_command != self.model.snapshot().highlighted
                || next != s.hover
                || (moved && matches!(next, Some(Action::Choose(1, id)) if id != previous));
            s.hover = next;
            if let (
                Some(Action::Theme(editor::Control::Channel(i, _))),
                Some(Action::Theme(editor::Control::Channel(j, _))),
            ) = (s.pressed, next)
                && i == j
                && s.pressed != next
            {
                s.pressed = next;
                if let Some(a) = next {
                    self.dispatch(a)
                }
                return;
            }
            if matches!(
                (s.pressed, next),
                (Some(Action::Level(_)), Some(Action::Level(_)))
                    | (Some(Action::Seek(_)), Some(Action::Seek(_)))
            ) && s.pressed != next
            {
                s.pressed = next;
                if let Some(a) = next {
                    self.dispatch(a);
                }
            }
        }
    }
    fn leave(&mut self) {
        self.wheel = 0.;
        if let Some(s) = self.focus.take().and_then(|id| self.surfaces.get_mut(&id)) {
            s.hover = None;
            s.pressed = None;
            s.frames.dirty = true
        }
    }
}
// Keep generated protocol boilerplate out of the event handlers.
macro_rules! handler{
 ($module:ident,$ty:ident,$data:ty,|$app:ident,$object:ident,$event:ident,$id:ident,$q:ident|$body:block)=>{
 impl Dispatch<$module::$ty,$data> for App{
 fn event($app:&mut Self,$object:&$module::$ty,$event:$module::Event,$id:&$data,_:&Connection,$q:&Q)$body
 }
 }}
delegate_noop!(App: ignore wl_compositor::WlCompositor);
delegate_noop!(App: ignore layers::ZwlrLayerShellV1);
delegate_noop!(App: ignore fraction_manager::WpFractionalScaleManagerV1);
delegate_noop!(App: ignore wp_viewporter::WpViewporter);
delegate_noop!(App: ignore wp_viewport::WpViewport);
delegate_noop!(App: ignore cursors::WpCursorShapeManagerV1);
delegate_noop!(App: ignore cursor::WpCursorShapeDeviceV1);
handler!(wl_registry, WlRegistry, (), |a, r, e, _id, q| {
    let g = &mut a.globals;
    match e {
        wl_registry::Event::Global {
            name,
            interface,
            version,
        } => match interface.as_str() {
            "wl_compositor" if version >= 4 => {
                g.compositor = Some(r.bind(name, version.min(6), q, ()))
            }
            "wl_output" => {
                g.outputs
                    .insert(name, r.bind(name, version.min(4), q, name));
            }
            "xdg_wm_base" => g.wm = Some(r.bind(name, version.min(6), q, ())),
            "zwlr_layer_shell_v1" => g.shell = Some(r.bind(name, version.min(4), q, ())),
            "wl_seat" if version >= 5 && g.seat.is_none() => {
                g.seat = Some((name, r.bind::<wl_seat::WlSeat, _, _>(name, 5, q, ())));
            }
            "wp_viewporter" => g.viewporter = Some(r.bind(name, 1, q, ())),
            "wp_fractional_scale_manager_v1" => g.fractions = Some(r.bind(name, 1, q, ())),
            "wp_cursor_shape_manager_v1" => g.cursors = Some(r.bind(name, 1, q, ())),
            _ => (),
        },
        wl_registry::Event::GlobalRemove { name } => {
            if g.seat.as_ref().is_some_and(|(n, _)| *n == name) {
                if let Some(k) = g.keyboard.take() {
                    k.release()
                }
                if let Some(c) = g.cursor.take() {
                    c.destroy()
                }
                if let Some(p) = g.pointer.take() {
                    p.release()
                }
                if let Some((_, seat)) = g.seat.take() {
                    seat.release()
                }
                a.leave();
                a.set_keyboard_focus(None);
                a.keyboard = Default::default();
                return;
            }
            if let Some(out) = g.outputs.remove(&name) {
                a.surfaces.remove(&name);
                g.closed.remove(&name);
                if a.focus == Some(name) {
                    a.focus = None
                }
                if out.version() >= 3 {
                    out.release()
                }
                a.close_output_menus(name);
            }
        }
        _ => (),
    }
});
handler!(wl_output, WlOutput, Id, |a, _o, e, id, _q| {
    if let wl_output::Event::Scale { factor } = e
        && let Some(s) = a.surfaces.get_mut(id)
        && s.viewport.is_none()
        && s.wl.version() < 6
    {
        s.scale = factor as f32;
        s.frames.dirty = true;
    }
});
handler!(wl_surface, WlSurface, Id, |a, _o, e, id, _q| {
    if let wl_surface::Event::PreferredBufferScale { factor } = e
        && let Some(s) = a.surfaces.get_mut(id)
        && s.viewport.is_none()
    {
        s.scale = factor as f32;
        s.frames.dirty = true;
    }
});
handler!(fraction, WpFractionalScaleV1, Id, |a, _o, e, id, _q| {
    if let fraction::Event::PreferredScale { scale } = e
        && let Some(s) = a.surfaces.get_mut(id)
    {
        s.scale = scale as f32 / 120.;
        s.frames.dirty = true;
    }
});
handler!(xdg_wm_base, XdgWmBase, (), |a, o, e, _id, _q| {
    if let xdg_wm_base::Event::Ping { serial } = e {
        o.pong(serial);
        if a.trace {
            eprintln!("Wayland ping answered {serial}");
        }
    }
});
handler!(xdg_surface, XdgSurface, Id, |a, o, e, id, _q| {
    if let xdg_surface::Event::Configure { serial } = e
        && let Some(s) = a.surfaces.get_mut(id)
        && matches!(&s.role,Role::Lab(x,_) if x==o)
    {
        o.ack_configure(serial);
        s.ready = true;
        s.frames.dirty = true;
    }
});
handler!(xdg_toplevel, XdgToplevel, Id, |a, o, e, id, _q| {
    if !matches!(a.surfaces.get(id).map(|s|&s.role),Some(Role::Lab(_,top)) if top==o) {
        return;
    }
    match e {
        xdg_toplevel::Event::Configure {
            width,
            height,
            states,
        } => {
            if let Some(s) = a.surfaces.get_mut(id) {
                s.managed = managed(&states);
                let suspended = states.chunks_exact(4).any(|b| {
                    u32::from_ne_bytes(b.try_into().unwrap())
                        == xdg_toplevel::State::Suspended as u32
                });
                if a.trace && suspended != s.frames.suspended {
                    eprintln!("surface {:?} suspended={suspended}", surface_name(*id));
                }
                s.frames.suspended = suspended;
                if width > 0 {
                    s.width = width
                }
                if height > 0 {
                    s.height = height
                }
            }
        }
        xdg_toplevel::Event::Close => {
            if *id == 0 {
                if a.editor.is_some() {
                    a.dispatch(Action::Theme(editor::Control::Close))
                } else {
                    a.quit = true
                }
            } else {
                a.close_preview(*id)
            }
        }
        _ => (),
    }
});
handler!(layer, ZwlrLayerSurfaceV1, Id, |a, o, e, id, _q| {
    if !matches!(a.surfaces.get(id).map(|s|&s.role),Some(Role::Bar(layer)|Role::Overlay(layer)) if layer==o)
    {
        return;
    }
    match e {
        layer::Event::Configure {
            serial,
            width,
            height,
        } => {
            o.ack_configure(serial);
            let s = a.surfaces.get_mut(id).unwrap();
            if *id >= PREVIEW {
                s.width = if width == 0 {
                    a.config.views[(*id - PREVIEW) as usize].0.width as i32
                } else {
                    width as i32
                };
                s.height = if height == 0 {
                    a.config.views[(*id - PREVIEW) as usize].0.height as i32
                } else {
                    height as i32
                };
                s.ready = true;
                s.frames.dirty = true;
                return;
            }
            s.width = if width == 0 { 1024 } else { width as i32 };
            s.height = if height == 0 {
                a.config.bar.height as i32
            } else {
                height as i32
            };
            s.ready = true;
            s.frames.dirty = true;
        }
        layer::Event::Closed => {
            if *id >= PREVIEW {
                a.close_preview(*id);
                return;
            }
            a.surfaces.remove(id);
            a.globals.closed.insert(*id);
            a.close_output_menus(*id);
            if a.focus == Some(*id) {
                a.focus = None
            }
        }
        _ => (),
    }
});
handler!(wl_callback, WlCallback, (Id, u64), |a, _o, _e, data, _q| {
    if let Some(s) = a.surfaces.get_mut(&data.0) {
        s.frames.completed(data.1, s.scene.animating);
    }
});
handler!(wl_seat, WlSeat, (), |a, seat, e, _id, q| {
    if !a
        .globals
        .seat
        .as_ref()
        .is_some_and(|(_, current)| current == seat)
    {
        return;
    }
    if let wl_seat::Event::Capabilities {
        capabilities: WEnum::Value(c),
    } = e
    {
        if c.contains(wl_seat::Capability::Keyboard) {
            if a.globals.keyboard.is_none() {
                a.globals.keyboard = Some(seat.get_keyboard(q, ()));
            }
        } else if let Some(k) = a.globals.keyboard.take() {
            k.release();
            a.set_keyboard_focus(None);
            a.keyboard = Default::default();
        }
        if c.contains(wl_seat::Capability::Pointer) {
            if a.globals.pointer.is_none() {
                let p = seat.get_pointer(q, ());
                a.globals.cursor = a.globals.cursors.as_ref().map(|m| m.get_pointer(&p, q, ()));
                a.globals.pointer = Some(p);
            }
        } else {
            a.leave();
            if let Some(c) = a.globals.cursor.take() {
                c.destroy()
            }
            if let Some(p) = a.globals.pointer.take() {
                p.release()
            }
        }
    }
});
handler!(wl_keyboard, WlKeyboard, (), |a, k, e, _id, _q| {
    if a.globals.keyboard.as_ref() != Some(k) {
        return;
    }
    use wl_keyboard::Event;
    match e {
        Event::Keymap {
            format: WEnum::Value(wl_keyboard::KeymapFormat::XkbV1),
            fd,
            size,
        } => a.keyboard.keymap(fd, size),
        Event::Keymap { .. } => a.keyboard = Default::default(),
        Event::Enter { surface, .. } => {
            let id = surface
                .data::<Id>()
                .copied()
                .filter(|id| a.surfaces.get(id).is_some_and(|s| s.wl == surface));
            a.set_keyboard_focus(id);
        }
        Event::Leave { surface, .. } => {
            if a.keyboard_focus
                .and_then(|id| a.surfaces.get(&id))
                .is_some_and(|s| s.wl == surface)
            {
                a.set_keyboard_focus(None);
            }
        }
        Event::Modifiers {
            mods_depressed,
            mods_latched,
            mods_locked,
            group,
            ..
        } => a
            .keyboard
            .modifiers(mods_depressed, mods_latched, mods_locked, group),
        Event::RepeatInfo { rate, delay } => a.keyboard.settings(rate, delay),
        Event::Key {
            key,
            state: WEnum::Value(wl_keyboard::KeyState::Released),
            ..
        } => a.keyboard.release(key),
        Event::Key {
            key,
            state: WEnum::Value(wl_keyboard::KeyState::Pressed),
            ..
        } if a.keyboard_focus.is_some_and(|id| id == 0 || id >= PREVIEW) => {
            if let Some(event) = a.keyboard.press(key) {
                if !matches!(a.keyboard_focus, Some(PREVIEW | WALL)) {
                    a.keyboard.cancel();
                }
                a.on_key(event);
            }
        }
        _ => (),
    }
});
handler!(wl_pointer, WlPointer, (), |a, pointer, e, _id, _q| {
    if a.globals.pointer.as_ref() != Some(pointer) {
        return;
    }
    match e {
        wl_pointer::Event::Enter {
            serial,
            surface,
            surface_x,
            surface_y,
        } => {
            a.leave();
            a.focus = surface.data::<Id>().copied();
            if let Some(c) = &a.globals.cursor {
                c.set_shape(serial, cursor::Shape::Default)
            }
            a.motion(surface_x, surface_y, false);
        }
        wl_pointer::Event::Motion {
            surface_x,
            surface_y,
            ..
        } => a.motion(surface_x, surface_y, true),
        wl_pointer::Event::Axis {
            axis: WEnum::Value(wl_pointer::Axis::VerticalScroll),
            value,
            ..
        } => a.scroll_view(value),
        wl_pointer::Event::Leave { .. } => a.leave(),
        wl_pointer::Event::Button {
            button: 0x111,
            state: WEnum::Value(wl_pointer::ButtonState::Pressed),
            ..
        } if a.bars
            && a.focus
                .is_some_and(|id| matches!(surface_kind(id), SurfaceKind::Bar)) =>
        {
            if let Some(action) = a
                .focus
                .and_then(|id| a.surfaces.get(&id))
                .and_then(|s| s.scene.hit(a.pointer_xy.0, a.pointer_xy.1))
            {
                a.bar_click(action, true)
            }
        }
        wl_pointer::Event::Button {
            button: 0x111,
            state: WEnum::Value(wl_pointer::ButtonState::Pressed),
            ..
        } if a.focus == Some(PREVIEW + 6) => {
            if let Some(surface) = a.surfaces.get(&(PREVIEW + 6)) {
                let action = match surface.scene.hit(a.pointer_xy.0, a.pointer_xy.1) {
                    Some(Action::Menu(i)) => Action::Menu(i),
                    _ => Action::Menu(None),
                };
                a.dispatch(action);
            }
        }
        wl_pointer::Event::Button {
            button: 0x110,
            state: WEnum::Value(state),
            ..
        } => {
            if let Some(s) = a.focus.and_then(|id| a.surfaces.get_mut(&id)) {
                s.frames.dirty = true;
                if state == wl_pointer::ButtonState::Pressed {
                    s.nav = None;
                    s.hover = s.scene.hit(a.pointer_xy.0, a.pointer_xy.1);
                    if s.hover.is_none()
                        && let Some(e) = a.editor.as_mut()
                        && e.typing()
                    {
                        e.click(editor::Control::Dismiss);
                    }
                    if let Some(id @ (PREVIEW | WALL)) = a.focus
                        && a.suppress_hover[(id - PREVIEW) as usize]
                    {
                        a.suppress_hover[(id - PREVIEW) as usize] = false;
                    }
                    a.model.point_at(s.hover);
                    s.pressed = s.hover
                } else if let Some(action) = s.pressed.take()
                    && Some(action) == s.scene.hit(a.pointer_xy.0, a.pointer_xy.1)
                {
                    if matches!(s.role, Role::Bar(_)) {
                        a.bar_click(action, false)
                    } else {
                        a.dispatch(action);
                    }
                }
            }
        }
        _ => (),
    }
});
fn main() -> Result<(), Box<dyn std::error::Error>> {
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

fn set_identity(top: &xdg_toplevel::XdgToplevel, l: &Layout, i: usize, title: &str) {
    top.set_app_id(
        l.app_id
            .clone()
            .unwrap_or_else(|| format!("hyprshell.{}", FILES[i])),
    );
    top.set_title(
        l.window_title
            .clone()
            .unwrap_or_else(|| format!("Shell Lab • {title}")),
    );
}
// xdg-shell sends native-endian u32 states. Leave maximized, fullscreen,
// interactive resize and tiled dimensions under compositor control.
fn managed(states: &[u8]) -> bool {
    states
        .chunks_exact(4)
        .any(|b| matches!(u32::from_ne_bytes(b.try_into().unwrap()),1..=3|5..=8))
}

#[test]
fn compositor_sizing_states() {
    assert!(!managed(&4u32.to_ne_bytes()));
    for state in [1u32, 2, 3, 5, 6, 7, 8] {
        assert!(managed(&state.to_ne_bytes()));
    }
}
