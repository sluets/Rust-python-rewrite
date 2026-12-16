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
            || bar.gap > 60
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
    power: bool,
    round: bool,
    fade: bool,
    start: Instant,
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
            power: false,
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
            Power => self.power ^= true,
            Round => {
                self.from = self.progress(t);
                self.start = Instant::now();
                self.round ^= true
            }
            Fade => self.fade ^= true,
            Reset => *self = Self::default(),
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
                Power => items.push(("PWR".into(), Some(Action::Power), m.power)),
            }
        }
        let gap = b.gap as f32;
        let width = |v: &str| {
            if v.is_empty() {
                0.
            } else {
                (v.len() + 2) as f32 * t.size as f32 * 0.64 + 4.
            }
        };
        let fixed = items.iter().map(|i| width(&i.0)).sum::<f32>();
        let available = (w - 20. - gap * (items.len() - 1) as f32).max(0.);
        let mut x = 10.;
        for (text, a, on) in items {
            if let Some(a) = a {
                let len = width(&text) * (available / fixed).min(1.);
                self.button(&mut s, Rect(x, 4., len, h - 8.), &text, a, on);
                x += len
            } else {
                x += (available - fixed).max(0.)
            }
            x += gap;
        }
        s
    }
    pub fn lab(&self, w: f32, h: f32) -> Scene {
        let t = &self.config.theme;
        let mut s = Scene::default();
        let round = t.radius as f32;
        let unit = (w / 780.).min(h / 480.).clamp(0.1, 1.5);
        let rect = |x: f32, y: f32, width: f32, height: f32| {
            Rect(
                (w - 780. * unit) / 2. + x * unit,
                (h - 480. * unit) / 2. + y * unit,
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
            "S H E L L   /   0.1-dev1",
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
            ("Radius", Action::Round),
            ("Alpha", Action::Fade),
            ("Reset", Action::Reset),
        ]
        .iter()
        .enumerate()
        {
            let x = 32. + 244. * i as f32;
            s.shape(rect(x, 128., 228., 228.), t.panel, t.panel, round);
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
                        c[3] = if self.model.fade { 0.23 } else { 0.73 };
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
        s.label(
            rect(20., 380., 740., 32.),
            "Click Radius or Alpha to change the samples",
            size,
            t.foreground,
        );
        s.label(
            rect(20., 418., 740., 28.),
            "Live TOML   /   EGL + GLES 3   /   Cosmic Text",
            size * 0.84,
            t.secondary,
        );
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
        assert_eq!(v.lab(780., 480.).hit(120., 315.), Some(Action::Round));
        assert_eq!(v.bar(1920., 38.).hit(0., 0.), None);
        m.activate(Action::Round, &c.theme);
        assert!(m.round);
        m.activate(Action::Reset, &c.theme);
        assert!(!m.round)
    }
}
