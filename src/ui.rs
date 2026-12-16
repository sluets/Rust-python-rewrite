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
    pub font: String,
    pub size: u32,
    pub radius: u32,
    pub border: u32,
    pub animation_ms: u32,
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
pub struct Config {
    pub theme: Theme,
    pub bar: Bar,
}
impl Config {
    #[cfg(test)]
    pub fn fixture() -> Self {
        Self::parse(
            include_str!("../tests/defaults/theme.toml"),
            include_str!("../tests/defaults/bar.toml"),
        )
        .unwrap()
    }
    pub fn read() -> Result<Self, String> {
        let read = |f: &str| fs::read_to_string(f).map_err(|e| format!("{f} {e}"));
        Self::parse(&read("config/theme.toml")?, &read("config/bar.toml")?)
    }
    fn parse(theme: &str, bar: &str) -> Result<Self, String> {
        let theme: Theme = toml::from_str(theme).map_err(|e| format!("theme.toml {e}"))?;
        let bar: Bar = toml::from_str(bar).map_err(|e| format!("bar.toml {e}"))?;
        if !(10..=32).contains(&theme.size)
            || theme.radius > 64
            || theme.border > 6
            || theme.animation_ms > 2000
            || theme.font.trim().is_empty()
            || !(theme.size + 8..=100).contains(&bar.height)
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
        Ok(Self { theme, bar })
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
    fn progress(&self, t: &Theme) -> f32 {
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
            if active || hot {
                t.accent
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
    pub fn lab(&self, w: f32, h: f32) -> Scene {
        let t = &self.config.theme;
        let mut s = Scene::default();
        let round = t.radius as f32;
        let unit = (w / 780.).min(h / 560.).clamp(0.1, 1.5);
        let rect = |x: f32, y: f32, width: f32, height: f32| {
            Rect(
                (w - 780. * unit) / 2. + x * unit,
                (h - 560. * unit) / 2. + y * unit,
                width * unit,
                height * unit,
            )
        };
        let size = t.size as f32 * unit;
        s.paint.push(Paint::Box(
            Rect(0., 0., w, h),
            t.background,
            t.background,
            round,
            t.border as f32,
            t.panel,
        ));
        s.label(
            rect(28., 22., 724., 32.),
            "S H E L L   /   0.1-dev2",
            size,
            t.accent,
        );
        s.label(
            rect(28., 56., 724., 48.),
            "Rendering playground",
            size * 1.75,
            t.foreground,
        );
        let progress = self.model.progress(t);
        s.animating = (progress - self.model.round as u8 as f32).abs() > 0.0001;
        for (i, (name, a)) in [
            (
                if self.model.round { "Circle" } else { "Square" },
                Action::Round,
            ),
            (
                if self.model.fade {
                    "Alpha 15%"
                } else {
                    "Alpha 90%"
                },
                Action::Fade,
            ),
            ("Reset", Action::Reset),
        ]
        .iter()
        .enumerate()
        {
            let x = 32. + 244. * i as f32;
            let card = rect(x, 128., 228., 228.);
            s.hits.push((card, *a));
            let border = if self.hover == Some(*a) {
                t.accent
            } else {
                t.panel
            };
            s.paint
                .push(Paint::Box(card, t.panel, t.panel, round, 2. * unit, border));
            match i {
                0 => s.paint.push(Paint::Box(
                    rect(x + 54., 158., 120., 120.),
                    t.accent,
                    t.secondary,
                    unit * (6. + 54. * progress),
                    3. * unit,
                    t.foreground,
                )),
                1 => {
                    for j in 0..3 {
                        let mut c = [t.accent, t.foreground, t.secondary][j];
                        c[3] = if self.model.fade { 0.15 } else { 0.90 };
                        s.shape(
                            rect(x + 26. + j as f32 * 38., 168., 100., 100.),
                            c,
                            c,
                            50. * unit,
                        )
                    }
                }
                _ => {
                    s.label(rect(x, 148., 228., 86.), "Ag", size * 3.6, t.foreground);
                    s.label(
                        rect(x, 242., 228., 35.),
                        "Åß  λ  →  0123",
                        size,
                        t.secondary,
                    )
                }
            }
            self.button(
                &mut s,
                rect(x + 10., 298., 208., 44.),
                name,
                *a,
                match i {
                    0 => self.model.round,
                    1 => self.model.fade,
                    _ => false,
                },
            );
        }
        for (i, name) in NAMES.iter().enumerate() {
            let x = 32. + 364. * (i % 2) as f32;
            let y = 380. + 76. * (i / 2) as f32;
            let r = rect(x, y, 352., 64.);
            let on = self.model.open[i];
            let action = Action::Toggle(i);
            let edge = if self.hover == Some(action) {
                t.accent
            } else {
                t.panel
            };
            s.paint
                .push(Paint::Box(r, t.panel, t.panel, round, 2. * unit, edge));
            s.label(rect(x + 8., y, 242., 64.), name, size, t.foreground);
            let track = if on { t.accent } else { t.background };
            s.shape(rect(x + 270., y + 18., 56., 28.), track, track, 14. * unit);
            let knob = if on { t.background } else { t.secondary };
            s.shape(
                rect(x + if on { 301. } else { 273. }, y + 21., 22., 22.),
                knob,
                knob,
                11. * unit,
            );
            s.hits.push((r, action));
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
pub const SIZES: [(i32, i32); 4] = [(460, 400), (820, 440), (356, 118), (540, 220)];
impl View<'_> {
    pub fn preview(&self, i: usize, w: f32, h: f32) -> Scene {
        let t = &self.config.theme;
        let mut s = Scene::default();
        let (bw, bh) = SIZES[i];
        let unit = (w / bw as f32).min(h / bh as f32).min(1.45);
        let r = |x: f32, y: f32, a: f32, b: f32| {
            Rect(
                (w - bw as f32 * unit) * 0.5 + x * unit,
                (h - bh as f32 * unit) * 0.5 + y * unit,
                a * unit,
                b * unit,
            )
        };
        let size = t.size.min(21) as f32 * unit;
        let radius = t.radius as f32 * unit;
        let accent = t.accent;
        let fg = t.foreground;
        let muted = t.secondary;
        let panel = t.panel;
        s.paint.push(Paint::Box(
            Rect(0., 0., w, h),
            t.background,
            t.background,
            radius,
            t.border as f32,
            accent,
        ));
        let close = r(bw as f32 - 49., 9., 40., 40.);
        s.hits.push((close, Action::Toggle(i)));
        s.label(
            close,
            "×",
            size * 1.35,
            if self.hover == Some(Action::Toggle(i)) {
                accent
            } else {
                fg
            },
        );
        let selected = |j| self.model.selected[i] == j;
        let outline = |j| {
            if selected(j) {
                accent
            } else if self.hover == Some(Action::Choose(i, j)) {
                muted
            } else {
                panel
            }
        };
        match i {
            0 => {
                let search = r(18., 16., 386., 48.);
                s.shape(search, panel, panel, radius);
                s.label(search, "Search applications…", size, muted);
                for (j, (app, kind)) in [
                    ("Kitty", "Terminal"),
                    ("Firefox", "Browser"),
                    ("Kate", "Editor"),
                    ("Tauon", "Music"),
                    ("Dolphin", "Files"),
                    ("Calculator", "Utility"),
                ]
                .iter()
                .enumerate()
                {
                    let y = 80. + 51. * j as f32;
                    let row = r(18., y, 424., 46.);
                    let color = if selected(j) { panel } else { t.background };
                    s.paint.push(Paint::Box(
                        row,
                        color,
                        color,
                        radius,
                        1.5 * unit,
                        outline(j),
                    ));
                    let tile = r(30., y + 7., 32., 32.);
                    let tint = if selected(j) { accent } else { muted };
                    s.shape(tile, tint, tint, 7. * unit);
                    s.label(tile, &app[..1], size, t.background);
                    s.label(r(66., y, 180., 46.), app, size, fg);
                    s.label(r(286., y, 144., 46.), kind, size * 0.84, muted);
                    s.hits.push((row, Action::Choose(i, j)));
                }
            }
            1 => {
                s.label(r(0., 12., 820., 48.), "Wallpapers", size * 1.25, fg);
                // Procedural swatches stand in for the private wallpaper collection.
                for j in 0..15 {
                    let x = 20. + 157. * (j % 5) as f32;
                    let y = 76. + 116. * (j / 5) as f32;
                    let tile = r(x, y, 150., 100.);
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
                    let sun = r(
                        x + 18. + (j * 29 % 82) as f32,
                        y + 15. + (j * 7 % 22) as f32,
                        30.,
                        30.,
                    );
                    s.shape(sun, fg, accent, 15. * unit);
                    for k in 0..3 {
                        let c = [0.11, 0.1, 0.14, 0.52];
                        let width = 55. + ((k * 41 + j * 17) % 65) as f32;
                        s.shape(
                            r(x + 75. - width / 2., y + 62. + k as f32 * 9., width, 4.),
                            c,
                            c,
                            2. * unit,
                        );
                    }
                    s.hits.push((tile, Action::Choose(i, j)));
                }
            }
            2 => {
                let art = r(16., 24., 70., 70.);
                s.shape(art, muted, panel, radius);
                s.label(art, "♫", size * 1.85, fg);
                s.label(r(90., 18., 211., 40.), "NoMeansNo – Rags", size, fg);
                s.label(
                    r(90., 57., 211., 36.),
                    "Tauon  /  Now playing",
                    size * 0.76,
                    accent,
                );
            }
            _ => {
                s.label(r(0., 16., 540., 42.), "Power menu", size * 1.2, fg);
                for (j, (icon, name)) in
                    [("⏻", "Power off"), ("↻", "Reboot"), ("↺", "Restart shell")]
                        .iter()
                        .enumerate()
                {
                    let x = 18. + 170. * j as f32;
                    let tile = r(x, 72., 164., 128.);
                    s.paint.push(Paint::Box(
                        tile,
                        panel,
                        t.background,
                        radius,
                        2. * unit,
                        outline(j),
                    ));
                    s.label(
                        r(x, 80., 164., 67.),
                        icon,
                        size * 2.,
                        if selected(j) { accent } else { muted },
                    );
                    s.label(r(x, 146., 164., 40.), name, size * 0.88, fg);
                    s.hits.push((tile, Action::Choose(i, j)));
                }
            }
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
    fn switches_and_close() {
        let c = Config::fixture();
        let mut model = Model::default();
        for (i, &(w, h)) in SIZES.iter().enumerate() {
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
        assert!(Config::parse(&theme.replace("fabd2f", "oops"), bar).is_err());
        assert!(Config::parse(theme, &bar.replace("media", "power")).is_err());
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
