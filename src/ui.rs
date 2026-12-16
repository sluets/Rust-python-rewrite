#![forbid(unsafe_code)]
use serde::Deserialize;
use std::{fs, time::Instant};
pub type Color = [f32; 4];
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    #[serde(deserialize_with = "color")]
    pub background: Color,
    #[serde(deserialize_with = "color")]
    pub panel: Color,
    #[serde(deserialize_with = "color")]
    pub foreground: Color,
    #[serde(deserialize_with = "color")]
    pub accent: Color,
    #[serde(deserialize_with = "color")]
    pub secondary: Color,
    #[serde(default, deserialize_with = "optional_color")]
    pub hover: Option<Color>,
    #[serde(default, deserialize_with = "optional_color")]
    pub selected: Option<Color>,
    pub font: String,
    pub size: u32,
    pub radius: u32,
    pub border: u32,
    pub animation_ms: u32,
}
fn optional_color<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Color>, D::Error> {
    color(d).map(Some)
}
impl Theme {
    fn hot(&self) -> Color {
        self.hover.unwrap_or(self.secondary)
    }
    fn active(&self) -> Color {
        self.selected.unwrap_or(self.accent)
    }
}
fn color<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Color, D::Error> {
    let raw = String::deserialize(d)?;
    let s = raw.trim_start_matches('#');
    if !matches!(s.len(), 6 | 8) || !s.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err(serde::de::Error::custom("expected RRGGBB or RRGGBBAA"));
    }
    let mut out = [1.; 4];
    for (i, v) in s.as_bytes().chunks_exact(2).enumerate() {
        out[i] = u8::from_str_radix(std::str::from_utf8(v).unwrap(), 16).unwrap() as f32 / 255.;
    }
    Ok(out)
}
#[derive(Deserialize, PartialEq, Debug, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Module {
    Workspaces,
    Media,
    Space,
    Network,
    Bluetooth,
    Volume,
    Clock,
    Power,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bar {
    pub modules: Vec<Module>,
    pub height: u32,
    pub margin: i32,
    pub gap: u32,
    #[serde(default)]
    pub workspace_gap: u32,
    #[serde(default)]
    pub workspace_padding: u32,
    #[serde(default)]
    pub module_padding: u32,
    #[serde(default = "edge")]
    pub edge_padding: u32,
    #[serde(default)]
    pub reserve_space: bool,
}
fn edge() -> u32 {
    10
}
pub const FILES: [&str; 5] = [
    "launcher",
    "wallpaper",
    "notifications",
    "power",
    "playground",
];
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "kebab-case")]
pub enum Position {
    Window,
    Center,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    pub width: u32,
    pub height: u32,
    pub padding: u32,
    pub gap: u32,
    pub title: bool,
    #[serde(default)]
    pub show_close: bool,
    pub position: Position,
    pub margin: u32,
    pub item_width: u32,
    pub item_height: u32,
    #[serde(default)]
    pub columns: Option<u32>,
    #[serde(default)]
    pub rows: Option<u32>,
    #[serde(default)]
    pub search_height: Option<u32>,
    #[serde(default)]
    pub show_art: Option<bool>,
    #[serde(default)]
    pub switch_height: Option<u32>,
}
impl Layout {
    pub fn dimensions(&self) -> (i32, i32) {
        (self.width as i32, self.height as i32)
    }
    fn validate(&self, i: usize) -> Result<(), String> {
        let valid = match i {
            0 => matches!(self.rows, Some(1..=6)) && matches!(self.search_height, Some(24..=120)),
            1 => matches!(self.columns, Some(1..=8)) && matches!(self.rows, Some(1..=6)),
            2 => self.show_art.is_some(),
            3 => true,
            _ => matches!(self.switch_height, Some(32..=130)) && self.position == Position::Window,
        };
        if !valid
            || self.columns.is_some() != (i == 1)
            || self.rows.is_some() != (i < 2)
            || self.search_height.is_some() != (i == 0)
            || self.show_art.is_some() != (i == 2)
            || self.switch_height.is_some() != (i == 4)
            || !(200..=3840).contains(&self.width)
            || !(80..=2160).contains(&self.height)
            || self.padding > 96
            || self.gap > 64
            || self.margin > 300
            || !(64..=1600).contains(&self.item_width)
            || !(28..=800).contains(&self.item_height)
            || self.item_width < [240, 80, 120, 90, 140][i]
            || self.item_height < [32, 48, 40, 72, 140][i]
        {
            return Err("invalid layout or unsupported option. See README.md".into());
        }
        Ok(())
    }
}
pub struct Config {
    pub theme: Theme, // resolved bar style
    pub bar: Bar,
    pub views: Vec<(Layout, Theme)>,
}
fn resolve(mut base: toml::Table, overrides: toml::Table) -> Result<Theme, String> {
    base.extend(overrides);
    let t: Theme = base
        .try_into()
        .map_err(|e: toml::de::Error| e.to_string())?;
    if !(10..=32).contains(&t.size)
        || t.radius > 64
        || t.border > 6
        || t.animation_ms > 2000
        || t.font.trim().is_empty()
    {
        return Err("invalid font, size, radius, border or animation duration".into());
    }
    Ok(t)
}
fn table(source: &str) -> Result<toml::Table, String> {
    toml::from_str(source).map_err(|e| e.to_string())
}
fn split(source: &str, base: &toml::Table) -> Result<(toml::Table, Theme), String> {
    let mut data = table(source)?;
    let overrides = match data.remove("style") {
        None => toml::Table::new(),
        Some(toml::Value::Table(v)) => v,
        _ => return Err("expected [style]".into()),
    };
    Ok((data, resolve(base.clone(), overrides)?))
}
impl Config {
    #[cfg(test)]
    pub fn fixture() -> Self {
        Self::load(|name| {
            fs::read_to_string(format!("tests/defaults/{name}.toml")).map_err(|e| e.to_string())
        })
        .unwrap()
    }
    pub fn read() -> Result<Self, String> {
        Self::load(|name| {
            fs::read_to_string(format!("config/{name}.toml"))
                .map_err(|e| format!("{name}.toml {e}"))
        })
    }
    // Build all views before replacing any live state.
    fn load(read: impl Fn(&str) -> Result<String, String>) -> Result<Self, String> {
        let base = table(&read("theme")?).map_err(|e| format!("theme.toml {e}"))?;
        resolve(base.clone(), toml::Table::new()).map_err(|e| format!("theme.toml {e}"))?;
        let (data, theme) = split(&read("bar")?, &base).map_err(|e| format!("bar.toml {e}"))?;
        let bar: Bar = data.try_into().map_err(|e| format!("bar.toml {e}"))?;
        let mut views = Vec::new();
        for (i, name) in FILES.iter().enumerate() {
            let error = |e: String| format!("{name}.toml {e}");
            let (data, style) = split(&read(name)?, &base).map_err(error)?;
            let layout: Layout = data.try_into().map_err(|e| error(format!("{e}")))?;
            layout.validate(i).map_err(error)?;
            views.push((layout, style));
        }
        if !(theme.size + 8..=100).contains(&bar.height)
            || !(0..=100).contains(&bar.margin)
            || [
                bar.gap,
                bar.workspace_gap,
                bar.workspace_padding,
                bar.module_padding,
                bar.edge_padding,
            ]
            .iter()
            .any(|v| *v > 60)
            || bar.modules.is_empty()
            || bar
                .modules
                .iter()
                .enumerate()
                .any(|(i, m)| bar.modules[..i].contains(m))
        {
            return Err("Invalid dimensions, font or duplicate/empty modules (see README)".into());
        }
        Ok(Self { theme, bar, views })
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Rect(pub f32, pub f32, pub f32, pub f32);
impl Rect {
    pub fn contains(self, x: f32, y: f32) -> bool {
        x >= self.0 && y >= self.1 && x < self.0 + self.2 && y < self.1 + self.3
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Workspace(u8),
    Media,
    Network,
    Bluetooth,
    Volume,
    Clock,
    Power,
    Toggle(usize),
    Choose(usize, usize),
    Round,
    Fade,
    Reset,
}
pub enum Paint {
    Box(Rect, Color, Color, f32, f32, Color),
    Label(Rect, String, f32, Color),
}
#[derive(Default)]
pub struct Scene {
    pub paint: Vec<Paint>,
    hits: Vec<(Rect, Action)>,
    pub animating: bool,
}
impl Scene {
    pub fn hit(&self, x: f32, y: f32) -> Option<Action> {
        self.hits
            .iter()
            .rev()
            .find(|h| h.0.contains(x, y))
            .map(|h| h.1)
    }
    fn label(&mut self, r: Rect, s: &str, size: f32, c: Color) {
        self.paint.push(Paint::Label(r, s.into(), size, c))
    }
    fn shape(&mut self, r: Rect, a: Color, b: Color, radius: f32) {
        self.paint.push(Paint::Box(r, a, b, radius, 0., a))
    }
}
pub struct Model {
    workspace: u8,
    playing: bool,
    wifi: bool,
    bt: bool,
    mute: bool,
    date: bool,
    pub open: [bool; 4],
    selected: [usize; 4],
    round: bool,
    fade: bool,
    pub(crate) start: Instant,
    from: f32,
}
impl Default for Model {
    fn default() -> Self {
        Self {
            workspace: 2,
            playing: true,
            wifi: true,
            bt: true,
            mute: false,
            date: true,
            open: [false; 4],
            selected: [0, 2, 0, 0],
            round: false,
            fade: false,
            start: Instant::now(),
            from: 0.,
        }
    }
}
impl Model {
    pub fn samples(&self) -> String {
        format!("circle={} faded={}", self.round, self.fade)
    }
    fn progress(&self, t: &Theme) -> f32 {
        if t.animation_ms == 0 {
            return self.round as u8 as f32;
        }
        let u = (self.start.elapsed().as_secs_f32() * 1000. / t.animation_ms.max(1) as f32).min(1.);
        let target = self.round as u8 as f32;
        target + (self.from - target) * (1. - u).powi(3)
    }
    pub fn activate(&mut self, a: Action, t: &Theme) {
        use Action::*;
        match a {
            Workspace(n) => self.workspace = n,
            Media => self.playing ^= true,
            Network => self.wifi ^= true,
            Bluetooth => self.bt ^= true,
            Volume => self.mute ^= true,
            Clock => self.date ^= true,
            Power => self.open[3] ^= true,
            Toggle(i) => self.open[i] ^= true,
            Choose(i, j) => self.selected[i] = j,
            Round => {
                self.from = self.progress(t);
                self.start = Instant::now();
                self.round ^= true
            }
            Fade => self.fade ^= true,
            Reset => {
                self.round = false;
                self.fade = false;
                self.from = 0.;
            }
        }
        eprintln!("mock {a:?}");
    }
}
pub struct View<'a> {
    pub config: &'a Config,
    pub model: &'a Model,
    pub hover: Option<Action>,
    pub pressed: Option<Action>,
}
impl View<'_> {
    fn button(&self, s: &mut Scene, r: Rect, text: &str, a: Action, active: bool) {
        let t = &self.config.theme;
        let hot = self.hover == Some(a);
        let down = self.pressed == Some(a) && hot;
        if hot || down {
            s.shape(
                r,
                if down { t.secondary } else { t.panel },
                t.panel,
                t.radius as f32,
            )
        }
        let title = if active || hot {
            format!("[{text}]")
        } else {
            text.into()
        };
        s.label(
            r,
            &title,
            t.size as f32,
            if hot {
                t.hot()
            } else if active {
                t.active()
            } else {
                t.foreground
            },
        );
        s.hits.push((r, a))
    }
    pub fn bar(&self, w: f32, h: f32) -> Scene {
        let mut s = Scene::default();
        let t = &self.config.theme;
        let b = &self.config.bar;
        let m = self.model;
        s.paint.push(Paint::Box(
            Rect(0., 0., w, h),
            t.background,
            t.background,
            t.radius as f32,
            t.border as f32,
            t.accent,
        ));
        let mut items = vec![];
        use Module::*;
        for module in &b.modules {
            match module {
                Workspaces => {
                    for n in [1, 2, 3, 5] {
                        items.push((n.to_string(), Some(Action::Workspace(n)), m.workspace == n))
                    }
                }
                Media => items.push((
                    if m.playing {
                        "II  NoMeansNo - Rags"
                    } else {
                        ">  Paused"
                    }
                    .into(),
                    Some(Action::Media),
                    false,
                )),
                Space => items.push((String::new(), None, false)),
                Network => items.push(("WiFi".into(), Some(Action::Network), !m.wifi)),
                Bluetooth => items.push(("BT".into(), Some(Action::Bluetooth), !m.bt)),
                Volume => items.push((
                    if m.mute { "Mute" } else { "64%" }.into(),
                    Some(Action::Volume),
                    m.mute,
                )),
                Clock => items.push((
                    if m.date {
                        "12/16/2026  4:20 PM"
                    } else {
                        "4:20 PM"
                    }
                    .into(),
                    Some(Action::Clock),
                    false,
                )),
                Power => items.push(("PWR".into(), Some(Action::Power), m.open[3])),
            }
        }
        // Brackets have a fixed slot, so activating a workspace never moves its neighbours.
        let mut row = Vec::new();
        let mut last_workspace = false;
        for (text, action, on) in items {
            let workspace = matches!(action, Some(Action::Workspace(_)));
            let gap = if row.is_empty() {
                0
            } else if workspace && last_workspace {
                b.workspace_gap
            } else {
                b.gap
            };
            let pad = if workspace {
                b.workspace_padding
            } else {
                b.module_padding
            };
            let width = if action.is_none() {
                0.
            } else {
                (text.len() + 2) as f32 * t.size as f32 * 0.615 + 2. * pad as f32
            };
            row.push((text, action, on, gap as f32, width));
            last_workspace = workspace;
        }
        let fixed = row.iter().map(|i| i.3 + i.4).sum::<f32>();
        let mut x = b.edge_padding as f32;
        let available = (w - 2. * x).max(0.);
        let scale = (available / fixed.max(1.)).min(1.);
        for (text, action, on, gap, width) in row {
            x += gap * scale;
            if let Some(a) = action {
                self.button(&mut s, Rect(x, 4., width * scale, h - 8.), &text, a, on);
                x += width * scale;
            } else {
                x += (available - fixed).max(0.)
            }
        }
        s
    }
}
pub const NAMES: [&str; 4] = [
    "Launcher",
    "Wallpaper picker",
    "Notifications",
    "Power menu",
];
// A single transform for paint and input keeps pointer targets aligned as
// Hyprland tiles a window smaller than the preferred layout.
struct Canvas {
    left: f32,
    top: f32,
    scale: f32,
}
impl Canvas {
    fn new(l: &Layout, w: f32, h: f32, content_w: f32, content_h: f32) -> Self {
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
    fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect(
            self.left + x * self.scale,
            self.top + y * self.scale,
            w * self.scale,
            h * self.scale,
        )
    }
}
impl View<'_> {
    fn frame(&self, w: f32, h: f32, t: &Theme) -> Scene {
        let mut scene = Scene::default();
        scene.paint.push(Paint::Box(
            Rect(0., 0., w, h),
            t.background,
            t.background,
            t.radius as f32,
            t.border as f32,
            t.accent,
        ));
        scene
    }
    pub fn lab(&self, w: f32, h: f32) -> Scene {
        let (l, t) = &self.config.views[4];
        let mut s = self.frame(w, h, t);
        let (cw, ch, gap, sh) = (
            l.item_width as f32,
            l.item_height as f32,
            l.gap as f32,
            l.switch_height.unwrap() as f32,
        );
        let width = cw * 3. + gap * 2.;
        let head = if l.title { 80. + gap } else { 0. };
        let canvas = Canvas::new(l, w, h, width, head + ch + 2. * (gap + sh));
        let unit = canvas.scale;
        let r = |x, y, a, b| canvas.rect(x, y, a, b);
        let size = t.size as f32 * unit;
        let radius = t.radius as f32 * unit;
        if l.title {
            s.label(
                r(0., 0., width, 28.),
                "S H E L L   /   0.1-dev3a",
                size * 0.88,
                t.accent,
            );
            s.label(
                r(0., 28., width, 52.),
                "Rendering playground",
                size * 1.65,
                t.foreground,
            );
        }
        let progress = self.model.progress(t);
        s.animating = (progress - self.model.round as u8 as f32).abs() > 0.0001;
        for (i, action) in [Action::Round, Action::Fade, Action::Reset]
            .into_iter()
            .enumerate()
        {
            let x = (cw + gap) * i as f32;
            let card = r(x, head, cw, ch);
            let on = match i {
                0 => self.model.round,
                1 => self.model.fade,
                _ => false,
            };
            let color = if self.hover == Some(action) {
                t.hot()
            } else if on {
                t.active()
            } else {
                t.panel
            };
            s.hits.push((card, action));
            s.paint
                .push(Paint::Box(card, t.panel, t.panel, radius, 2. * unit, color));
            let cx = x + cw / 2.;
            let cy = head + (ch - 45.) / 2.;
            let d = (cw * 0.55).min((ch - 45.) * 0.7);
            let label = match i {
                0 => {
                    let tint = if on { t.active() } else { t.secondary };
                    s.paint.push(Paint::Box(
                        r(cx - d / 2., cy - d / 2., d, d),
                        tint,
                        if on { t.secondary } else { t.accent },
                        d * unit * (0.04 + 0.46 * progress),
                        3. * unit,
                        t.foreground,
                    ));
                    if on { "Circle" } else { "Square" }
                }
                1 => {
                    for j in 0..3 {
                        let mut c = [t.accent, t.foreground, t.secondary][j];
                        c[3] = if on { 0.15 } else { 0.9 };
                        s.shape(
                            r(
                                cx + (j as f32 - 1.) * d * 0.31 - d * 0.4,
                                cy - d * 0.4,
                                d * 0.8,
                                d * 0.8,
                            ),
                            c,
                            c,
                            d * unit * 0.4,
                        );
                    }
                    if on { "Alpha 15%" } else { "Alpha 90%" }
                }
                _ => {
                    s.label(
                        r(x, cy - d * 0.54, cw, d * 0.78),
                        "Ag",
                        size.min(d * unit / 6.) * 3.4,
                        t.foreground,
                    );
                    s.label(
                        r(x, cy + d * 0.26, cw, d * 0.3),
                        "Åß  λ  →  0123",
                        size * 0.92,
                        t.secondary,
                    );
                    "Reset"
                }
            };
            s.label(
                r(x, head + ch - 49., cw, 40.),
                label,
                size,
                if on { t.active() } else { t.foreground },
            );
        }
        let sw = (width - gap) / 2.;
        for (i, name) in NAMES.iter().enumerate() {
            let x = (sw + gap) * (i % 2) as f32;
            let y = head + ch + gap + (sh + gap) * (i / 2) as f32;
            let row = r(x, y, sw, sh);
            let on = self.model.open[i];
            let action = Action::Toggle(i);
            let edge = if self.hover == Some(action) {
                t.hot()
            } else {
                t.panel
            };
            s.paint
                .push(Paint::Box(row, t.panel, t.panel, radius, 2. * unit, edge));
            s.label(r(x, y, sw - 82., sh), name, size, t.foreground);
            let track = if on { t.active() } else { t.background };
            s.shape(
                r(x + sw - 74., y + sh / 2. - 14., 56., 28.),
                track,
                track,
                14. * unit,
            );
            let knob = if on { t.background } else { t.secondary };
            s.shape(
                r(
                    x + sw - if on { 43. } else { 71. },
                    y + sh / 2. - 11.,
                    22.,
                    22.,
                ),
                knob,
                knob,
                11. * unit,
            );
            s.hits.push((row, action));
        }
        s
    }
    pub fn preview(&self, i: usize, w: f32, h: f32) -> Scene {
        let (l, t) = &self.config.views[i];
        let mut s = self.frame(w, h, t);
        let (a, b, g) = (l.item_width as f32, l.item_height as f32, l.gap as f32);
        let rows = l.rows.unwrap_or(1) as usize;
        let cols = l.columns.unwrap_or(1) as usize;
        let search = l.search_height.unwrap_or(0) as f32;
        let art = if l.show_art.unwrap_or(false) {
            b + g
        } else {
            0.
        };
        let head = if l.title {
            40. + g
        } else if l.show_close && (i == 1 || i == 3) {
            28. + g
        } else {
            0.
        };
        let (width, height) = match i {
            0 => (a, search + rows as f32 * (b + g)),
            1 => (cols as f32 * (a + g) - g, rows as f32 * (b + g) - g),
            2 => (art + a + if l.show_close { 36. } else { 0. }, b),
            _ => (3. * a + 2. * g, b),
        };
        let canvas = Canvas::new(l, w, h, width, height + head);
        let unit = canvas.scale;
        let r = |x, y, w, h| canvas.rect(x, y + head, w, h);
        let size = t.size as f32 * unit;
        let radius = t.radius as f32 * unit;
        let fg = t.foreground;
        let muted = t.secondary;
        let panel = t.panel;
        let accent = t.accent;
        if l.title {
            s.label(
                canvas.rect(0., 0., if l.show_close { width - 48. } else { width }, 40.),
                NAMES[i],
                size * 1.16,
                fg,
            )
        }
        let selected = |j| self.model.selected[i] == j;
        let outline = |j| {
            if self.hover == Some(Action::Choose(i, j)) {
                t.hot()
            } else if selected(j) {
                t.active()
            } else {
                panel
            }
        };
        match i {
            0 => {
                let field = r(0., 0., if l.show_close { a - 44. } else { a }, search);
                s.shape(field, panel, panel, radius);
                s.label(field, "Search applications…", size, muted);
                for (j, (app, kind)) in [
                    ("Kitty", "Terminal"),
                    ("Firefox", "Browser"),
                    ("Kate", "Editor"),
                    ("Tauon", "Music"),
                    ("Dolphin", "Files"),
                    ("Calculator", "Utility"),
                ]
                .iter()
                .take(rows)
                .enumerate()
                {
                    let y = search + g + (b + g) * j as f32;
                    let row = r(0., y, a, b);
                    let fill = if selected(j) { panel } else { t.background };
                    s.paint
                        .push(Paint::Box(row, fill, fill, radius, 1.5 * unit, outline(j)));
                    let d = (b - 10.).min(36.);
                    let tile = r(10., y + (b - d) * 0.5, d, d);
                    let tint = if selected(j) { t.active() } else { muted };
                    s.shape(tile, tint, tint, 7. * unit);
                    s.label(tile, &app[..1], size, t.background);
                    s.label(r(d + 14., y, a * 0.57 - d - 14., b), app, size, fg);
                    s.label(r(a * 0.58, y, a * 0.4, b), kind, size * 0.84, muted);
                    s.hits.push((row, Action::Choose(i, j)));
                }
            }
            1 => {
                for j in 0..rows * cols {
                    let x = (a + g) * (j % cols) as f32;
                    let y = (b + g) * (j / cols) as f32;
                    let tile = r(x, y, a, b);
                    let hue = j as f32 * 2.4;
                    let channel = |offset: f32| 0.49 + 0.29 * (hue + offset).cos();
                    let sky = [channel(0.), channel(2.), channel(4.), 1.];
                    s.paint.push(Paint::Box(
                        tile,
                        sky,
                        t.background,
                        radius,
                        3. * unit,
                        outline(j),
                    ));
                    let d = b.min(a) * 0.3;
                    let sun = r(
                        x + (a - d) * (0.14 + (j * 29 % 72) as f32 * 0.01),
                        y + b * (0.14 + (j * 7 % 20) as f32 * 0.01),
                        d,
                        d,
                    );
                    s.shape(sun, fg, accent, d * unit * 0.5);
                    for k in 0..3 {
                        let c = [0.11, 0.1, 0.14, 0.52];
                        let len = a * (0.35 + ((k * 41 + j * 17) % 46) as f32 * 0.01);
                        s.shape(
                            r(
                                x + (a - len) * 0.5,
                                y + b * (0.62 + k as f32 * 0.09),
                                len,
                                b * 0.04,
                            ),
                            c,
                            c,
                            2. * unit,
                        );
                    }
                    s.hits.push((tile, Action::Choose(i, j)));
                }
            }
            2 => {
                if art > 0. {
                    let cover = r(0., 0., b, b);
                    s.shape(cover, muted, panel, radius);
                    s.label(cover, "♫", size * 1.85, fg);
                }
                s.label(r(art, 0., a, b * 0.54), "NoMeansNo – Rags", size, fg);
                s.label(
                    r(art, b * 0.54, a, b * 0.46),
                    "Tauon  /  Now playing",
                    size * 0.76,
                    accent,
                );
            }
            _ => {
                for (j, (icon, name)) in
                    [("⏻", "Power off"), ("↻", "Reboot"), ("↺", "Restart shell")]
                        .iter()
                        .enumerate()
                {
                    let x = (a + g) * j as f32;
                    let tile = r(x, 0., a, b);
                    s.paint.push(Paint::Box(
                        tile,
                        panel,
                        t.background,
                        radius,
                        2. * unit,
                        outline(j),
                    ));
                    s.label(
                        r(x, b * 0.05, a, b * 0.55),
                        icon,
                        size * 2.,
                        if selected(j) { t.active() } else { muted },
                    );
                    s.label(r(x, b * 0.56, a, b * 0.4), name, size * 0.88, fg);
                    s.hits.push((tile, Action::Choose(i, j)));
                }
            }
        }
        if l.show_close {
            let close = Rect(w - 49., 7., 40., 40.);
            s.hits.push((close, Action::Toggle(i)));
            s.label(
                close,
                "×",
                t.size as f32 * 1.35,
                if self.hover == Some(Action::Toggle(i)) {
                    t.hot()
                } else {
                    fg
                },
            );
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reorder_and_hide() {
        let mut c = Config::fixture();
        let model = Model::default();
        c.bar.modules = vec![Module::Power, Module::Space, Module::Volume];
        let v = View {
            config: &c,
            model: &model,
            hover: None,
            pressed: None,
        };
        for w in [800., 1366., 1920., 2560.] {
            let scene = v.bar(w, 38.);
            assert_eq!(scene.hit(25., 14.), Some(Action::Power));
            assert_eq!(scene.hit(w - 25., 14.), Some(Action::Volume));
            assert_eq!(scene.hit(w / 2., 14.), None);
        }
    }
    #[test]
    fn hidden_close_has_no_label_or_hit_area() {
        let c = Config::fixture();
        let model = Model::default();
        let view = View {
            config: &c,
            model: &model,
            hover: None,
            pressed: None,
        };
        for (i, (layout, _)) in c.views.iter().take(4).enumerate() {
            let (w, h) = layout.dimensions();
            let scene = view.preview(i, w as f32, h as f32);
            assert!(!scene.hits.iter().any(|(_, a)| *a == Action::Toggle(i)));
            assert!(
                !scene
                    .paint
                    .iter()
                    .any(|p| matches!(p,Paint::Label(_,s,_,_) if s=="×"))
            );
        }
    }
    #[test]
    fn switches_and_close() {
        let mut c = Config::fixture();
        for (layout, _) in c.views.iter_mut().take(4) {
            layout.show_close = true;
        }
        let mut model = Model::default();
        for (i, (l, _)) in c.views.iter().take(4).enumerate() {
            let (w, h) = l.dimensions();
            let v = View {
                config: &c,
                model: &model,
                hover: None,
                pressed: None,
            };
            let hit = v
                .lab(780., 560.)
                .hit(80. + 364. * (i % 2) as f32, 400. + 76. * (i / 2) as f32);
            assert_eq!(hit, Some(Action::Toggle(i)));
            model.activate(hit.unwrap(), &c.theme);
            assert!(model.open[i]);
            let v = View {
                config: &c,
                model: &model,
                hover: None,
                pressed: None,
            };
            let close = v.preview(i, w as f32, h as f32).hit(w as f32 - 30., 27.);
            assert_eq!(close, hit);
            model.activate(close.unwrap(), &c.theme);
            assert!(!model.open[i]);
        }
    }
    #[test]
    fn invalid() {
        let theme = include_str!("../tests/defaults/theme.toml");
        let bar = include_str!("../tests/defaults/bar.toml");
        assert!(Config::load(|_| Ok(theme.replace("fabd2f", "oops"))).is_err());
        assert!(
            Config::load(|n| Ok(if n == "theme" {
                theme.into()
            } else {
                bar.replace("media", "power")
            }))
            .is_err()
        );
    }
    #[test]
    fn interaction() {
        let c = Config::fixture();
        let mut m = Model::default();
        let v = View {
            config: &c,
            model: &m,
            hover: None,
            pressed: None,
        };
        assert_eq!(v.lab(780., 560.).hit(120., 315.), Some(Action::Round));
        assert_eq!(v.bar(1920., 38.).hit(0., 0.), None);
        m.activate(Action::Round, &c.theme);
        assert!(m.round);
        m.activate(Action::Reset, &c.theme);
        assert!(!m.round)
    }
}

#[cfg(test)]
mod configuration_tests {
    use super::*;
    fn edited(file: &str, from: &str, to: &str) -> Result<Config, String> {
        Config::load(|name| {
            let input = fs::read_to_string(format!("tests/defaults/{name}.toml")).unwrap();
            Ok(if name == file {
                assert!(input.contains(from));
                input.replace(from, to)
            } else {
                input
            })
        })
    }
    #[test]
    fn inherits_global_and_scopes_overrides() {
        let shared = edited("theme", "size = 17", "size = 19").unwrap();
        assert!(shared.views.iter().all(|(_, t)| t.size == 19));
        let isolated = edited(
            "launcher",
            "[style]",
            "[style]\nsize = 20\nhover = \"#ff0000\"",
        )
        .unwrap();
        assert_eq!(isolated.views[0].1.size, 20);
        assert_eq!(isolated.views[0].1.hot(), [1., 0., 0., 1.]);
        assert_eq!(isolated.views[1].1.size, 17);
        assert_eq!(isolated.theme.size, 17);
    }
    #[test]
    fn rejects_bad_candidates() {
        for (name, from, to) in [
            ("wallpaper", "columns = 5", "columns = 0"),
            ("notifications", "top-right", "north"),
            ("power", "[style]", "[style]\naccent = \"#zz1234\""),
            ("launcher", "rows = 6", "rows = 7"),
            ("playground", "gap = 16", "gapp = 16"),
        ] {
            assert!(edited(name, from, to).err().unwrap().contains(name));
        }
    }
    #[test]
    fn grid_and_hit_targets_resize_together() {
        let c = edited("wallpaper", "columns = 5", "columns = 3").unwrap();
        let m = Model::default();
        let v = View {
            config: &c,
            model: &m,
            hover: None,
            pressed: None,
        };
        for (w, h) in [(820., 384.), (350., 250.), (1300., 800.)] {
            let scene = v.preview(1, w, h);
            assert_eq!(scene.hits.len(), 9);
            for (r, a) in &scene.hits {
                assert_eq!(scene.hit(r.0 + r.2 / 2., r.1 + r.3 / 2.), Some(*a));
            }
        }
    }
    #[test]
    fn zero_duration_settles_on_click() {
        let c = edited("playground", "[style]", "[style]\nanimation_ms = 0").unwrap();
        let mut m = Model::default();
        m.activate(Action::Round, &c.views[4].1);
        assert_eq!(m.progress(&c.views[4].1), 1.);
    }
}
