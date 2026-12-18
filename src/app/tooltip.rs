//! Non-interactive tray tooltip layers, scheduled from pointer hover deadlines.
use super::*;
use crate::{
    layout::{Rect, fit_lines},
    tray::Tooltip,
    widgets::Paint,
};
use std::time::{Duration, Instant};

const HOVER_DELAY: Duration = Duration::from_millis(600);
const PADDING: f32 = 10.;
const ICON: f32 = 26.;

#[derive(Default)]
pub(super) struct Hover {
    target: Option<(Id, u64)>,
    due: Option<Instant>,
    pub display: Option<Display>,
}
impl Hover {
    pub fn deadline(&self) -> Option<Instant> {
        self.due
    }
    fn retarget(&mut self, target: Option<(Id, u64)>, now: Instant) -> bool {
        if self.target == target {
            return false;
        }
        self.target = target;
        self.due = target.map(|_| now + HOVER_DELAY);
        self.display = None;
        true
    }
}

#[derive(PartialEq)]
pub(super) struct Display {
    pub anchor: bar_menu::Anchor,
    pub placement: bar_menu::Placement,
    pub height: u32,
    item: u64,
    revision: u64,
    data: Tooltip,
    title_size: f32,
    body_size: f32,
    body_height: f32,
}
impl Display {
    pub fn configure(&self, layer: &layer::ZwlrLayerSurfaceV1) {
        layer.set_margin(self.placement.top, 0, 0, self.placement.left);
        layer.set_size(self.placement.width, self.height);
    }
    pub fn scene(&self, (w, h): (f32, f32), theme: &crate::config::Theme) -> Scene {
        let mut scene = Scene::frame(w, h, theme);
        let title_height = self.title_size * 1.25;
        let mut x = PADDING;
        if let Some(icon) = &self.data.icon {
            scene.paint.push(Paint::TraySource(
                Rect(PADDING, (h - ICON) * 0.5, ICON, ICON),
                format!("tray-tooltip:{}:{}", self.item, self.revision),
                icon.clone(),
                4.,
                None,
            ));
            x += ICON + PADDING;
        }
        let width = (w - x - PADDING).max(0.);
        let text_height = title_height + self.body_height;
        let y = ((h - text_height) * 0.5).max(0.);
        scene.paint.push(Paint::Flow(
            Rect(x, y, width, title_height),
            self.data.title.clone(),
            self.title_size,
            theme.foreground,
            false,
        ));
        if self.body_height > 0. {
            scene.paragraph(
                Rect(x, y + title_height, width, self.body_height),
                &self.data.body,
                self.body_size,
                theme.secondary,
            );
        }
        scene
    }
}

impl App {
    pub(super) fn clear_tooltip(&mut self) {
        self.surfaces.remove(&TOOLTIP);
        self.tooltip = Hover::default();
    }
    fn hovered_tray(&self) -> Option<(bar_menu::Anchor, u64)> {
        if self.model.snapshot().open[6] {
            return None;
        }
        let output = self.focus?;
        if surface_kind(output) != SurfaceKind::Bar {
            return None;
        }
        let bar = self.surfaces.get(&output)?;
        if bar.pressed.is_some() {
            return None;
        }
        let item = match bar.scene.hit(self.pointer_xy.0, self.pointer_xy.1)? {
            Action::TrayBarItem(id) | Action::TrayDedicated(id) => id,
            _ => return None,
        };
        self.model
            .snapshot()
            .live_tray
            .as_ref()?
            .visible()
            .find(|entry| entry.id == item)?;
        let anchor =
            bar_menu::Anchor::read_tray_item(output, item, &bar.scene, bar.width, bar.height)?;
        Some((anchor, item))
    }
    pub(super) fn update_tooltip(&mut self, q: &Q, now: Instant) {
        let hovered = self.hovered_tray();
        let target = hovered.map(|(anchor, item)| (anchor.output, item));
        if self.tooltip.retarget(target, now) {
            self.surfaces.remove(&TOOLTIP);
        }
        let Some((anchor, item)) = hovered else {
            return;
        };
        if self.tooltip.due.is_some_and(|due| now < due) {
            return;
        }
        let Some(renderer) = &mut self.renderer else {
            return;
        };
        let entry = self
            .model
            .snapshot()
            .live_tray
            .as_ref()
            .unwrap()
            .visible()
            .find(|entry| entry.id == item)
            .unwrap();
        let mut data = entry.tooltip.clone().unwrap_or_else(|| Tooltip {
            title: entry.title.clone(),
            body: String::new(),
            icon: None,
        });
        if data.title.is_empty() {
            data.title = entry.title.clone();
        }
        data.title = data.title.chars().take(512).collect();
        if self.tooltip.display.as_ref().is_some_and(|display| {
            display.data == data
                && display.revision == entry.icon_revision
                && display.anchor == anchor
        }) {
            return;
        }
        let theme = &self.config.views[6].1;
        let title_size = (theme.size as f32 * 0.9).clamp(10., 24.);
        let body_size = title_size * 0.85;
        let icon_space = if data.icon.is_some() {
            ICON + PADDING
        } else {
            0.
        };
        let title_width = renderer.measure(&data.title, title_size, &theme.font, false);
        let body_width = data
            .body
            .lines()
            .map(|line| renderer.measure(line, body_size, &theme.font, false))
            .fold(0., f32::max);
        let width = (title_width.max(body_width) + 2. * PADDING + icon_space)
            .ceil()
            .clamp(90., 320.) as u32;
        let layout = &self.config.views[6].0;
        let placement = anchor.placement_for(
            &self.config.bar,
            layout.scale.pixels(width),
            layout.scale.signed(layout.tooltip_x_offset.unwrap_or(0)),
            layout.scale.signed(layout.tooltip_y_offset.unwrap_or(6)),
        );
        let text_width =
            (layout.scale.base(placement.width as f32) - 2. * PADDING - icon_space).max(1.);
        let lines = fit_lines(&data.body, text_width, 3, |line| {
            renderer.measure(line, body_size, &theme.font, false)
        });
        let body_height = lines.len() as f32 * body_size * 1.25;
        let height =
            (title_size * 1.25 + body_height).max(if data.icon.is_some() { ICON } else { 0. })
                + 2. * PADDING;
        let display = Display {
            anchor,
            placement,
            height: layout.scale.pixels(height.ceil() as u32),
            item,
            revision: entry.icon_revision,
            data,
            title_size,
            body_size,
            body_height,
        };
        self.tooltip.due = None;
        if self.tooltip.display.as_ref() == Some(&display) {
            return;
        }
        self.tooltip.display = Some(display);
        if let Some(surface) = self.surfaces.get_mut(&TOOLTIP) {
            if let Role::Overlay(layer) = &surface.role {
                self.tooltip.display.as_ref().unwrap().configure(layer);
                surface.wl.commit();
            }
            surface.frames.dirty = true;
        } else {
            self.create(TOOLTIP, q);
        }
    }
}

#[test]
fn hover_deadline_is_cancelled_on_leave_and_restarts_for_another_item() {
    let now = Instant::now();
    let mut hover = Hover::default();
    assert_eq!(hover.deadline(), None);
    assert!(hover.retarget(Some((1, 7)), now));
    assert_eq!(hover.deadline(), Some(now + HOVER_DELAY));
    assert!(!hover.retarget(Some((1, 7)), now + Duration::from_millis(100)));
    assert_eq!(hover.deadline(), Some(now + HOVER_DELAY));
    let next = now + Duration::from_millis(200);
    assert!(hover.retarget(Some((2, 7)), next));
    assert_eq!(hover.deadline(), Some(next + HOVER_DELAY));
    assert!(hover.retarget(None, next));
    assert_eq!(hover.deadline(), None);
}
