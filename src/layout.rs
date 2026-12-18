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
    pub fn intersect(self, other: Self) -> Self {
        // Equivalent design edges may differ by a few ULPs after scaling.
        let epsilon =
            4. * f32::EPSILON * (other.0.abs() + other.1.abs() + other.2 + other.3).max(1.);
        if self.0 >= other.0 - epsilon
            && self.1 >= other.1 - epsilon
            && self.0 + self.2 <= other.0 + other.2 + epsilon
            && self.1 + self.3 <= other.1 + other.3 + epsilon
        {
            return self;
        }
        let x = self.0.max(other.0);
        let y = self.1.max(other.1);
        Self(
            x,
            y,
            ((self.0 + self.2).min(other.0 + other.2) - x).max(0.),
            ((self.1 + self.3).min(other.1 + other.3) - y).max(0.),
        )
    }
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
struct Child<T> {
    gap: f32,
    preferred: Option<f32>,
    min: f32,
    max: f32,
    value: T,
}
#[derive(Default)]
pub struct Line<T> {
    items: Vec<Child<T>>,
    minimum: f32,
    total: f32,
    fills: usize,
}
impl<T> Line<T> {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            minimum: 0.,
            total: 0.,
            fills: 0,
        }
    }
    pub fn push(&mut self, gap: f32, size: Size, intrinsic: f32, child: T) {
        self.bounded(gap, size, intrinsic, [0., f32::MAX], child)
    }
    pub fn bounded(
        &mut self,
        gap: f32,
        size: Size,
        intrinsic: f32,
        [low, high]: [f32; 2],
        child: T,
    ) {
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
        let extent = extent.map(|v| v.clamp(low, high));
        self.minimum += low;
        self.total += gap + extent.unwrap_or(low);
        self.items.push(Child {
            gap,
            preferred: extent,
            min: low,
            max: high,
            value: child,
        });
    }
    /// Give back excess width before compressing adjacent controls.
    pub fn shrink_first(&mut self, space: f32, floor: f32, matches: impl Fn(&T) -> bool) {
        if self.total <= space {
            return;
        }
        if let Some(child) = self.items.iter_mut().find(|c| matches(&c.value))
            && let Some(width) = &mut child.preferred
        {
            let reduction = self.total - space;
            // When even the compact row cannot fit, retain proportional compression.
            if *width - reduction < child.min.max(floor) {
                return;
            }
            *width -= reduction;
            self.total -= reduction;
        }
    }
    pub fn layout(mut self, axis: Axis, area: Rect) -> impl Iterator<Item = (Rect, T)> {
        let (mut at, space) = match axis {
            Axis::Row => (area.0, area.2),
            Axis::Column => (area.1, area.3),
        };
        // Preserve minima, compress gaps and remaining preferred widths together.
        // If even the minima do not fit, the parent viewport clips the overflow.
        let scale = ((space - self.minimum).max(0.)
            / (self.total - self.minimum).max(f32::EPSILON))
        .min(1.);
        let mut remaining = (space - self.total).max(0.);
        // Freeze capped fills and redistribute their unused space.
        while self.fills > 0 && remaining > 0. {
            let share = remaining / self.fills as f32;
            let before = self.fills;
            for child in &mut self.items {
                if child.preferred.is_none() && child.max - child.min < share {
                    remaining -= child.max - child.min;
                    child.preferred = Some(child.max);
                    self.fills -= 1;
                }
            }
            if self.fills == before {
                break;
            }
        }
        let slack = remaining / self.fills.max(1) as f32;
        self.items.into_iter().map(
            move |Child {
                      gap,
                      preferred: extent,
                      min: low,
                      value: item,
                      ..
                  }| {
                at += gap * scale;
                let len = low + extent.map_or(slack, |v| (v - low) * scale);
                let bounds = match axis {
                    Axis::Row => Rect(at, area.1, len, area.3),
                    Axis::Column => Rect(area.0, at, area.2, len),
                };
                at += len;
                (bounds, item)
            },
        )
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
    pub fn unscaled(left: f32, top: f32) -> Self {
        Self {
            left,
            top,
            scale: 1.,
        }
    }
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
pub fn ellipsize(text: &str, width: f32, mut measure: impl FnMut(&str) -> f32) -> String {
    if measure(text) <= width {
        return text.into();
    }
    if measure("…") > width {
        return String::new();
    }
    use unicode_segmentation::UnicodeSegmentation;
    let ends: Vec<_> = text.grapheme_indices(true).map(|(i, _)| i).collect();
    let n = ends.partition_point(|&end| measure(&format!("{}…", &text[..end])) <= width);
    format!("{}…", text[..ends[n.saturating_sub(1)]].trim_end())
}

/// Fit a paragraph without changing its widget or the associated pointer target.
/// Prefer word boundaries, but allow long paths and unspaced text to break at
/// whole graphemes. Reserve the last visible line for an overflow indicator.
pub fn fit_lines(
    text: &str,
    width: f32,
    limit: usize,
    mut measure: impl FnMut(&str) -> f32,
) -> Vec<String> {
    use unicode_segmentation::UnicodeSegmentation;
    let mut lines = Vec::new();
    if width <= 0. || limit == 0 {
        return lines;
    }
    let mut paragraphs = text.lines().peekable();
    while let Some(mut rest) = paragraphs.next() {
        rest = rest.trim();
        loop {
            if lines.len() + 1 == limit {
                let last = if paragraphs.peek().is_some() {
                    ellipsize(&format!("{rest}…"), width, &mut measure)
                } else {
                    ellipsize(rest, width, &mut measure)
                };
                lines.push(last);
                return lines;
            }
            if measure(rest) <= width {
                lines.push(rest.to_owned());
                break;
            }
            let ends: Vec<_> = rest.grapheme_indices(true).map(|(i, _)| i).collect();
            let count = ends.partition_point(|&i| measure(&rest[..i]) <= width);
            let end = ends[count.saturating_sub(1)];
            if end == 0 {
                lines.push(ellipsize(rest, width, &mut measure));
                return lines;
            }
            let split = if rest[end..].starts_with(char::is_whitespace) {
                end
            } else {
                rest[..end]
                    .grapheme_indices(true)
                    .rev()
                    .find(|(_, g)| g.chars().all(char::is_whitespace))
                    .map_or(end, |(i, _)| i)
            };
            lines.push(rest[..split].trim_end().to_owned());
            rest = rest[split..].trim_start();
        }
    }
    lines
}

#[cfg(test)]
mod flow_tests {
    use super::*;
    use unicode_segmentation::UnicodeSegmentation;
    fn width(s: &str) -> f32 {
        s.graphemes(true).count() as f32
    }
    #[test]
    fn wraps_words_and_marks_hidden_lines() {
        assert_eq!(
            fit_lines("one two three four", 7., 2, width),
            ["one two", "three…"]
        );
        assert_eq!(fit_lines("ab cd ef", 4., 3, width), ["ab", "cd", "ef"]);
        assert_eq!(fit_lines("a\r\n\nb", 3., 3, width), ["a", "", "b"]);
        assert_eq!(fit_lines("first\nsecond", 8., 1, width), ["first…"]);
    }
    #[test]
    fn keeps_complex_graphemes_whole() {
        assert_eq!(
            fit_lines("👩‍💻e\u{301}日本語", 2., 2, width),
            ["👩‍💻e\u{301}", "日…"]
        );
        assert_eq!(ellipsize("e\u{301}👩‍💻xyz", 3., width), "e\u{301}👩‍💻…");
    }
    #[test]
    fn tight_bounds_never_force_a_glyph() {
        assert!(fit_lines("test", 0., 1, width).is_empty());
        assert!(fit_lines("test", 5., 0, width).is_empty());
        assert_eq!(fit_lines("test", 0.5, 2, width), [""]);
        assert_eq!(fit_lines("test", 1., 2, width), ["t", "…"]);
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
    fn bounded_fill_redistributes() {
        let mut l = Line::new();
        l.bounded(0., Size::Fill, 0., [10., 20.], 0);
        l.push(0., Size::Fill, 0., 1);
        assert_eq!(
            l.layout(Axis::Row, Rect(0., 0., 100., 20.))
                .map(|(r, _)| r.2)
                .collect::<Vec<_>>(),
            [20., 80.]
        );
    }
    #[test]
    fn child_limits() {
        let widths = |space| {
            let mut l = Line::new();
            l.bounded(0., Size::Auto, 100., [30., 60.], 0);
            l.bounded(0., Size::Fixed(1.), 0., [20., 40.], 1);
            l.layout(Axis::Row, Rect(0., 0., space, 20.))
                .map(|(r, _)| r.2)
                .collect::<Vec<_>>()
        };
        assert_eq!(widths(120.), [60., 20.]);
        assert_eq!(widths(65.), [45., 20.]);
        assert_eq!(widths(10.), [30., 20.]);
    }
    #[test]
    fn grid_edges_and_overlay() {
        let tile = Grid::new(Rect(3., 5., 20., 10.), 2., 3).cell(4);
        assert_eq!(tile, Rect(25., 17., 20., 10.));
        assert!(!tile.contains(45., 17.));
        assert_eq!(tile.overlay(1., 4., 4.), Rect(40., 18., 4., 4.));
    }
}
