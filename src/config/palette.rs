//! Resolve named colors once while constructing the candidate configuration.
//! Only known color fields are rewritten, never text, fonts or window identities.
use serde::Deserialize;
use std::collections::BTreeMap;
use toml::{Table, Value};

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Palette {
    colors: BTreeMap<String, String>,
}

fn valid_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 96
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
}

impl Palette {
    pub(super) fn load(
        base: &mut Table,
        read: &impl Fn(&str) -> Result<String, String>,
    ) -> Result<Self, String> {
        let selector = base.remove("theme");
        // A complete working copy never follows its provenance label back to a preset.
        let (path, palette) = if let Some(colors) = base.remove("colors") {
            let colors = colors
                .try_into()
                .map_err(|e| format!("Invalid [colors]: {e}"))?;
            ("theme.toml".to_owned(), Self { colors })
        } else if let Some(selector) = selector {
            let name = selector
                .as_str()
                .filter(|s| valid_name(s))
                .ok_or("Invalid legacy palette name")?;
            let path = format!("themes/{name}");
            let text = read(&path)?;
            let mut legacy: Table = toml::from_str(&text).map_err(|e| format!("{path}: {e}"))?;
            let colors = legacy
                .remove("colors")
                .ok_or("Missing [colors]")?
                .try_into()
                .map_err(|e| format!("{path}: {e}"))?;
            (path, Self { colors })
        } else {
            return Ok(Self::default());
        };
        if palette.colors.is_empty() {
            return Err(format!("{path}.toml: empty [colors]"));
        }
        for (key, raw) in &palette.colors {
            let hex = raw.strip_prefix('#').unwrap_or(raw);
            if !valid_name(key)
                || !matches!(hex.len(), 6 | 8)
                || !hex.bytes().all(|b| b.is_ascii_hexdigit())
            {
                return Err(format!(
                    "{path}.toml: invalid color {key:?} (expected RRGGBB or RRGGBBAA)"
                ));
            }
        }
        Ok(palette)
    }

    pub(super) fn fields(&self, table: &mut Table, keys: &[&str]) -> Result<(), String> {
        for &key in keys {
            if let Some(Value::String(value)) = table.get_mut(key)
                && let Some(name) = value.strip_prefix('$')
            {
                *value = self
                    .colors
                    .get(name)
                    .ok_or_else(|| format!("unknown color ${name} for {key}"))?
                    .clone();
            }
        }
        Ok(())
    }

    pub(super) fn style(&self, style: &mut Table) -> Result<(), String> {
        self.fields(
            style,
            &[
                "background",
                "panel",
                "foreground",
                "accent",
                "secondary",
                "hover",
                "selected",
            ],
        )?;
        if let Some(Value::Table(gradient)) = style.get_mut("border_gradient") {
            self.fields(gradient, &["start", "end"])?;
        }
        Ok(())
    }

    pub(super) fn bar(&self, data: &mut Table) -> Result<(), String> {
        if let Some(Value::Table(hover)) = data.get_mut("hover") {
            self.fields(
                hover,
                &["background", "text", "brackets", "border", "pressed"],
            )?;
        }
        if let Some(Value::Table(brackets)) = data.get_mut("brackets") {
            self.fields(brackets, &["color"])?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::config::Config;

    fn sample(name: &str, colors: &str, power: &str) -> Result<Config, String> {
        Config::load(|file| match file {
            "theme" => Ok(format!(
                r##"theme="{name}"
[style]
font="$not_a_color"
size=17
border=2
radius=10
animation_ms=180
background="$bg"
background_opacity=0.95
panel="$bg"
foreground="#fbf1c7"
secondary="$fg"
accent="$fg"
[border_gradient]
enabled=true
start="$fg"
end="$bg"
angle=0"##
            )),
            "themes/test" => Ok(format!("[colors]\n{colors}")),
            "bar" => Ok(r#"modules=["clock"]
height=38
margin=0
gap=1
[brackets]
color="$fg"
[hover]
background="$bg"
text="$fg"
brackets="$fg"
border="$fg"
pressed="$fg""#
                .into()),
            "power" => Ok(format!(
                "{}\n{power}",
                include_str!("../../tests/defaults/power.toml")
            )),
            _ => std::fs::read_to_string(format!("tests/defaults/{file}.toml"))
                .map_err(|e| e.to_string()),
        })
    }
    const COLORS: &str = "bg='112233'\nfg='aabbcc'";
    #[test]
    fn shared_palette_scoped_override_and_gradient() {
        let c = sample(
            "test",
            COLORS,
            "accent='$bg'\nbackground='#aa00ee80'\n[border_gradient]\nend='$fg'",
        )
        .unwrap();
        let fg = c.theme.accent;
        assert_eq!(c.theme.font, "$not_a_color");
        assert_eq!(c.theme.background[3], 242. / 255.);
        assert_eq!(c.views[3].1.background[3], 128. / 255.);
        assert_eq!(c.views[3].1.accent, c.theme.panel);
        assert_eq!(c.views[3].1.border_gradient.unwrap().end, fg);
        assert_eq!(c.theme.border_gradient.unwrap().end, c.theme.panel);
        assert_eq!(c.bar.brackets.color, Some(fg));
        assert_eq!(c.bar.hover.pressed, Some(fg));
        assert_eq!(c.bar.hover.text, Some(fg));
        assert_eq!(c.bar.hover.border, Some(fg));
        assert_eq!(c.bar.hover.brackets, Some(fg));
        assert_eq!(c.bar.hover.background, Some(c.theme.panel));
        assert!(
            c.views
                .iter()
                .enumerate()
                .all(|(i, (_, t))| i == 3 || t.accent == fg)
        );
    }
    #[test]
    fn palette_repair_and_local_opacity() {
        let mut active = sample("test", COLORS, "").unwrap();
        let old = active.theme.accent;
        for colors in [
            "fg='000000'",
            "bg='aa00ee'\nfg='oops'",
            "bg='121212'\nfg='$bg'",
        ] {
            assert!(sample("test", colors, "").is_err());
        }
        assert_eq!(old, active.theme.accent);
        active = sample("test", "bg='334455'\nfg='aabbdd'", "background_opacity=0.5").unwrap();
        assert_ne!(old, active.theme.accent);
        assert_eq!(active.views[3].1.background[3], 128. / 255.);
        assert_eq!(active.views[4].1.background[3], 242. / 255.);
        assert!(sample("test", COLORS, "background_opacity=1.1").is_err());
        assert!(sample("test", COLORS, "hover='$missing'").is_err());
    }
    #[test]
    fn reject_paths_before_reading() {
        for name in ["../test", "/test", "a/b", "test.toml", ""] {
            let err = sample(name, COLORS, "").err().unwrap();
            assert!(err.contains("palette name"));
        }
        assert!(sample("absent", COLORS, "").is_err());
    }
}
