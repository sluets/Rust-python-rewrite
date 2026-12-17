#![forbid(unsafe_code)]
use serde::Deserialize;
use std::fs;
pub type Color = [f32; 4];
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    pub border_gradient: Option<BorderGradient>,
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
    pub radius_top_left: Option<u32>,
    pub radius_top_right: Option<u32>,
    pub radius_bottom_right: Option<u32>,
    pub radius_bottom_left: Option<u32>,
    pub border: u32,
    pub animation_ms: u32,
}
fn optional_color<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Color>, D::Error> {
    color(d).map(Some)
}
impl Theme {
    pub fn corners(&self) -> [Option<u32>; 4] {
        [
            self.radius_top_left,
            self.radius_top_right,
            self.radius_bottom_right,
            self.radius_bottom_left,
        ]
    }
    pub(crate) fn hot(&self) -> Color {
        self.hover.unwrap_or(self.secondary)
    }
    pub(crate) fn active(&self) -> Color {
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
#[derive(Deserialize, PartialEq, Eq, Hash, Debug, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Module {
    Workspaces,
    Media,
    Space,
    Network,
    Bluetooth,
    Volume,
    Timer,
    Tray,
    Clock,
    Power,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bar {
    pub namespace: Option<String>,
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
    #[serde(default)]
    pub limits: std::collections::HashMap<Module, [u32; 2]>,
    #[serde(default)]
    pub widths: std::collections::HashMap<Module, u32>,
    #[serde(default)]
    pub brackets: Brackets,
    #[serde(default)]
    pub hover: BarHover,
}
#[derive(Deserialize, Debug, PartialEq, Clone, Copy)]
#[serde(deny_unknown_fields)]
pub struct BorderGradient {
    pub enabled: bool,
    #[serde(deserialize_with = "color")]
    pub start: Color,
    #[serde(deserialize_with = "color")]
    pub end: Color,
    #[serde(default)]
    pub angle: i32,
}
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Brackets {
    pub font: Option<String>,
    pub size: Option<u32>,
    pub bold: Option<bool>,
    pub enabled: Option<bool>,
    #[serde(default, deserialize_with = "optional_color")]
    pub color: Option<Color>,
}
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct BarHover {
    #[serde(default, deserialize_with = "optional_color")]
    pub background: Option<Color>,
    #[serde(default, deserialize_with = "optional_color")]
    pub text: Option<Color>,
    #[serde(default, deserialize_with = "optional_color")]
    pub brackets: Option<Color>,
    #[serde(default, deserialize_with = "optional_color")]
    pub border: Option<Color>,
    #[serde(default, deserialize_with = "optional_color")]
    pub pressed: Option<Color>,
}
fn edge() -> u32 {
    10
}
pub const FILES: [&str; 11] = [
    "launcher",
    "wallpaper",
    "notifications",
    "power",
    "clock",
    "media",
    "tray",
    "burst",
    "calculator",
    "timer",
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
pub struct Icons {
    pub size: Option<u32>,
    pub enabled: Option<bool>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    pub app_id: Option<String>,
    pub window_title: Option<String>,
    pub namespace: Option<String>,
    pub icons: Option<Icons>,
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
fn identifier(value: &Option<String>) -> bool {
    value.as_ref().is_none_or(|s| {
        !s.is_empty()
            && s.len() <= 128
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    })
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
            3..=9 => true,
            _ => matches!(self.switch_height, Some(32..=130)) && self.position == Position::Window,
        };
        if self
            .icons
            .as_ref()
            .is_some_and(|icons| i != 0 || icons.size.is_some_and(|s| !(12..=96).contains(&s)))
        {
            return Err("icons belongs to launcher.toml and size must be 12–96".into());
        }
        if !identifier(&self.app_id)
            || !identifier(&self.namespace)
            || self.window_title.as_ref().is_some_and(|v| {
                v.trim().is_empty() || v.len() > 128 || v.chars().any(char::is_control)
            })
        {
            return Err("invalid window identity".into());
        }
        if !valid
            || self.columns.is_some() != (i == 1)
            || self.rows.is_some() != (i < 2)
            || self.search_height.is_some() != (i == 0)
            || self.show_art.is_some() != (i == 2)
            || self.switch_height.is_some() != (i == 10)
            || !(200..=3840).contains(&self.width)
            || !(80..=2160).contains(&self.height)
            || self.padding > 96
            || self.gap > 64
            || self.margin > 300
            || !(64..=1600).contains(&self.item_width)
            || !(28..=800).contains(&self.item_height)
            || self.item_width < [240, 80, 120, 90, 280, 300, 300, 300, 280, 320, 140][i]
            || self.item_height < [32, 48, 40, 72, 330, 150, 222, 270, 360, 260, 140][i]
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
        || t.corners().into_iter().flatten().any(|r| r > 64)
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
    let mut overrides = match data.remove("style") {
        None => toml::Table::new(),
        Some(toml::Value::Table(v)) => v,
        _ => return Err("expected [style]".into()),
    };
    // Preserve dev4b's top-level table and inherit individual gradient fields.
    if let Some(gradient) = data.remove("border_gradient")
        && overrides
            .insert("border_gradient".into(), gradient)
            .is_some()
    {
        return Err("define border_gradient only once".into());
    }
    if let (Some(toml::Value::Table(shared)), Some(toml::Value::Table(local))) = (
        base.get("border_gradient"),
        overrides.get_mut("border_gradient"),
    ) {
        for (key, value) in shared {
            local.entry(key.clone()).or_insert_with(|| value.clone());
        }
    }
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
    pub(crate) fn load(read: impl Fn(&str) -> Result<String, String>) -> Result<Self, String> {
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
        if !identifier(&bar.namespace)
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
            || bar
                .limits
                .iter()
                .any(|(m, [lo, hi])| *m == Module::Space || lo > hi || *hi > 3840 || *hi == 0)
            || bar
                .widths
                .iter()
                .any(|(m, w)| *m == Module::Space || *w > 3840)
            || bar
                .brackets
                .font
                .as_ref()
                .is_some_and(|f| f.trim().is_empty())
            || bar.brackets.size.is_some_and(|s| !(6..=96).contains(&s))
            || bar.modules.is_empty()
            || bar
                .modules
                .iter()
                .enumerate()
                .any(|(i, m)| bar.modules[..i].contains(m))
        {
            return Err(
                "bar.toml invalid dimensions, font, widths, brackets or module list (see README)"
                    .into(),
            );
        }
        Ok(Self { theme, bar, views })
    }
}

#[test]
fn window_identity_validation() {
    for value in ["", "invalid id", "bad\0name"] {
        assert!(!identifier(&Some(value.into())));
    }
    assert!(identifier(&Some("hyprshell.wallpaper".into())));
    let config = Config::fixture();
    assert_eq!(config.views.len(), 11);
    assert_eq!(config.views[4].0.app_id.as_deref(), Some("hyprshell.clock"));
}
