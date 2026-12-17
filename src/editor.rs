#![forbid(unsafe_code)]
mod menu;
mod storage;
mod view;
use crate::input::{Editor, Key};
use Control::*;
use std::path::PathBuf;
use storage::replace;
use toml_edit::{DocumentMut, Item, Value};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Control {
    Browse(i32),
    Reset,
    Swatch(usize),
    Channel(usize, u8),
    Hex,
    Font,
    Size,
    Opacity,
    Role(usize),
    Palette,
    PalettePage(usize),
    Dismiss,
    Pick(usize),
    Page(isize),
    Presets,
    SaveAs,
    Apply,
    Restore,
    Close,
}
const ROLES: [&str; 9] = [
    "background",
    "panel",
    "foreground",
    "accent",
    "secondary",
    "start",
    "end",
    "hover",
    "selected",
];
pub struct ThemeEditor {
    root: PathBuf,
    base: String,
    global: DocumentMut,
    active: String,
    names: Vec<String>,
    name: String,
    original: String,
    custom: std::collections::BTreeMap<String, String>,
    pending: Option<(String, String)>,
    keys: Vec<String>,
    selected: usize,
    target: Option<usize>,
    fonts: Vec<String>,
    options: Vec<String>,
    cursor: usize,
    field: Option<Control>,
    input: Editor,
    confirm: Option<Control>,
    message: String,
}
fn rgba(text: &str) -> Option<[u8; 4]> {
    let hex = text.strip_prefix('#').unwrap_or(text);
    if !matches!(hex.len(), 6 | 8) || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut color = [255; 4];
    for (i, c) in color.iter_mut().take(hex.len() / 2).enumerate() {
        *c = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok()?
    }
    Some(color)
}
fn encode([r, g, b, a]: [u8; 4]) -> String {
    let mut s = format!("#{r:02x}{g:02x}{b:02x}");
    if a != 255 {
        s.push_str(&format!("{a:02x}"));
    }
    s
}
impl ThemeEditor {
    fn dirty(&self) -> bool {
        self.global.to_string() != self.original
    }
    fn token(&self) -> &str {
        &self.keys[self.selected]
    }
    fn color(&self, k: &str) -> [u8; 4] {
        self.global["colors"]
            .get(k)
            .and_then(Item::as_str)
            .and_then(rgba)
            .unwrap_or([0, 0, 0, 255])
    }
    fn current_color(&self) -> [u8; 4] {
        if let Some(i) = self.target {
            let v = self.role(i);
            rgba(v).unwrap_or_else(|| self.color(v.trim_start_matches('$')))
        } else {
            self.color(self.token())
        }
    }
    fn assign(&mut self, i: usize, value: String) {
        if self.role(i) == value {
            return;
        }
        // The shell inherits these roles when omitted. Keep their earlier appearance.
        if let Some(child) = match i {
            3 => Some(8),
            4 => Some(7),
            _ => None,
        } && self.get(ROLES[child]).is_none()
        {
            self.put(ROLES[child], Value::from(self.role(i).to_owned()));
        }
        self.put(ROLES[i], Value::from(value));
    }
    fn set_color(&mut self, c: [u8; 4]) {
        if let Some(i) = self.target {
            if self.current_color() != c {
                self.assign(i, encode(c))
            }
            return;
        }
        let k = self.token().to_owned();
        replace(&mut self.global["colors"][&k], Value::from(encode(c)))
    }
    fn group(&self, key: &str) -> &'static str {
        if matches!(key, "start" | "end") {
            "border_gradient"
        } else if self.global.get(key).is_some() {
            ""
        } else {
            "style"
        }
    }
    fn get(&self, key: &str) -> Option<&Item> {
        let group = self.group(key);
        if group.is_empty() {
            self.global.get(key)
        } else {
            self.global.get(group)?.get(key)
        }
    }
    fn put(&mut self, key: &str, value: Value) {
        let group = self.group(key);
        if group.is_empty() {
            replace(&mut self.global[key], value)
        } else {
            if self.global.get(group).is_none() {
                self.global[group] = Item::Table(toml_edit::Table::new());
            }
            replace(&mut self.global[group][key], value)
        }
    }
    fn role(&self, i: usize) -> &str {
        self.get(ROLES[i])
            .and_then(Item::as_str)
            .unwrap_or_else(|| match i {
                5 | 8 => self.role(3),
                6 | 7 => self.role(4),
                _ => "#000000",
            })
    }
    fn opacity(&self) -> Option<f32> {
        self.get("background_opacity")
            .and_then(|v| v.as_float().or_else(|| v.as_integer().map(|n| n as f64)))
            .map(|v| v as f32)
    }
    fn field_text(&self, id: Control) -> String {
        match id {
            Hex => encode(self.current_color()),
            Font => self
                .get("font")
                .and_then(Item::as_str)
                .unwrap_or_default()
                .into(),
            Size => self
                .get("size")
                .and_then(Item::as_integer)
                .unwrap_or(17)
                .to_string(),
            Opacity => self
                .opacity()
                .map(|v| format!("{:.0}", 100. * v))
                .unwrap_or_else(|| "auto".into()),
            SaveAs => format!("{}-copy", self.name),
            _ => String::new(),
        }
    }
    fn commit(&mut self) -> Result<(), String> {
        let text = self.input.text.trim().to_owned();
        match self.field {
            Some(Hex) => self.set_color(rgba(&text).ok_or("Enter RRGGBB or RRGGBBAA")?),
            Some(Font) if !text.is_empty() => self.put("font", Value::from(text)),
            Some(Size) => self.put(
                "size",
                Value::from(
                    text.parse::<i64>()
                        .ok()
                        .filter(|v| (10..=32).contains(v))
                        .ok_or("Size must be 10 to 32")?,
                ),
            ),
            Some(Opacity) => self.put(
                "background_opacity",
                Value::from(
                    f64::from(
                        text.parse::<u8>()
                            .ok()
                            .filter(|v| *v <= 100)
                            .ok_or("Opacity must be 0 to 100")?,
                    ) / 100.,
                ),
            ),
            Some(SaveAs) => self.save(SaveAs, &text)?,
            _ => return Err("Enter a value".into()),
        }
        self.field = None;
        Ok(())
    }
    pub fn typing(&self) -> bool {
        self.field.is_some()
    }
    pub fn key(&mut self, key: Key) {
        if key != Key::Enter {
            self.confirm = None;
        }
        if key != Key::Enter {
            self.pending = None;
        }
        if self.in_menu() {
            self.menu_key(key);
            return;
        }
        match key {
            Key::Escape => {
                self.field = None;
                self.message = "Edit cancelled".into();
            }
            Key::Enter => {
                self.message = "Draft updated".into();
                if let Err(e) = self.commit() {
                    self.message = e;
                }
            }
            _ => {
                self.input.edit(key);
            }
        }
    }
    pub fn click(&mut self, id: Control) -> bool {
        self.pending = None;
        if !matches!(id, Pick(_)) && self.in_menu() {
            self.confirm = None;
        }
        if self.menu_click(id) {
            return false;
        }
        if matches!(id, Reset | Browse(_) | Close) && self.dirty() && self.confirm != Some(id) {
            self.confirm = Some(id);
            self.message = "Discard draft? Repeat the action to confirm".into();
            return false;
        }
        self.confirm = None;
        if id == Close {
            return true;
        }
        self.message = "Draft only".into();
        if let Err(e) = self.act(id) {
            eprintln!("Theme editor: {e}");
            self.message = e;
        }
        false
    }
    fn act(&mut self, id: Control) -> Result<(), String> {
        match id {
            Reset => *self = Self::open(&self.root, None)?,
            Presets => self.open_menu(Presets),
            Browse(step) => {
                if self.names.is_empty() {
                    return Err("No presets found".into());
                }
                let ix = self
                    .names
                    .iter()
                    .position(|n| n == &self.name)
                    .map_or(if step > 0 { -1 } else { 0 }, |i| i as i32);
                let next = (ix + step).rem_euclid(self.names.len() as i32) as usize;
                self.load_preset(&self.names[next].clone())?;
            }
            Palette => {
                self.target = None;
                self.message = "Editing palette · linked colors follow changes".into();
            }
            PalettePage(i) => self.selected = i,
            Swatch(i) => {
                self.selected = i;
                if let Some(role) = self.target {
                    self.assign(role, format!("${}", self.token()));
                }
            }
            Dismiss | Page(_) | Pick(_) => self.message = "".into(),
            Channel(i, v) => {
                let mut c = self.current_color();
                c[i] = v;
                self.set_color(c)
            }
            Restore if self.target.is_some() => {
                let i = self.target.unwrap();
                let key = ROLES[i];
                let doc = storage::parse(&self.original)?;
                // Undo a temporary inherited-color override when its parent is restored.
                if let Some(child) = match i {
                    3 => Some("selected"),
                    4 => Some("hover"),
                    _ => None,
                } && doc.get(child).is_none()
                    && doc.get("style").and_then(|v| v.get(child)).is_none()
                    && self.get(child).and_then(Item::as_str)
                        == doc
                            .get(key)
                            .or_else(|| doc.get("style")?.get(key))
                            .and_then(Item::as_str)
                    && let Some(table) = self
                        .global
                        .get_mut("style")
                        .and_then(Item::as_table_like_mut)
                {
                    table.remove(child);
                }
                let group = self.group(key);
                if group.is_empty() {
                    self.global[key] = doc[key].clone();
                } else if let Some(item) = doc.get(group).and_then(|table| table.get(key)) {
                    self.global[group][key] = item.clone();
                } else if let Some(table) =
                    self.global.get_mut(group).and_then(Item::as_table_like_mut)
                {
                    table.remove(key);
                }
            }
            Restore => {
                let original = storage::parse(&self.original)?;
                let key = self.token().to_owned();
                self.global["colors"][&key] = original["colors"][&key].clone();
            }
            Hex | Font | Size | Opacity | SaveAs => {
                self.field = Some(id);
                self.input = Editor::default();
                self.input.text = self.field_text(id);
                self.input.edit(Key::SelectAll);
                self.message = if id == SaveAs {
                    "Preset name · Enter saves a complete copy"
                } else {
                    "Enter accepts · Esc cancels"
                }
                .into();
            }
            Role(i) => {
                if matches!(i, 5 | 6) && self.global.get("border_gradient").is_none() {
                    return Err("No border gradient in theme.toml".into());
                }
                self.target = Some(i);
                self.message = format!("Editing {} · choose a swatch or adjust RGBA", ROLES[i]);
            }
            Apply => self.save(id, "")?,
            Close => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    fn fixture(id: &str, run: impl FnOnce(&mut ThemeEditor)) {
        let root = std::env::temp_dir().join(format!("shell-theme-{id}-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::create_dir(root.join("themes")).unwrap();
        for dir in ["", "themes"] {
            for entry in fs::read_dir(PathBuf::from("tests/theme").join(dir))
                .unwrap()
                .flatten()
            {
                if entry.path().is_file() {
                    fs::copy(entry.path(), root.join(dir).join(entry.file_name())).unwrap();
                }
            }
        }
        run(&mut ThemeEditor::open(&root, None).unwrap());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn copy_and_switch_preserve_comments() {
        fixture("new", |e| {
            let initial = e.base.clone();
            let old = e.name.clone();
            let path = e.root.join("theme.toml");
            e.click(Hex);
            for ch in "#123456ab".chars() {
                e.key(Key::Text(ch))
            }
            e.key(Key::Enter);
            assert_eq!(e.color(e.token()), [18, 52, 86, 171]);
            e.save(SaveAs, "new-theme").unwrap();
            assert_eq!(fs::read_to_string(&path).unwrap(), initial);
            assert!(e.save(SaveAs, "new-theme").is_err());
            assert!(e.save(SaveAs, "../oops").is_err());
            e.save(Apply, "").unwrap();
            assert_eq!(
                fs::read_to_string(path).unwrap(),
                initial
                    .replacen(&format!("theme = \"{old}\""), "theme = \"new-theme\"", 1)
                    .replace("#fabd2f", "#123456ab")
            );
            let fresh = ThemeEditor::open(&e.root, None).unwrap();
            assert_eq!(fresh.name, "new-theme");
            assert_eq!(fresh.color(fresh.token()), [18, 52, 86, 171]);
        })
    }
    #[test]
    fn external_changes_block_writes() {
        fixture("conflict", |e| {
            let p = e.root.join(format!("themes/{}.toml", e.name));
            let changed = format!("{}\n# manual", e.original);
            fs::write(&p, &changed).unwrap();
            e.click(Channel(0, 33));
            assert!(e.save(SaveAs, "gruvbox").is_err());
            assert_eq!(fs::read_to_string(&p).unwrap(), changed);
            let mut fresh = ThemeEditor::open(&e.root, None).unwrap();
            let main = e.root.join("theme.toml");
            let update = format!("{}\n# edited externally", e.base);
            fs::write(&main, &update).unwrap();

            assert!(fresh.save(Apply, "").is_err());
            assert_eq!(fs::read_to_string(main).unwrap(), update);
        })
    }
    #[test]
    fn switching_presets_isolates_every_setting() {
        fixture("shared", |e| {
            let base = e.base.clone();
            e.click(Channel(1, 21));
            e.click(Role(7));
            e.click(Size);
            e.click(Pick(10));
            e.click(Role(3));
            e.click(Channel(0, 1));
            e.click(Opacity);
            e.click(Pick(80));
            e.put("font", Value::from("Custom Mono"));
            e.click(Role(5));
            e.click(Channel(1, 17));
            e.save(SaveAs, "mine").unwrap();
            assert_eq!(base, e.base);
            let mine = e.global.to_string();
            e.load_preset("nord").unwrap();
            assert_eq!(
                e.global.to_string(),
                fs::read_to_string(e.root.join("themes/nord.toml")).unwrap()
            );
            assert_eq!(e.field_text(Size), "17");
            e.load_preset("mine").unwrap();
            assert_eq!(e.global.to_string(), mine);
            e.save(Apply, "").unwrap();
            let fresh = ThemeEditor::open(&e.root, None).unwrap();
            assert_eq!(fresh.field_text(Size), "20");
            assert_eq!(fresh.color(fresh.token())[1], 21);
            assert!(!fresh.dirty());
        })
    }
    #[test]
    fn drafts_require_confirmation() {
        fixture("draft", |e| {
            e.click(Channel(2, 0));
            assert!(e.dirty());
            e.click(Reset);
            assert!(e.dirty());
            e.click(Reset);
            assert!(!e.dirty());
            e.click(Font);
            assert!(e.click(Close));
        })
    }

    #[test]
    fn reject_read_only_and_invalid_changes() {
        fixture("readonly", |e| {
            let target = e.root.join("theme.toml");
            let mut permissions = fs::metadata(&target).unwrap().permissions();
            permissions.set_readonly(true);
            fs::set_permissions(&target, permissions).unwrap();
            e.click(Channel(0, 11));
            assert!(e.save(Apply, "").is_err());
            assert_eq!(fs::read_to_string(&target).unwrap(), e.original);
            e.put("size", Value::from(900));
            assert!(e.save(Apply, "").is_err());
            assert_eq!(
                fs::read_to_string(e.root.join("theme.toml")).unwrap(),
                e.base
            );
        });
    }
    #[test]
    fn browse_and_cancel_leave_files_alone() {
        fixture("browse", |e| {
            let before = e.base.clone();
            e.click(Browse(1));
            assert_eq!(e.name, "nord");
            e.click(SaveAs);
            e.input.text = "gruvbox".into();
            e.key(Key::Enter);
            assert!(e.typing());
            assert!(e.message.contains("protected"));
            e.key(Key::Escape);
            assert!(e.click(Close));
            assert_eq!(
                fs::read_to_string(e.root.join("theme.toml")).unwrap(),
                before
            );
            let fresh = ThemeEditor::open(&e.root, None).unwrap();
            assert_eq!(fresh.name, "gruvbox");
        });
    }

    #[test]
    fn assignment_is_local_and_stays_selected() {
        fixture("assignment", |e| {
            for i in 0..9 {
                e.click(Role(i));
                assert!(!e.dirty());
            }
            e.click(Role(3));
            e.click(Role(3));
            assert!(!e.dirty());
            let blue = e.keys.iter().position(|k| k == "blue").unwrap();
            e.click(Swatch(blue));
            assert_eq!(e.role(3), "$blue");
            assert_eq!(e.target, Some(3));
            assert_eq!(e.role(8), "$yellow");
            let old = e.current_color();
            e.click(Channel(0, 2));
            assert_eq!(e.current_color()[0], 2);
            assert_eq!(e.color("blue"), old);
            for i in [4, 6, 7] {
                assert_eq!(e.role(i), "$blue");
            }
            assert_eq!(
                e.global["colors"].to_string(),
                storage::parse(&e.original).unwrap()["colors"].to_string()
            );
            e.click(Restore);
            assert!(!e.dirty());
            e.click(Hex);
            for ch in "#345678aa".chars() {
                e.key(Key::Text(ch))
            }
            e.key(Key::Enter);
            assert_eq!(e.role(3), "#345678aa");
            assert_eq!(e.role(5), "$yellow");
            e.save(Apply, "").unwrap();
            let fresh = ThemeEditor::open(&e.root, None).unwrap();
            assert_eq!(fresh.role(3), "#345678aa");
            assert_eq!(fresh.role(8), "$yellow");
            e.click(Palette);
            e.click(Channel(0, 77));
            assert_eq!(e.color("blue")[0], 77);
            assert_eq!(e.role(3), "#345678aa");
        });
    }
    #[test]
    fn menus_and_fields_cancel_on_outside_click() {
        fixture("menu", |e| {
            e.fonts = vec![
                "Arial".into(),
                "DejaVu Sans".into(),
                "JetBrains Mono".into(),
            ];
            e.click(Font);
            e.key(Key::Text('v'));
            assert_eq!(e.options, ["DejaVu Sans"]);
            e.click(Size);
            assert_eq!(e.options.len(), 23);
            e.click(Opacity);
            assert_eq!(e.options.len(), 101);
            e.click(Role(0));
            assert_eq!(e.target, Some(0));
            assert!(!e.typing());
            assert!(!e.dirty());
            e.click(Hex);
            e.key(Key::Text('f'));
            e.click(Role(1));
            assert_eq!(e.target, Some(1));
            assert!(!e.dirty());
            e.click(Font);
            e.key(Key::Text('v'));
            e.key(Key::Enter);
            assert_eq!(e.field_text(Font), "DejaVu Sans");
            e.click(Opacity);
            e.key(Key::Home);
            e.key(Key::Enter);
            assert_eq!(e.opacity(), Some(0.));
            e.click(Size);
            e.key(Key::End);
            e.key(Key::Enter);
            assert_eq!(e.field_text(Size), "32");
            e.click(SaveAs);
            e.click(Dismiss);
            assert!(!e.typing());
        });
    }

    #[test]
    fn preset_search_apply_and_revert() {
        fixture("search", |e| {
            let before = e.base.clone();
            e.click(Presets);
            e.key(Key::Text('n'));
            e.key(Key::Enter);
            assert_eq!(e.name, "nord");
            assert_eq!(e.base, before);
            e.click(Reset);
            assert_eq!(e.name, "gruvbox");
            e.click(Browse(1));
            let src = e.root.join("themes/nord.toml");
            let preset = fs::read_to_string(&src).unwrap();
            e.click(Role(5));
            e.click(Channel(0, 33));
            e.click(Apply);
            assert_ne!(e.base, preset);
            assert_eq!(fs::read_to_string(&src).unwrap(), preset);
            fs::remove_file(&src).unwrap();
            let fresh = ThemeEditor::open(&e.root, None).unwrap();
            assert_eq!(fresh.base, e.base);
            assert_eq!(fresh.role(5), e.role(5));
        });
    }
    #[test]
    fn custom_overwrite_requires_confirmation_and_unchanged_disk() {
        fixture("overwrite", |e| {
            e.save(SaveAs, "personal").unwrap();
            let path = e.root.join("themes/personal.toml");
            let first = fs::read_to_string(&path).unwrap();
            e.click(Channel(0, 25));
            e.click(SaveAs);
            e.input.text = "personal".into();
            e.key(Key::Enter);
            assert_eq!(fs::read_to_string(&path).unwrap(), first);
            e.key(Key::Enter);
            assert!(!e.typing());
            assert_ne!(fs::read_to_string(&path).unwrap(), first);
            e.click(Channel(1, 71));
            e.click(SaveAs);
            e.input.text = "personal".into();
            e.key(Key::Enter);
            fs::write(&path, &first).unwrap();
            e.key(Key::Enter);
            assert!(e.typing());
            assert_eq!(fs::read_to_string(&path).unwrap(), first);
        });
    }
    #[test]
    fn all_factory_themes_are_complete_and_protected() {
        fixture("bundled", |e| {
            for name in include_str!("editor/bundled.txt").lines() {
                assert!(e.save(SaveAs, name).unwrap_err().contains("protected"));
                let text = fs::read_to_string(format!("config/themes/{name}.toml")).unwrap();
                let cfg = crate::config::Config::load(|file| {
                    if file == "theme" {
                        Ok(text.clone())
                    } else if file.starts_with("themes/") {
                        panic!("unexpected preset read")
                    } else {
                        fs::read_to_string(format!("tests/defaults/{file}.toml"))
                            .map_err(|e| e.to_string())
                    }
                })
                .unwrap();
                let gradient = cfg.theme.border_gradient.unwrap();
                assert!(gradient.enabled && gradient.start != gradient.end, "{name}");
                assert!(
                    cfg.views
                        .iter()
                        .all(|(_, t)| t.border_gradient == Some(gradient)),
                    "{name}"
                );
            }
        });
    }
}
