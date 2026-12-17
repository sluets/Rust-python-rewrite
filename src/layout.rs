//! Geometry in logical pixels. Layout never depends on the renderer or desktop actions.
#![forbid(unsafe_code)]
use crate::config::Layout;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect(pub f32, pub f32, pub f32, pub f32);
/// Center a popup at the anchor while keeping it inside the parent.
pub fn popup_left(center: f32, width: f32, parent: f32) -> f32 {
    (center - width * 0.5).clamp(0., (parent - width).max(0.))
}
impl Rect {
    pub fn contains(self, x: f32, y: f32) -> bool {
        x >= self.0 && y >= self.1 && x < self.0 + self.2 && y < self.1 + self.3
    }
    pub fn overlay(self, inset: f32, width: f32, height: f32) -> Self {
        Self(
            self.0 + self.2 - inset - width,
            self.1 + inset,
            width,
            height,
        )
    }
}

#[derive(Clone, Copy)]
pub enum Axis {
    Row,
    Column,
}
#[derive(Clone, Copy)]
pub enum Size {
    Fixed(f32),
    Auto,
    Fill,
}

/// A row or column. Automatic children use their intrinsic measurement.
/// Fill children divide slack equally. Overflow compresses gaps and widths together.
#[derive(Default)]
pub struct Line<T> {
    items: Vec<(f32, Option<f32>, T)>,
    total: f32,
    fills: usize,
}
impl<T> Line<T> {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            total: 0.,
            fills: 0,
        }
    }
    pub fn push(&mut self, gap: f32, size: Size, intrinsic: f32, child: T) {
        let gap = if self.items.is_empty() {
            0.
        } else {
            gap.max(0.)
        };
        let extent = match size {
            Size::Fixed(px) => Some(px.max(0.)),
            Size::Auto => Some(intrinsic.max(0.)),
            Size::Fill => {
                self.fills += 1;
                None
            }
        };
        self.total += gap + extent.unwrap_or(0.);
        self.items.push((gap, extent, child));
    }
    pub fn layout(self, axis: Axis, area: Rect) -> impl Iterator<Item = (Rect, T)> {
        let (mut at, space) = match axis {
            Axis::Row => (area.0, area.2),
            Axis::Column => (area.1, area.3),
        };
        let scale = (space.max(0.) / self.total.max(1.)).min(1.);
        let slack = (space - self.total).max(0.) / self.fills.max(1) as f32;
        self.items.into_iter().map(move |(gap, extent, item)| {
            at += gap * scale;
            let len = extent.map_or(slack, |v| v * scale);
            let bounds = match axis {
                Axis::Row => Rect(at, area.1, len, area.3),
                Axis::Column => Rect(area.0, at, area.2, len),
            };
            at += len;
            (bounds, item)
        })
    }
}

/// Repeated cells in design coordinates, before the shared canvas transform.
pub struct Grid {
    cell: Rect,
    gap: f32,
    columns: usize,
}
impl Grid {
    pub fn new(cell: Rect, gap: f32, columns: usize) -> Self {
        Self {
            cell,
            gap,
            columns: columns.max(1),
        }
    }
    pub fn cell(&self, index: usize) -> Rect {
        let Rect(x, y, w, h) = self.cell;
        Rect(
            x + (w + self.gap) * (index % self.columns) as f32,
            y + (h + self.gap) * (index / self.columns) as f32,
            w,
            h,
        )
    }
}

// A single transform for paint and input keeps pointer targets aligned as
// Hyprland tiles a window smaller than the preferred layout.
pub struct Canvas {
    left: f32,
    top: f32,
    pub scale: f32,
}
impl Canvas {
    pub fn offset_y(&mut self, delta: f32) {
        self.top += delta * self.scale;
    }
    pub fn new(l: &Layout, w: f32, h: f32, content_w: f32, content_h: f32) -> Self {
        let limit_w = w.min(l.width as f32);
        let limit_h = h.min(l.height as f32);
        let pad = 2. * l.padding as f32;
        let scale = (limit_w / (content_w + pad))
            .min(limit_h / (content_h + pad))
            .min(1.);
        Self {
            left: (w - scale * content_w) * 0.5,
            top: (h - scale * content_h) * 0.5,
            scale,
        }
    }
    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect(
            self.left + x * self.scale,
            self.top + y * self.scale,
            w * self.scale,
            h * self.scale,
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slack_and_overflow() {
        let mut line = Line::new();
        for size in [Size::Fixed(20.), Size::Fill, Size::Auto, Size::Fill] {
            line.push(2., size, 10., ());
        }
        let widths: Vec<_> = line
            .layout(Axis::Row, Rect(0., 0., 100., 20.))
            .map(|(r, _)| r.2)
            .collect();
        assert_eq!(widths, [20., 32., 10., 32.]);
        let mut column = Line::new();
        for i in 0..2 {
            column.push(4., Size::Auto, 18., i);
        }
        let cells: Vec<_> = column.layout(Axis::Column, Rect(0., 2., 8., 20.)).collect();
        assert_eq!(
            cells,
            [(Rect(0., 2., 8., 9.), 0), (Rect(0., 13., 8., 9.), 1)]
        );
    }
    #[test]
    fn grid_edges_and_overlay() {
        let tile = Grid::new(Rect(3., 5., 20., 10.), 2., 3).cell(4);
        assert_eq!(tile, Rect(25., 17., 20., 10.));
        assert!(!tile.contains(45., 17.));
        assert_eq!(tile.overlay(1., 4., 4.), Rect(40., 18., 4., 4.));
    }
}
