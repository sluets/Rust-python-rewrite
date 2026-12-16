mod egl;
mod events;
mod render;
mod ui;

use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};
use ui::*;
use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle, WEnum, delegate_noop,
    protocol::{
        wl_callback, wl_compositor, wl_output, wl_pointer, wl_registry, wl_seat, wl_surface,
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
// Keep the four mock surfaces separate from compositor output names.
const PREVIEW: Id = u32::MAX - 3;
enum Role {
    Notice(layer::ZwlrLayerSurfaceV1),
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
    ready: bool,
    dirty: bool,
    pending: bool,
    scene: Scene,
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
            Role::Bar(b) | Role::Notice(b) => b.destroy(),
        }
        self.wl.destroy();
    }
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
}
struct App {
    surfaces: HashMap<Id, Surface>,
    globals: Globals,
    display: Rc<egl::Display>,
    renderer: Option<render::Renderer>,
    config: Config,
    model: Model,
    focus: Option<Id>,
    bars: bool,
    software: bool,
    quit: bool,
}
impl App {
    fn create(&mut self, id: Id, q: &Q) {
        let g = &self.globals;
        let wl = g.compositor.as_ref().unwrap().create_surface(q, id);
        let (role, width, height) = if id == PREVIEW + 2 && g.shell.is_some() {
            let b = g.shell.as_ref().unwrap().get_layer_surface(
                &wl,
                None,
                layers::Layer::Overlay,
                "shell-lab-dev2-notifications".into(),
                q,
                id,
            );
            let (w, h) = SIZES[2];
            b.set_anchor(layer::Anchor::Top | layer::Anchor::Right);
            b.set_margin(20, 20, 0, 0);
            b.set_size(w as u32, h as u32);
            b.set_exclusive_zone(0);
            (Role::Notice(b), w, h)
        } else if id == 0 || id >= PREVIEW {
            let x =
                g.wm.as_ref()
                    .expect("xdg-shell required")
                    .get_xdg_surface(&wl, q, id);
            let top = x.get_toplevel(q, id);
            let (title, key, w, h) = if id == 0 {
                ("Rendering playground", "lab", 780, 560)
            } else {
                let i = (id - PREVIEW) as usize;
                let (w, h) = SIZES[i];
                (
                    NAMES[i],
                    ["launcher", "wallpaper", "notifications", "power"][i],
                    w,
                    h,
                )
            };
            top.set_app_id(format!("org.shelllab.dev2.{key}"));
            top.set_title(format!("Shell Lab • {title}"));
            top.set_min_size(w / 2, h / 2);
            (Role::Lab(x, top), w, h)
        } else {
            let b = g.shell.as_ref().unwrap().get_layer_surface(
                &wl,
                Some(&g.outputs[&id]),
                layers::Layer::Top,
                "shell-lab-dev2".into(),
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
                ready: false,
                dirty: true,
                pending: false,
                window: None,
                scene: Scene::default(),
                hover: None,
                pressed: None,
            },
        );
    }
    fn draw(&mut self, q: &Q) {
        for i in 0..4 {
            let id = PREVIEW + i;
            if self.model.open[i as usize] && self.globals.wm.is_some() {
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
        for (&id, s) in &mut self.surfaces {
            if !s.ready || !s.dirty || s.width <= 0 || s.height <= 0 {
                continue;
            }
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
            let view = View {
                config: &self.config,
                model: &self.model,
                hover: s.hover,
                pressed: s.pressed,
            };
            let size = (s.width as f32, s.height as f32);
            s.scene = if id == 0 {
                view.lab(size.0, size.1)
            } else if id >= PREVIEW {
                view.preview((id - PREVIEW) as usize, size.0, size.1)
            } else {
                view.bar(size.0, size.1)
            };
            renderer.draw(&s.scene, w, h, s.scale, &self.config.theme.font);
            // Input always redraws. Only ongoing animation needs a frame callback.
            if s.scene.animating && !s.pending {
                s.wl.frame(q, id);
                s.pending = true;
            }
            s.dirty = false;
            window.swap();
        }
    }
    fn close_preview(&mut self, id: Id) {
        self.model.open[(id - PREVIEW) as usize] = false;
        self.surfaces.remove(&id);
        if self.focus == Some(id) {
            self.focus = None
        }
        for s in self.surfaces.values_mut() {
            s.dirty = true
        }
    }
    fn reload(&mut self) {
        match Config::read() {
            Err(e) => eprintln!("Reload rejected, keeping last configuration. {e}"),
            Ok(c) => {
                for s in self.surfaces.values_mut() {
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
                    s.dirty = true;
                }
                self.config = c;
                eprintln!("Configuration reloaded");
            }
        }
    }
    fn motion(&mut self, x: f64, y: f64) {
        if let Some(s) = self.focus.and_then(|id| self.surfaces.get_mut(&id)) {
            let next = s.scene.hit(x as f32, y as f32);
            s.dirty |= next != s.hover;
            s.hover = next;
        }
    }
    fn leave(&mut self) {
        if let Some(s) = self.focus.take().and_then(|id| self.surfaces.get_mut(&id)) {
            s.hover = None;
            s.pressed = None;
            s.dirty = true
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
            "xdg_wm_base" => g.wm = Some(r.bind(name, 1, q, ())),
            "zwlr_layer_shell_v1" => g.shell = Some(r.bind(name, version.min(4), q, ())),
            "wl_seat" if version >= 5 => {
                r.bind::<wl_seat::WlSeat, _, _>(name, 5, q, ());
            }
            "wp_viewporter" => g.viewporter = Some(r.bind(name, 1, q, ())),
            "wp_fractional_scale_manager_v1" => g.fractions = Some(r.bind(name, 1, q, ())),
            "wp_cursor_shape_manager_v1" => g.cursors = Some(r.bind(name, 1, q, ())),
            _ => (),
        },
        wl_registry::Event::GlobalRemove { name } => {
            if let Some(out) = g.outputs.remove(&name) {
                a.surfaces.remove(&name);
                g.closed.remove(&name);
                if a.focus == Some(name) {
                    a.focus = None
                }
                if out.version() >= 3 {
                    out.release()
                }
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
        s.dirty = true;
    }
});
handler!(wl_surface, WlSurface, Id, |a, _o, e, id, _q| {
    if let wl_surface::Event::PreferredBufferScale { factor } = e
        && let Some(s) = a.surfaces.get_mut(id)
        && s.viewport.is_none()
    {
        s.scale = factor as f32;
        s.dirty = true;
    }
});
handler!(fraction, WpFractionalScaleV1, Id, |a, _o, e, id, _q| {
    if let fraction::Event::PreferredScale { scale } = e
        && let Some(s) = a.surfaces.get_mut(id)
    {
        s.scale = scale as f32 / 120.;
        s.dirty = true;
    }
});
handler!(xdg_wm_base, XdgWmBase, (), |_a, o, e, _id, _q| {
    if let xdg_wm_base::Event::Ping { serial } = e {
        o.pong(serial)
    }
});
handler!(xdg_surface, XdgSurface, Id, |a, o, e, id, _q| {
    if let xdg_surface::Event::Configure { serial } = e
        && let Some(s) = a.surfaces.get_mut(id)
    {
        o.ack_configure(serial);
        s.ready = true;
        s.dirty = true;
    }
});
handler!(xdg_toplevel, XdgToplevel, Id, |a, _o, e, id, _q| {
    match e {
        xdg_toplevel::Event::Configure { width, height, .. } => {
            if let Some(s) = a.surfaces.get_mut(id) {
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
                a.quit = true
            } else {
                a.close_preview(*id)
            }
        }
        _ => (),
    }
});
handler!(layer, ZwlrLayerSurfaceV1, Id, |a, o, e, id, _q| {
    if !a.surfaces.contains_key(id) {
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
                s.width = if width == 0 { SIZES[2].0 } else { width as i32 };
                s.height = if height == 0 {
                    SIZES[2].1
                } else {
                    height as i32
                };
                s.ready = true;
                s.dirty = true;
                return;
            }
            s.width = if width == 0 { 1024 } else { width as i32 };
            s.height = if height == 0 {
                a.config.bar.height as i32
            } else {
                height as i32
            };
            s.ready = true;
            s.dirty = true;
        }
        layer::Event::Closed => {
            if *id >= PREVIEW {
                a.close_preview(*id);
                return;
            }
            a.surfaces.remove(id);
            a.globals.closed.insert(*id);
            if a.focus == Some(*id) {
                a.focus = None
            }
        }
        _ => (),
    }
});
handler!(wl_callback, WlCallback, Id, |a, _o, _e, id, _q| {
    if let Some(s) = a.surfaces.get_mut(id) {
        s.pending = false;
        s.dirty |= s.scene.animating;
    }
});
handler!(wl_seat, WlSeat, (), |a, seat, e, _id, q| {
    if let wl_seat::Event::Capabilities {
        capabilities: WEnum::Value(c),
    } = e
    {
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
handler!(wl_pointer, WlPointer, (), |a, _o, e, _id, _q| {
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
            a.motion(surface_x, surface_y);
        }
        wl_pointer::Event::Motion {
            surface_x,
            surface_y,
            ..
        } => a.motion(surface_x, surface_y),
        wl_pointer::Event::Leave { .. } => a.leave(),
        wl_pointer::Event::Button {
            button: 0x110,
            state: WEnum::Value(state),
            ..
        } => {
            if let Some(s) = a.focus.and_then(|id| a.surfaces.get_mut(&id)) {
                s.dirty = true;
                if state == wl_pointer::ButtonState::Pressed {
                    s.pressed = s.hover
                } else if let Some(action) = s.pressed.take()
                    && Some(action) == s.hover
                {
                    a.model.activate(action, &a.config.theme);
                    for s in a.surfaces.values_mut() {
                        s.dirty = true
                    }
                }
            }
        }
        _ => (),
    }
});
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let (mut bars, mut lab, mut software) = (true, true, false);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--demo" => {
                bars = true;
                lab = true
            }
            "--app" => match args.next().as_deref() {
                Some("bar") => {
                    lab = false;
                    bars = true
                }
                Some("playground") => {
                    bars = false;
                    lab = true
                }
                _ => return Err("expected bar or playground".into()),
            },
            "--allow-software" => software = true,
            "--help" => {
                println!("shell-lab [--demo | --app bar | --app playground] [--allow-software]");
                return Ok(());
            }
            _ => return Err(format!("Unknown argument {arg}").into()),
        }
    }
    let mut watch = events::Watch::new()?;
    let config = Config::read()?;
    let conn = Connection::connect_to_env()?;
    let mut queue = conn.new_event_queue();
    let q = queue.handle();
    conn.display().get_registry(&q, ());
    let mut app = App {
        surfaces: HashMap::new(),
        globals: Globals::default(),
        display: egl::Display::new(Some(conn.clone())),
        renderer: None,
        config,
        model: Model::default(),
        focus: None,
        bars,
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
    if lab {
        if app.globals.wm.is_none() {
            return Err("xdg-shell required".into());
        }
        app.create(0, &q)
    }
    loop {
        queue.dispatch_pending(&mut app)?;
        if app.quit {
            break;
        }
        app.draw(&q);
        if watch.wait(&conn)? {
            app.reload()
        }
    }
    app.surfaces.clear();
    conn.flush()?;
    Ok(())
}
