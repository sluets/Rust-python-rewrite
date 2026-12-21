//! Temporary compositor input surfaces for dismissing anchored bar menus.
use super::*;
use std::{fs::OpenOptions, io::Write, os::fd::AsFd};

#[derive(Clone, Copy)]
pub(super) struct Output(pub Id);

type Hole = Option<(i32, i32, i32, i32)>;

struct InputLayer {
    wl: wl_surface::WlSurface,
    layer: layer::ZwlrLayerSurfaceV1,
    viewport: wp_viewport::WpViewport,
    size: (i32, i32),
    hole: Hole,
}
impl Drop for InputLayer {
    fn drop(&mut self) {
        self.viewport.destroy();
        self.layer.destroy();
        self.wl.destroy();
    }
}
impl InputLayer {
    fn input_region(&self, compositor: &wl_compositor::WlCompositor, q: &Q) {
        let region = compositor.create_region(q, ());
        region.add(0, 0, self.size.0, self.size.1);
        if let Some((x, y, w, h)) = self.hole {
            region.subtract(x, y, w, h);
        }
        self.wl.set_input_region(Some(&region));
        region.destroy();
    }
}

#[derive(Default)]
pub(super) struct Layers {
    surfaces: HashMap<Id, InputLayer>,
    buffer: Option<wl_buffer::WlBuffer>,
    pub(super) focused: Option<Id>,
}
impl Layers {
    pub(super) fn matches(&self, output: Id, wl: &wl_surface::WlSurface) -> bool {
        self.surfaces.get(&output).is_some_and(|s| s.wl == *wl)
    }
    pub(super) fn remove(&mut self, output: Id) {
        self.surfaces.remove(&output);
        if self.focused == Some(output) {
            self.focused = None;
        }
    }
    fn clear(&mut self) {
        self.surfaces.clear();
        self.focused = None;
        if let Some(buffer) = self.buffer.take() {
            buffer.destroy();
        }
    }
}
impl Drop for Layers {
    fn drop(&mut self) {
        self.clear();
    }
}

// One immutable transparent pixel, scaled to the output by viewporter. No
// full-screen EGL window, texture, keyboard grab, or periodic redraw is needed.
fn transparent_buffer(shm: &wl_shm::WlShm, q: &Q) -> std::io::Result<wl_buffer::WlBuffer> {
    let directory = std::path::Path::new("target/local-tmp");
    std::fs::create_dir_all(directory)?;
    let path = directory.join(format!("menu-dismiss-{}", std::process::id()));
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&path)?;
    std::fs::remove_file(&path)?;
    file.write_all(&[0; 4])?;
    let pool = shm.create_pool(file.as_fd(), 4, q, ());
    let buffer = pool.create_buffer(0, 1, 1, 4, wl_shm::Format::Argb8888, q, ());
    pool.destroy();
    Ok(buffer)
}

fn menu_for_bar_button(action: Action, button: u32, left_opens: bool) -> Option<usize> {
    if !matches!(button, 0x110 | 0x111) {
        return None;
    }
    if matches!(action, Action::TrayDedicated(_) | Action::TrayBarItem(_))
        || (action == Action::Volume && button == 0x110)
    {
        return Some(6);
    }
    match bar_menu::click(action, button == 0x111, left_opens) {
        Some(Action::Toggle(index @ 4..=6)) => Some(index),
        _ => None,
    }
}

impl App {
    pub(super) fn dismiss_bar_menus(&mut self, keep: Option<usize>) {
        for index in 4..=6 {
            if Some(index) != keep && self.menu_anchors[index].is_some() {
                self.close_preview(PREVIEW + index as u32);
            }
        }
    }

    pub(super) fn dismiss_for_press(&mut self, button: u32) {
        let keep = self.focus.and_then(|id| match surface_kind(id) {
            SurfaceKind::Preview(index @ 4..=6) => Some(index),
            SurfaceKind::Bar => self.surfaces.get(&id).and_then(|bar| {
                menu_for_bar_button(
                    bar.scene.hit(self.pointer_xy.0, self.pointer_xy.1)?,
                    button,
                    self.config.bar.left_click_menus,
                )
            }),
            _ => None,
        });
        self.dismiss_bar_menus(keep);
    }

    fn dismiss_hole(&self, output: Id) -> Hole {
        if self.config.bar.reserve_space {
            // A zero-zone layer already occupies the usable area below the bar.
            return None;
        }
        let bar = self.surfaces.get(&output)?;
        let margin = self.config.bar.scale.signed(self.config.bar.margin);
        (bar.width > 0 && bar.height > 0).then_some((margin, margin, bar.width, bar.height))
    }

    pub(super) fn sync_dismiss_layers(&mut self, q: &Q) {
        if !self.menu_anchors[4..=6].iter().any(Option::is_some) || self.globals.pointer.is_none() {
            self.dismiss.clear();
            return;
        }
        let (Some(compositor), Some(shell), Some(shm), Some(viewporter)) = (
            &self.globals.compositor,
            &self.globals.shell,
            &self.globals.shm,
            &self.globals.viewporter,
        ) else {
            return;
        };
        if self.dismiss.buffer.is_none() {
            match transparent_buffer(shm, q) {
                Ok(buffer) => self.dismiss.buffer = Some(buffer),
                Err(error) => {
                    eprintln!("Could not create menu dismissal buffer: {error}");
                    return;
                }
            }
        }
        for (&output, wl_output) in &self.globals.outputs {
            let hole = self.dismiss_hole(output);
            if let Some(surface) = self.dismiss.surfaces.get_mut(&output) {
                if surface.hole != hole {
                    surface.hole = hole;
                    if surface.size.0 > 0 && surface.size.1 > 0 {
                        surface.input_region(compositor, q);
                        surface.wl.commit();
                    }
                }
                continue;
            }
            let wl = compositor.create_surface(q, Output(output));
            let layer = shell.get_layer_surface(
                &wl,
                Some(wl_output),
                layers::Layer::Top,
                "hyprshell-menu-dismiss".into(),
                q,
                Output(output),
            );
            layer.set_anchor(
                layer::Anchor::Top
                    | layer::Anchor::Bottom
                    | layer::Anchor::Left
                    | layer::Anchor::Right,
            );
            layer.set_size(0, 0);
            layer.set_exclusive_zone(0);
            layer.set_keyboard_interactivity(layer::KeyboardInteractivity::None);
            let viewport = viewporter.get_viewport(&wl, q, ());
            wl.commit();
            self.dismiss.surfaces.insert(
                output,
                InputLayer {
                    wl,
                    layer,
                    viewport,
                    size: (0, 0),
                    hole,
                },
            );
        }
    }

    pub(super) fn dismiss_event(
        &mut self,
        output: Output,
        layer: &layer::ZwlrLayerSurfaceV1,
        event: layer::Event,
        q: &Q,
    ) {
        let Some(surface) = self
            .dismiss
            .surfaces
            .get_mut(&output.0)
            .filter(|s| s.layer == *layer)
        else {
            return;
        };
        match event {
            layer::Event::Configure {
                serial,
                width,
                height,
            } => {
                layer.ack_configure(serial);
                if width == 0 || height == 0 {
                    return;
                }
                surface.size = (width as i32, height as i32);
                surface
                    .viewport
                    .set_destination(surface.size.0, surface.size.1);
                surface.input_region(self.globals.compositor.as_ref().unwrap(), q);
                surface.wl.attach(self.dismiss.buffer.as_ref(), 0, 0);
                surface.wl.damage_buffer(0, 0, 1, 1);
                surface.wl.commit();
            }
            layer::Event::Closed => {
                self.dismiss.remove(output.0);
                self.dismiss_bar_menus(None);
            }
            _ => (),
        }
    }
}

#[test]
fn outside_bar_click_preserves_only_the_menu_being_activated() {
    assert_eq!(menu_for_bar_button(Action::Clock, 0x110, true), Some(4));
    assert_eq!(menu_for_bar_button(Action::Media, 0x111, false), Some(5));
    assert_eq!(menu_for_bar_button(Action::Clock, 0x111, true), None);
    assert_eq!(
        menu_for_bar_button(Action::TrayDedicated(42), 0x111, true),
        Some(6)
    );
    assert_eq!(menu_for_bar_button(Action::Volume, 0x110, true), Some(6));
    assert_eq!(menu_for_bar_button(Action::Volume, 0x111, true), None);
    assert_eq!(menu_for_bar_button(Action::Workspace(1), 0x110, true), None);
}
