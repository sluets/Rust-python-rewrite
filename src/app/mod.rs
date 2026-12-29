//! Shared native application state and surface identities.
mod actions;
mod clipboard;
mod dismiss;
mod host;
mod input;
mod instance;
mod runtime;
mod surface;
mod timer;
mod tooltip;
mod wayland;

pub(crate) use host::forward as forward_utility;
pub(crate) use runtime::run;

use crate::Id;
use crate::config::{Bar, Config, FILES, Layout, Position, Scale};
use crate::input::Key;
use crate::mock::MockProvider;
use crate::state::Action;
use crate::ui::*;
use crate::widgets::Scene;
use crate::{bar_menu, diagnostics, editor, egl, events, keyboard, pacing, render};

use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};
use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle, WEnum, delegate_noop,
    protocol::{
        wl_buffer, wl_callback, wl_compositor, wl_keyboard, wl_output, wl_pointer, wl_region,
        wl_registry, wl_seat, wl_shm, wl_shm_pool, wl_surface,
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
        presentation_time::client::{wp_presentation, wp_presentation_feedback},
        viewporter::client::{wp_viewport, wp_viewporter},
    },
    xdg::shell::client::{xdg_surface, xdg_toplevel, xdg_wm_base},
};
use wayland_protocols_wlr::layer_shell::v1::client::{
    zwlr_layer_shell_v1 as layers, zwlr_layer_surface_v1 as layer,
};
type Q = QueueHandle<App>;
// Keep the mock surfaces separate from compositor output names.
const WALL: Id = PREVIEW + 1;
const PREVIEW: Id = u32::MAX - 9;
const TOOLTIP: Id = PREVIEW - 1;
const WINDOWS: Id = TOOLTIP - 1;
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
    requested_tray_height: Option<u32>,
    scale: f32,
    ui_scale: Scale,
    managed: bool,
    ready: bool,
    frames: pacing::Frames,
    graphics_retry: Option<GraphicsRetry>,
    stats: diagnostics::Stats,
    waiting_images: bool,
    scene: Scene,
    nav: Option<Action>,
    hover: Option<Action>,
    pressed: Option<Action>,
}
#[derive(Clone, Copy)]
struct GraphicsRetry {
    failures: u8,
    at: std::time::Instant,
}
impl GraphicsRetry {
    fn next(previous: Option<Self>, now: std::time::Instant) -> Self {
        let failures = previous.map_or(1, |retry| retry.failures.saturating_add(1));
        let delay_ms = (250u64 << (failures - 1).min(5)).min(5000);
        Self {
            failures,
            at: now + std::time::Duration::from_millis(delay_ms),
        }
    }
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
        surface.set_size(p.width, l.scale.pixels(l.height));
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
        l.scale.signed(m + l.y_offset),
        l.scale.signed(m - l.x_offset),
        l.scale.signed(m - l.y_offset),
        l.scale.signed(m + l.x_offset),
    );
    surface.set_size(l.scale.pixels(l.width), l.scale.pixels(l.height));
    surface.set_exclusive_zone(0);
}
fn geometry(b: &layer::ZwlrLayerSurfaceV1, c: &Bar) {
    let height = c.scale.pixels(c.height);
    let margin = c.scale.signed(c.margin);
    b.set_exclusive_zone(if c.reserve_space { height as i32 } else { 0 });
    b.set_size(0, height);
    b.set_margin(margin, margin, 0, margin);
}
#[derive(Default)]
struct Globals {
    presentation: Option<wp_presentation::WpPresentation>,
    presentation_clock: Option<u32>,
    presentation_start: Option<std::time::Instant>,
    compositor: Option<wl_compositor::WlCompositor>,
    shm: Option<wl_shm::WlShm>,
    wm: Option<xdg_wm_base::XdgWmBase>,
    shell: Option<layers::ZwlrLayerShellV1>,
    outputs: HashMap<Id, wl_output::WlOutput>,
    output_names: HashMap<Id, String>,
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
    host: Option<host::Host>,
    window_model: Option<MockProvider>,
    close_launcher: bool,
    close_switcher: bool,
    profile_startup: bool,
    surfaces: HashMap<Id, Surface>,
    globals: Globals,
    display: Option<Rc<egl::Display>>,
    renderer: Option<render::Renderer>,
    startup_fonts: Option<std::thread::JoinHandle<cosmic_text::FontSystem>>,
    last_graphics_reset: Option<std::time::Instant>,
    config: Config,
    model: MockProvider,
    live_workspaces: Option<crate::hyprland::workspaces::Snapshot>,
    media_feed: Option<crate::media::Feed>,
    notification_feed: Option<crate::notifications::Feed>,
    audio_feed: Option<crate::audio::Feed>,
    timer_control: Option<timer::Control>,
    instance: instance::Instance,
    tray_feed: Option<crate::tray::Feed>,
    tooltip: tooltip::Hover,
    notification_suspended: bool,
    workspace_feed: Option<crate::hyprland::workspaces::Feed>,
    window_switcher: Option<crate::hyprland::windows::Switcher>,
    wallpaper_picker: Option<crate::wallpaper::Picker>,
    wallpaper_recovery: Option<crate::wallpaper::Recovery>,
    power_feed: Option<crate::power::Feed>,
    desktop_launcher: Option<crate::desktop::Catalog>,
    catalog_startup: Option<crate::desktop::CatalogStartup>,
    menu_anchors: [Option<bar_menu::Anchor>; 10],
    dismiss: dismiss::Layers,
    pointer_xy: (f32, f32),
    focus: Option<Id>,
    keyboard_focus: Option<Id>,
    keyboard: keyboard::Keyboard,
    clipboard: clipboard::Clipboard,
    editor: Option<editor::ThemeEditor>,
    music_player: Option<crate::music::Player>,
    window_requests: crate::hyprland::windows::WindowRequests,
    standalone: Option<usize>,
    suppress_hover: [bool; 2],
    wheel: f64,
    bars: bool,
    hidden_bars: HashSet<Id>,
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
        SurfaceKind::Tooltip => "tray-tooltip",
        SurfaceKind::Preview(i) => FILES[i],
    }
}
fn surface_kind(id: Id) -> SurfaceKind {
    match id {
        0 => SurfaceKind::Lab,
        TOOLTIP => SurfaceKind::Tooltip,
        WINDOWS => SurfaceKind::Preview(0),
        PREVIEW.. => SurfaceKind::Preview((id - PREVIEW) as usize),
        _ => SurfaceKind::Bar,
    }
}
fn window_identity(
    l: &Layout,
    i: usize,
    title: &str,
    launcher_source: crate::state::LauncherSource,
    live_wallpaper: bool,
) -> (String, String) {
    use crate::state::LauncherSource;
    if i == 1 && live_wallpaper {
        return (
            crate::wallpaper::APP_ID.into(),
            "Shell Lab • Wallpapers".into(),
        );
    }
    if i == 0 {
        let identity = match launcher_source {
            LauncherSource::Windows => Some((crate::hyprland::windows::APP_ID, "Window switcher")),
            LauncherSource::Installed => Some((crate::desktop::APP_ID, "Application launcher")),
            LauncherSource::Demo => None,
        };
        if let Some((app_id, title)) = identity {
            return (app_id.into(), format!("Shell Lab • {title}"));
        }
    }
    (
        l.app_id
            .clone()
            .unwrap_or_else(|| format!("hyprshell.{}", FILES[i])),
        l.window_title
            .clone()
            .unwrap_or_else(|| format!("Shell Lab • {title}")),
    )
}
fn set_identity(
    top: &xdg_toplevel::XdgToplevel,
    l: &Layout,
    i: usize,
    title: &str,
    launcher_source: crate::state::LauncherSource,
    live_wallpaper: bool,
) {
    let (app_id, title) = window_identity(l, i, title, launcher_source, live_wallpaper);
    top.set_app_id(app_id);
    top.set_title(title);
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

#[test]
fn graphics_retry_backoff_is_bounded() {
    use std::time::{Duration, Instant};
    let now = Instant::now();
    let mut retry = None;
    for milliseconds in [250, 500, 1000, 2000, 4000, 5000, 5000] {
        let next = GraphicsRetry::next(retry, now);
        assert_eq!(next.at, now + Duration::from_millis(milliseconds));
        retry = Some(next);
    }
}
