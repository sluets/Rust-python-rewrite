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
    ResetPreset,
    Swatch(usize),
    Channel(usize, u8),
    Hex,
    CopyColor,
    PasteColor,
    Font,
    Size,
    Opacity,
    Role(usize),
    Tab(EditorTab),
    BarEffect(bool),
    ClearEffects,
    ClearPressed,
    NoHoverFill,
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EditorTab {
    ThemeColors,
    BarEffects,
}

const PRESSED_COLOR: usize = 14;
const ROLES: [&str; 15] = [
    "background",
    "panel",
    "foreground",
    "accent",
    "secondary",
    "start",
    "end",
    "hover",
    "selected",
    "active_text",
    "active_color",
    "hover_text",
    "hover_color",
    "hover_background",
    "pressed_color",
];
const ROLE_LABELS: [&str; ROLES.len()] = [
    "Background",
    "Panel",
    "Foreground",
    "Accent",
    "Secondary",
    "Border 1",
    "Border 2",
    "Hover",
    "Selected",
    "Active text",
    "Active accent",
    "Hover text",
    "Hover accent",
    "Hover background",
    "Pressed color",
];
const EFFECTS: [(&str, &str); 13] = [
    ("inherit", "Bar default"),
    ("square", "Square [ 2 ]"),
    ("round", "Round ( 2 )"),
    ("curly", "Curly { 2 }"),
    ("angle", "Angle < 2 >"),
    ("bars", "Vertical bars | 2 |"),
    ("no_brackets", "No brackets"),
    ("underline", "Underline"),
    ("overline", "Overline"),
    ("outline", "Outline"),
    ("fill", "Filled background"),
    ("pill", "Pill"),
    ("text_only", "Text only"),
];

fn effect_key(hover: bool) -> &'static str {
    if hover { "hover" } else { "active" }
}

pub struct ThemeEditor {
    root: PathBuf,
    base: String,
    global: DocumentMut,
    bar_source: String,
    preview: (crate::config::Theme, crate::config::Bar),
    preview_error: Option<String>,
    active: String,
    names: Vec<String>,
    name: String,
    original: String,
    custom: std::collections::BTreeMap<String, String>,
    pending: Option<(String, String)>,
    keys: Vec<String>,
    selected: usize,
    target: Option<usize>,
    copied_color: Option<[u8; 4]>,
    tab: EditorTab,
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
    pub fn reload_bar(&mut self) {
        if let Ok(source) = storage::read(&self.root.join("bar.toml")) {
            self.bar_source = source;
            self.refresh_preview();
        }
    }
    fn refresh_preview(&mut self) {
        match crate::config::draft_bar(&self.global.to_string(), &self.bar_source) {
            Ok(preview) => {
                self.preview = preview;
                self.preview_error = None;
            }
            Err(error) => self.preview_error = Some(error),
        }
    }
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
    fn bar_color(&self, i: usize) -> crate::config::ResolvedColor {
        let (theme, bar) = &self.preview;
        match i {
            13 => bar.resolved_background(theme),
            PRESSED_COLOR => bar.resolved_pressed(theme),
            9 | 11 => bar.resolved_colors(theme, i == 11).0,
            _ => bar.resolved_colors(theme, i == 12).1,
        }
    }
    fn role_color(&self, i: usize) -> [u8; 4] {
        if i >= 9 {
            return self
                .bar_color(i)
                .value
                .map(|channel| (channel * 255.).round() as u8);
        }
        let v = self.role(i);
        rgba(v).unwrap_or_else(|| self.color(v.trim_start_matches('$')))
    }
    fn current_color(&self) -> [u8; 4] {
        self.target
            .map_or_else(|| self.color(self.token()), |i| self.role_color(i))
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
    fn group(&self, key: &str) -> &'static [&'static str] {
        if matches!(
            key,
            "active_text"
                | "active_color"
                | "hover_text"
                | "hover_color"
                | "hover_background"
                | "pressed_color"
        ) {
            &["bar_effects"]
        } else if matches!(key, "start" | "end") {
            if self.global.get("border_gradient").is_some() {
                &["border_gradient"]
            } else {
                &["style", "border_gradient"]
            }
        } else if self.global.get(key).is_some() {
            &[]
        } else {
            &["style"]
        }
    }
    fn has_gradient(&self) -> bool {
        self.get("start").is_some()
    }
    fn get(&self, key: &str) -> Option<&Item> {
        self.group(key)
            .iter()
            .try_fold(self.global.as_item(), |item, name| item.get(*name))?
            .get(key)
    }
    fn put(&mut self, key: &str, value: Value) {
        let group = self.group(key);
        let mut table = self.global.as_item_mut();
        for &name in group {
            if table.get(name).is_none() {
                table[name] = Item::Table(toml_edit::Table::new());
            }
            table = &mut table[name];
        }
        replace(&mut table[key], value)
    }
    fn effect(&self, hover: bool) -> &str {
        self.global
            .get("bar_effects")
            .and_then(|table| table.get(effect_key(hover)))
            .and_then(Item::as_str)
            .unwrap_or("inherit")
    }
    fn role(&self, i: usize) -> &str {
        self.get(ROLES[i])
            .and_then(Item::as_str)
            .unwrap_or_else(|| match i {
                8 => self.role(3),
                7 => self.role(4),
                9.. => "Auto",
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
            BarEffect(hover) => EFFECTS
                .iter()
                .find(|(key, _)| *key == self.effect(hover))
                .map_or("Bar default", |(_, label)| label)
                .into(),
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
            Some(BarEffect(hover)) => {
                let key = EFFECTS
                    .iter()
                    .find(|(_, label)| *label == text)
                    .ok_or("Choose a bar effect")?
                    .0;
                if self.effect(hover) != key {
                    if self.global.get("bar_effects").is_none() {
                        self.global["bar_effects"] = Item::Table(toml_edit::Table::new());
                    }
                    replace(
                        &mut self.global["bar_effects"][effect_key(hover)],
                        Value::from(key),
                    );
                }
            }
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
        self.refresh_preview();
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
        if matches!(id, Reset | ResetPreset | Browse(_) | Close)
            && self.dirty()
            && self.confirm != Some(id)
        {
            self.confirm = Some(id);
            self.message = match id {
                Reset => "Discard edits? Click Reload saved again to confirm".into(),
                ResetPreset => format!(
                    "Discard edits? Click Reset to preset again to load {}",
                    self.name
                ),
                _ => "Discard draft? Repeat the action to confirm".into(),
            };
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
        } else if matches!(
            id,
            Swatch(_)
                | Channel(..)
                | PasteColor
                | Restore
                | ClearEffects
                | ClearPressed
                | NoHoverFill
        ) {
            self.refresh_preview();
        }
        false
    }
    fn act(&mut self, id: Control) -> Result<(), String> {
        match id {
            Reset => {
                let mut next = Self::open(&self.root, None)?;
                next.fonts = std::mem::take(&mut self.fonts);
                next.copied_color = self.copied_color;
                next.message = "Reloaded the last applied theme".into();
                *self = next;
            }
            ResetPreset => {
                self.load_preset(&self.name.clone())?;
                self.message = format!(
                    "Restored {} preset in the preview · Apply to update the shell",
                    self.name
                );
            }
            Presets | BarEffect(_) => self.open_menu(id),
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
            Tab(tab) => {
                if self.tab != tab {
                    self.tab = tab;
                    self.target = None;
                }
                self.message = match tab {
                    EditorTab::ThemeColors => "Choose a theme color or edit the palette",
                    EditorTab::BarEffects => "Choose a style or select a color to edit",
                }
                .into();
            }
            ClearEffects => {
                self.global.remove("bar_effects");
                self.target = None;
                self.message = "Using bar defaults".into();
            }
            ClearPressed => {
                if let Some(effects) = self
                    .global
                    .get_mut("bar_effects")
                    .and_then(Item::as_table_like_mut)
                {
                    effects.remove(ROLES[PRESSED_COLOR]);
                    if effects.is_empty() {
                        self.global.remove("bar_effects");
                    }
                }
                self.target = Some(PRESSED_COLOR);
                self.message = "Using the default pressed color".into();
            }
            NoHoverFill => {
                self.target = Some(13);
                self.assign(13, "#00000000".into());
                self.message = "Hover background is transparent · Restore undoes this edit".into();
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
            CopyColor => {
                let color = self.current_color();
                self.copied_color = Some(color);
                self.message = format!(
                    "Copied {} · Select a destination and choose Paste",
                    encode(color)
                );
            }
            PasteColor => {
                if let Some(color) = self.copied_color {
                    self.set_color(color);
                    self.message =
                        format!("Pasted {} · Restore undoes this color edit", encode(color));
                }
            }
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
                let original = group
                    .iter()
                    .try_fold(doc.as_item(), |item, name| item.get(*name))
                    .and_then(|table| table.get(key));
                // A reset may remove the last override and its table. Restore only
                // the requested color, retaining the table's original formatting.
                if group == ["bar_effects"]
                    && let Some(item) = original
                    && self.global.get("bar_effects").is_none()
                {
                    let mut effects = doc["bar_effects"].clone();
                    if let Some(table) = effects.as_table_like_mut() {
                        table.clear();
                        table.insert(key, item.clone());
                    }
                    self.global["bar_effects"] = effects;
                    return Ok(());
                }
                let Some(current) = group
                    .iter()
                    .try_fold(self.global.as_item_mut(), |item, name| item.get_mut(*name))
                else {
                    return Ok(());
                };
                if let Some(item) = original {
                    let was_removed = current.get(key).is_none();
                    current[key] = item.clone();
                    if was_removed
                        && group == ["bar_effects"]
                        && let Some(table) = current.as_table_mut()
                        && let Some(saved) = doc["bar_effects"].as_table()
                    {
                        // Restoring a removed entry should not leave a false dirty flag.
                        let order = |name: &str| saved.iter().position(|(k, _)| k == name);
                        table.sort_values_by(|a, _, b, _| {
                            order(a.get())
                                .unwrap_or(usize::MAX)
                                .cmp(&order(b.get()).unwrap_or(usize::MAX))
                        });
                    }
                } else if let Some(table) = current.as_table_like_mut() {
                    table.remove(key);
                    if group == ["bar_effects"] && table.is_empty() {
                        self.global.remove("bar_effects");
                    }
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
                if matches!(i, 5 | 6) && !self.has_gradient() {
                    return Err("No border gradient in theme.toml".into());
                }
                self.target = Some(i);
                let bar = &self.preview.1;
                self.message =
                    if i == 7 && (bar.effects.hover_text.is_some() || bar.hover.text.is_some()) {
                        "Shell hover text · The bar uses Bar effects → Hover text".into()
                    } else if i >= 9 {
                        format!("Editing {} · {}", ROLE_LABELS[i], self.bar_color(i).source)
                    } else {
                        format!(
                            "Editing {} · choose a swatch or adjust RGBA",
                            ROLE_LABELS[i]
                        )
                    };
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
    fn nested_gradient_edits_preserve_its_location_and_resolved_colors() {
        use crate::{state::Action, widgets::Paint};
        fixture("nested-gradient", |e| {
            let path = e.root.join("theme.toml");
            let nested = e
                .base
                .replace("[border_gradient]", "[style.border_gradient]")
                .replace("start = \"$yellow\"", "start = \"$red\" # first")
                .replace("end = \"$blue\"", "end = \"#12345678\" # second");
            fs::write(&path, &nested).unwrap();
            let mut editor = ThemeEditor::open(&e.root, None).unwrap();
            let gradient = editor.preview.0.border_gradient.unwrap();
            assert_eq!(view::normalized(editor.role_color(5)), gradient.start);
            assert_eq!(view::normalized(editor.role_color(6)), gradient.end);
            let scene = editor.scene(
                (880., 668.),
                None,
                None,
                &editor.preview.0,
                |_, size, _, _| size,
            );
            assert_eq!(scene.hit(670., 340.), Some(Action::Theme(Role(5))));
            assert_eq!(scene.hit(460., 380.), Some(Action::Theme(Role(6))));
            assert!(scene.paint.iter().any(
                |paint| matches!(paint, Paint::LeftLabel(_, label, ..) if label == "Border 1")
            ));
            editor.click(Role(5));
            editor.click(Channel(0, 55));
            assert_eq!(
                editor.preview.0.border_gradient.unwrap().start,
                view::normalized(editor.current_color())
            );
            editor.click(Restore);
            assert!(!editor.dirty());
            editor.click(Role(6));
            editor.click(Swatch(
                editor.keys.iter().position(|key| key == "green").unwrap(),
            ));
            let expected = editor.preview.0.border_gradient.unwrap();
            editor.save(Apply, "").unwrap();
            assert_eq!(
                fs::read_to_string(&path).unwrap(),
                nested.replace("#12345678", "$green")
            );
            let reopened = ThemeEditor::open(&e.root, None).unwrap();
            assert_eq!(reopened.preview.0.border_gradient, Some(expected));
            assert_eq!(reopened.role(6), "$green");
        });
    }
    #[test]
    fn absent_gradient_has_no_color_targets_even_with_local_bar_gradient() {
        use crate::widgets::Paint;
        fixture("no-gradient", |e| {
            let path = e.root.join("theme.toml");
            let (plain, gradient) = e.base.split_once("[border_gradient]").unwrap();
            fs::write(&path, plain).unwrap();
            let bar = e.root.join("bar.toml");
            let source = fs::read_to_string(&bar).unwrap();
            fs::write(&bar, format!("{source}\n[border_gradient]{gradient}")).unwrap();
            let mut editor = ThemeEditor::open(&e.root, None).unwrap();
            assert!(editor.preview.0.border_gradient.is_some());
            let scene = editor.scene(
                (880., 668.),
                None,
                None,
                &editor.preview.0,
                |_, size, _, _| size,
            );
            assert_eq!(scene.hit(670., 340.), None);
            assert_eq!(scene.hit(460., 380.), None);
            assert!(scene.paint.iter().any(
                |paint| matches!(paint, Paint::Label(_, label, ..) if label == "No border gradient")
            ));
            editor.click(Role(5));
            assert!(editor.target.is_none());
            editor.click(Role(3));
            editor.click(Channel(0, 33));
            editor.save(Apply, "").unwrap();
            assert!(
                !fs::read_to_string(path)
                    .unwrap()
                    .contains("border_gradient")
            );
            assert_eq!(
                fs::read_to_string(bar).unwrap(),
                format!("{source}\n[border_gradient]{gradient}")
            );
        });
    }
    #[test]
    fn draft_size_checks_resolved_bar_height_before_apply() {
        fixture("draft-height", |e| {
            let saved = e.base.clone();
            e.click(Size);
            e.key(Key::End);
            e.key(Key::Enter);
            assert_eq!(e.field_text(Size), "32");
            assert_eq!(e.preview.0.size, 17);
            let error = e.preview_error.clone().unwrap();
            assert!(error.contains("40 px") && error.contains("38 px"));
            e.click(Role(0));
            let scene = e.scene((880., 668.), None, None, &e.preview.0, |_, size, _, _| size);
            assert!(scene.paint.iter().any(
                |p| matches!(p, crate::widgets::Paint::Label(_, text, ..) if text.contains(&error))
            ));
            assert_eq!(e.save(Apply, "").unwrap_err(), error);
            assert_eq!(
                fs::read_to_string(e.root.join("theme.toml")).unwrap(),
                saved
            );
            e.click(Size);
            e.click(Pick(20));
            assert_eq!(e.preview.0.size, 30);
            assert!(e.preview_error.is_none());
            e.click(Apply);
            assert_eq!(ThemeEditor::open(&e.root, None).unwrap().preview.0.size, 30);

            let bar_path = e.root.join("bar.toml");
            let bar = fs::read_to_string(&bar_path).unwrap();
            fs::write(&bar_path, bar.replace("[style]", "[style]\nsize = 18")).unwrap();
            e.reload_bar();
            e.click(Size);
            e.key(Key::End);
            e.key(Key::Enter);
            assert_eq!(e.preview.0.size, 18);
            assert!(e.preview_error.is_none());
            e.click(Apply);
            assert_eq!(
                ThemeEditor::open(&e.root, None).unwrap().field_text(Size),
                "32"
            );
        });
    }
    #[test]
    fn hover_background_round_trips_and_keeps_shell_hover_separate() {
        fixture("hover-fill", |e| {
            let bar = fs::read_to_string(e.root.join("bar.toml")).unwrap();
            e.click(Role(7));
            e.click(Hex);
            for ch in "#f43440".chars() {
                e.key(Key::Text(ch));
            }
            e.key(Key::Enter);
            e.click(Apply);
            let saved = fs::read_to_string(e.root.join("theme.toml")).unwrap();
            assert!(saved.contains("hover = \"#f43440\""));
            assert_eq!(e.preview.0.hot(), view::normalized([244, 52, 64, 255]));
            assert_eq!(
                e.preview.1.resolved_colors(&e.preview.0, true).0.value,
                e.preview.1.hover.text.unwrap()
            );
            e.click(Role(0));
            e.click(CopyColor);
            e.click(Tab(EditorTab::BarEffects));
            e.click(Role(13));
            e.click(PasteColor);
            assert_eq!(e.role_color(13), e.role_color(0));
            e.click(NoHoverFill);
            assert_eq!(e.role_color(13)[3], 0);
            e.click(Apply);
            let saved = fs::read_to_string(e.root.join("theme.toml")).unwrap();
            assert!(saved.contains("hover_background = \"#00000000\""));
            let mut fresh = ThemeEditor::open(&e.root, None).unwrap();
            assert_eq!(
                fresh.preview.1.resolved_background(&fresh.preview.0).value[3],
                0.
            );
            fresh.click(ClearEffects);
            assert_eq!(
                fresh.preview.1.resolved_background(&fresh.preview.0).value,
                fresh.preview.1.hover.background.unwrap()
            );
            assert_eq!(fs::read_to_string(e.root.join("bar.toml")).unwrap(), bar);
        });
    }
    #[test]
    fn copy_color_pastes_a_snapshot_into_roles_and_palette() {
        fixture("copy-color", |e| {
            use crate::state::Action;
            let scene = |e: &ThemeEditor| {
                e.scene((880., 668.), None, None, &e.preview.0, |_, size, _, _| size)
            };
            assert_eq!(scene(e).hit(340., 393.), None);
            e.click(Role(0));
            let background = e.current_color();
            assert_eq!(scene(e).hit(290., 393.), Some(Action::Theme(CopyColor)));
            e.click(CopyColor);
            assert!(!e.dirty());
            assert_eq!(scene(e).hit(340., 393.), Some(Action::Theme(PasteColor)));
            e.click(Role(7));
            e.click(PasteColor);
            assert_eq!(e.role(7), encode(background));
            assert_eq!(e.preview.0.hot(), view::normalized(background));
            e.click(Restore);
            assert!(!e.dirty());
            e.click(Role(0));
            e.click(Channel(3, 42));
            e.click(CopyColor);
            e.click(Restore);
            e.click(Tab(EditorTab::BarEffects));
            e.click(Role(11));
            e.click(PasteColor);
            assert_eq!(e.role_color(11)[3], 42);
            e.click(Palette);
            e.click(PasteColor);
            assert_eq!(e.current_color()[3], 42);
            assert_eq!(
                fs::read_to_string(e.root.join("theme.toml")).unwrap(),
                e.base
            );
        });
    }
    #[test]
    fn pressed_color_uses_theme_override_then_bar_then_secondary() {
        fixture("pressed-color", |e| {
            let path = e.root.join("bar.toml");
            e.click(Tab(EditorTab::BarEffects));
            e.click(Role(PRESSED_COLOR));
            assert_eq!(e.current_color(), e.color("blue"));
            let bar = fs::read_to_string(&path)
                .unwrap()
                .replace("[hover]", "[hover]\npressed = \"#12345678\"");
            fs::write(&path, &bar).unwrap();
            e.reload_bar();
            assert_eq!(e.field_text(Hex), "#12345678");
            e.click(Swatch(e.selected));
            assert_eq!(e.current_color(), e.color("yellow"));
            e.click(Channel(3, 128));
            assert_eq!(e.role(PRESSED_COLOR), "#fabd2f80");
            e.click(Restore);
            assert!(!e.dirty());
            assert_eq!(e.field_text(Hex), "#12345678");
            e.click(Swatch(e.selected));
            e.click(Apply);
            e.click(ClearPressed);
            assert!(e.global.get("bar_effects").is_none());
            e.click(Restore);
            assert!(!e.dirty());
            e.click(NoHoverFill);
            e.click(Apply);
            let mut reopened = ThemeEditor::open(&e.root, None).unwrap();
            assert_eq!(reopened.role(PRESSED_COLOR), "$yellow");
            reopened.click(Tab(EditorTab::BarEffects));
            reopened.click(ClearPressed);
            assert_eq!(reopened.field_text(Hex), "#12345678");
            assert_eq!(reopened.role(13), "#00000000");
            reopened.click(Restore);
            assert!(!reopened.dirty());
            assert_eq!(fs::read_to_string(path).unwrap(), bar);
        });
    }
    #[test]
    fn bar_effects_round_trip_independently_and_cancel_without_writing() {
        use crate::{state::Action, widgets::Paint};
        fixture("effects", |e| {
            let bar_path = e.root.join("bar.toml");
            let bar = fs::read_to_string(&bar_path).unwrap();
            let scene = |editor: &ThemeEditor| {
                editor.scene(
                    (880., 668.),
                    None,
                    None,
                    &editor.preview.0,
                    |_, size, _, _| size,
                )
            };
            let colors = Tab(EditorTab::ThemeColors);
            let effects = Tab(EditorTab::BarEffects);
            assert_eq!(e.tab, EditorTab::ThemeColors);
            assert_eq!(scene(e).hit(550., 230.), Some(Action::Theme(colors)));
            assert_eq!(scene(e).hit(755., 230.), Some(Action::Theme(effects)));
            e.click(effects);
            assert_eq!(scene(e).hit(550., 230.), Some(Action::Theme(colors)));
            assert_eq!(scene(e).hit(755., 230.), Some(Action::Theme(effects)));
            let grid = scene(e);
            for (row, controls) in [
                [None, Some(BarEffect(false))],
                [Some(Role(9)), Some(Role(10))],
                [None, Some(BarEffect(true))],
                [Some(Role(11)), Some(Role(12))],
                [Some(Role(13)), Some(NoHoverFill)],
                [Some(Role(PRESSED_COLOR)), Some(ClearPressed)],
                [Some(ClearEffects), Some(Palette)],
            ]
            .into_iter()
            .enumerate()
            {
                for (column, control) in controls.into_iter().enumerate() {
                    let Some(control) = control else { continue };
                    let bounds = crate::layout::Rect(
                        452. + column as f32 * 206.,
                        248. + row as f32 * 41.,
                        198.,
                        35.,
                    );
                    assert!(grid.hits.contains(&(bounds, Action::Theme(control))));
                }
            }
            assert!(scene(e).paint.iter().any(
                |paint| matches!(paint, Paint::LeftLabel(_, label, ..) if label == "Hover text")
            ));
            for (hover, button_y) in [(false, 248.), (true, 330.)] {
                let trigger = BarEffect(hover);
                e.click(trigger);
                let menu = scene(e);
                assert_eq!(menu.hit(755., button_y + 19.), Some(Action::Theme(trigger)));
                assert_eq!(menu.hit(755., button_y + 56.), Some(Action::Theme(Pick(0))));
                assert_eq!(
                    menu.hit(600., button_y + 56.),
                    grid.hit(600., button_y + 56.)
                );
                assert_eq!(
                    menu.hit(850., button_y + 216.),
                    Some(Action::Theme(Page(7)))
                );
                e.click(Page(7));
                assert_eq!(e.cursor, 7);
                e.key(Key::End);
                assert_eq!(
                    scene(e).hit(755., button_y + 214.),
                    Some(Action::Theme(Pick(12)))
                );
                e.click(trigger);
                assert!(!e.in_menu());
                assert!(!e.dirty());
            }
            e.click(BarEffect(false));
            e.key(Key::Down);
            e.key(Key::Escape);
            assert!(!e.dirty());
            for (hover, key) in [(false, "underline"), (true, "round")] {
                e.click(BarEffect(hover));
                e.click(Pick(
                    EFFECTS.iter().position(|(name, _)| *name == key).unwrap(),
                ));
                assert_eq!(e.effect(hover), key);
            }
            e.click(Role(10));
            e.click(Swatch(e.selected));
            e.click(Role(11));
            e.click(Hex);
            for ch in "#aabbcc80".chars() {
                e.key(Key::Text(ch));
            }
            e.key(Key::Enter);
            assert_eq!(e.role(10), "$yellow");
            assert_eq!(e.role_color(11), [170, 187, 204, 128]);
            e.click(effects);
            assert_eq!(e.target, Some(11));
            e.click(colors);
            assert_eq!(e.tab, EditorTab::ThemeColors);
            assert_eq!(e.target, None);
            assert_eq!(e.role_color(11), [170, 187, 204, 128]);
            assert_eq!(
                fs::read_to_string(e.root.join("theme.toml")).unwrap(),
                e.base
            );
            e.save(SaveAs, "effects").unwrap();
            e.click(Apply);
            let mut fresh = ThemeEditor::open(&e.root, None).unwrap();
            assert_eq!(
                fresh.preview.1.effects.active,
                crate::config::Effect::Underline
            );
            assert_eq!(fresh.preview.1.effects.hover, crate::config::Effect::Round);
            assert_eq!(fresh.role_color(11), [170, 187, 204, 128]);
            assert_eq!(fresh.role_color(10), fresh.color("yellow"));
            fresh.click(ClearEffects);
            assert_eq!(
                fresh.preview.1.effects.active,
                crate::config::Effect::Inherit
            );
            assert_eq!(
                fresh.preview.1.effects.hover,
                crate::config::Effect::Inherit
            );
            assert_eq!(fs::read_to_string(bar_path).unwrap(), bar);
        });
    }
    #[test]
    fn preview_tracks_draft_palette_and_bar_overrides_without_writing() {
        fixture("preview", |e| {
            let path = e.root.join("bar.toml");
            let source = fs::read_to_string(&path)
                .unwrap()
                .replace("text = \"#8ec07c\"", "text = \"$yellow\"");
            fs::write(&path, &source).unwrap();
            e.reload_bar();
            assert_eq!(e.preview.1.hover.text, Some(e.preview.0.accent));
            e.click(Hex);
            e.key(Key::Text('0'));
            e.key(Key::Escape);
            assert_eq!(e.preview.1.hover.text, Some(e.preview.0.accent));
            e.click(Channel(0, 17));
            assert_eq!(e.preview.1.hover.text.unwrap()[0], 17. / 255.);
            e.click(Restore);
            e.click(Browse(1));
            assert_eq!(e.name, "nord");
            assert_eq!(
                e.preview.1.hover.text.unwrap(),
                super::view::normalized(e.color("yellow"))
            );
            assert_eq!(
                fs::read_to_string(e.root.join("theme.toml")).unwrap(),
                e.base
            );
            assert_eq!(fs::read_to_string(path).unwrap(), source);
        })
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
    fn concurrent_saves_preserve_the_first_draft_and_report_the_conflict() {
        fixture("concurrent", |first| {
            let mut second = ThemeEditor::open(&first.root, None).unwrap();
            first.click(Channel(0, 33));
            second.click(Channel(0, 77));
            let original = first.base.clone();
            let path = first.root.join("theme.toml");
            let directory = fs::File::open(&first.root).unwrap();
            directory.try_lock().unwrap();
            assert!(second.save(Apply, "").unwrap_err().contains("lock"));
            assert_eq!(fs::read_to_string(&path).unwrap(), original);
            drop(directory);
            first.save(Apply, "").unwrap();
            assert_ne!(first.base, original);
            assert!(
                second
                    .save(Apply, "")
                    .unwrap_err()
                    .contains("changed on disk")
            );
            assert!(second.dirty());
            assert_eq!(fs::read_to_string(&path).unwrap(), first.base);
        })
    }
    #[test]
    fn mixed_theme_and_bar_reads_are_rejected() {
        fixture("mixed", |e| {
            let result = crate::config::Config::load(|name| {
                let path = e.root.join(format!("{name}.toml"));
                let initial = fs::read_to_string(&path).unwrap();
                if name == "theme" {
                    // The on-disk pairs are 17/38, 19/38 and 19/44, never 17/44.
                    fs::write(&path, initial.replace("size = 17", "size = 19")).unwrap();
                    let bar = e.root.join("bar.toml");
                    let text = fs::read_to_string(&bar).unwrap();
                    fs::write(&bar, text.replace("height = 38", "height = 44")).unwrap();
                }
                Ok(initial)
            });
            assert_eq!(
                result.err().unwrap(),
                "theme.toml changed during configuration read"
            );
            let loaded = crate::config::Config::load(|name| {
                fs::read_to_string(e.root.join(format!("{name}.toml"))).map_err(|e| e.to_string())
            })
            .unwrap();
            assert_eq!((loaded.shared_theme.size, loaded.bar.height), (19, 44));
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
    fn reset_to_preset_recovers_applied_nord_edits_and_preserves_saved_copy_until_apply() {
        fixture("reset-preset", |e| {
            let preset = e.root.join("themes/nord.toml");
            let nord = fs::read_to_string(&preset).unwrap();
            e.click(Browse(1));
            e.click(Role(3));
            e.click(Hex);
            for ch in "#f43440".chars() {
                e.key(Key::Text(ch));
            }
            e.key(Key::Enter);
            e.click(Tab(EditorTab::BarEffects));
            e.click(NoHoverFill);
            e.click(Apply);
            let saved = e.base.clone();
            assert_ne!(saved, nord);
            e.click(Reset);
            assert_eq!(e.role(3), "#f43440");
            e.click(Role(0));
            e.click(Channel(0, 33));
            e.click(ResetPreset);
            assert!(e.dirty());
            e.click(ResetPreset);
            assert_eq!(e.global.to_string(), nord);
            assert_eq!(e.role(3), "$aqua");
            assert!(e.preview.1.effects.hover_background.is_none());
            assert_eq!(
                fs::read_to_string(e.root.join("theme.toml")).unwrap(),
                saved
            );
            e.click(Apply);
            assert_eq!(fs::read_to_string(e.root.join("theme.toml")).unwrap(), nord);
            assert_eq!(fs::read_to_string(preset).unwrap(), nord);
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
