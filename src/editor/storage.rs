//! Preserve comments and unrelated settings. Each command writes at most one file.
use super::*;
use std::{fs, io::Write, path::Path};
use toml_edit::{DocumentMut, Item, Value};

pub(super) fn valid(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 96
        && name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
}
pub(super) fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}
pub(super) fn parse(text: &str) -> Result<DocumentMut, String> {
    text.parse::<DocumentMut>().map_err(|e| e.to_string())
}
pub(super) fn replace(slot: &mut Item, mut value: Value) {
    if let Some(old) = slot.as_value() {
        *value.decor_mut() = old.decor().clone();
    }
    *slot = Item::Value(value);
}
fn check(path: &Path, expected: &str) -> Result<(), String> {
    if !path.symlink_metadata().is_ok_and(|meta| meta.is_file()) || read(path)? != expected {
        return Err("File changed on disk. Reload before saving.".into());
    }
    Ok(())
}

// After an exchange the staging path holds the actual previous file. Keep it
// for recovery if a second writer interferes with restoring a conflict.
fn verify_replacement(
    path: &Path,
    staged: &Path,
    expected: &str,
    draft: &str,
) -> Result<(), String> {
    if check(staged, expected).is_ok() {
        fs::remove_file(staged)
            .map_err(|e| format!("Saved, but could not remove {}. {e}", staged.display()))?;
        return check(path, draft);
    }
    let recovery = || {
        format!(
            "File changed during save. Check {} before retrying.",
            staged.display()
        )
    };
    if check(path, draft).is_err() || crate::events::exchange_files(staged, path).is_err() {
        return Err(recovery());
    }
    if check(staged, draft).is_err() {
        return Err(recovery());
    }
    fs::remove_file(staged).map_err(|_| recovery())?;
    Err("File changed on disk. Reload before saving.".into())
}

#[test]
fn external_replacement_after_final_check_is_preserved() {
    let root = std::env::temp_dir().join(format!("theme-exchange-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let path = root.join("theme.toml");
    let staged = root.join("draft");
    fs::write(&path, "original").unwrap();
    fs::write(&staged, "draft").unwrap();
    check(&path, "original").unwrap();
    fs::write(root.join("outside"), "external").unwrap();
    fs::rename(root.join("outside"), &path).unwrap();
    crate::events::exchange_files(&staged, &path).unwrap();
    let error = verify_replacement(&path, &staged, "original", "draft").unwrap_err();
    assert!(error.contains("Reload before saving"));
    assert_eq!(read(&path).unwrap(), "external");
    assert!(!staged.exists());

    // A second writer can replace the draft before conflict recovery.
    fs::write(&staged, "draft").unwrap();
    crate::events::exchange_files(&staged, &path).unwrap();
    fs::write(&path, "second edit").unwrap();
    let error = verify_replacement(&path, &staged, "original", "draft").unwrap_err();
    assert!(error.contains(staged.to_str().unwrap()));
    assert_eq!(read(&staged).unwrap(), "external");
    assert_eq!(read(&path).unwrap(), "second edit");
    fs::remove_dir_all(root).unwrap();
}

fn publish(path: &Path, expected: Option<&str>, text: &str) -> Result<(), String> {
    if let Some(previous) = expected {
        if previous == text {
            return Ok(());
        }
        if fs::metadata(path)
            .map_err(|e| e.to_string())?
            .permissions()
            .readonly()
        {
            return Err("File is read-only".into());
        }
    }
    let temp = path.with_extension(format!("tmp-{}", std::process::id()));
    let mut file = fs::File::create_new(&temp).map_err(|e| e.to_string())?;
    let prepare = (|| {
        if expected.is_some() {
            file.set_permissions(fs::metadata(path).map_err(|e| e.to_string())?.permissions())
                .map_err(|e| e.to_string())?;
        }
        file.write_all(text.as_bytes())
            .and_then(|_| file.sync_all())
            .map_err(|e| e.to_string())?;
        if let Some(previous) = expected {
            check(path, previous)?;
            crate::events::exchange_files(&temp, path).map_err(|e| e.to_string())
        } else {
            // A name created between validation and publication must never be replaced.
            fs::hard_link(&temp, path).map_err(|e| format!("Cannot create preset: {e}"))
        }
    })();
    if prepare.is_ok()
        && let Some(previous) = expected
    {
        return verify_replacement(path, &temp, previous, text);
    }
    let _ = fs::remove_file(temp);
    prepare
}
fn validate(root: &Path, text: &str) -> Result<(), String> {
    crate::config::Config::load(|n| {
        if n == "theme" {
            Ok(text.to_owned())
        } else {
            read(&root.join(format!("{n}.toml")))
        }
    })
    .map(|_| ())
}
fn bundled(name: &str) -> bool {
    include_str!("bundled.txt")
        .lines()
        .any(|n| n.eq_ignore_ascii_case(name))
}
impl ThemeEditor {
    pub fn open(root: &Path, requested: Option<&str>) -> Result<Self, String> {
        let base = read(&root.join("theme.toml"))?;
        let current = parse(&base)?;
        let active = current
            .get("theme")
            .and_then(Item::as_str)
            .unwrap_or("current")
            .to_owned();
        let name = requested.unwrap_or(&active).to_owned();
        if !valid(&name) {
            return Err("Invalid preset name".into());
        }
        let mut names = Vec::new();
        let mut custom = std::collections::BTreeMap::new();
        for f in fs::read_dir(root.join("themes"))
            .map_err(|e| e.to_string())?
            .flatten()
        {
            if let Some(n) = f.file_name().to_str().and_then(|s| s.strip_suffix(".toml"))
                && valid(n)
                && f.path().is_file()
            {
                if !bundled(n)
                    && let Ok(content) = read(&f.path())
                {
                    custom.insert(n.to_owned(), content);
                }
                names.push(n.to_owned())
            }
        }
        names.sort();
        let mut global = if requested.is_some() {
            parse(&read(&root.join(format!("themes/{name}.toml")))?)?
        } else {
            current
        };
        // Legacy selector configs can be imported without rewriting them on open.
        if requested.is_none() && global.get("colors").is_none() {
            let old = parse(&read(&root.join(format!("themes/{name}.toml")))?)?;
            global["colors"] = old
                .get("colors")
                .ok_or("Legacy palette missing [colors]")?
                .clone();
        }
        let original = global.to_string();
        validate(root, &original)?;
        let bar_source = read(&root.join("bar.toml"))?;
        let preview = crate::config::draft_bar(&original, &bar_source)?;
        let table = global
            .get("colors")
            .and_then(Item::as_table_like)
            .ok_or("Missing [colors]")?;
        let mut keys = Vec::new();
        for (k, v) in table.iter() {
            if !valid(k) || v.as_str().and_then(rgba).is_none() {
                return Err(format!("Invalid palette entry {k}"));
            }
            keys.push(k.to_owned());
        }
        if keys.is_empty() {
            return Err("Empty palette".into());
        }
        let selected = keys.iter().position(|k| k == "yellow").unwrap_or(0);
        Ok(Self {
            root: root.to_owned(),
            base,
            global,
            bar_source,
            preview,
            preview_error: None,
            active,
            names,
            custom,
            name,
            original,
            pending: None,
            keys,
            selected,
            target: None,
            copied_color: None,
            bar_panel: false,
            fonts: vec![],
            options: vec![],
            cursor: 0,
            field: None,
            input: Editor::default(),
            confirm: None,
            message: "Working copy · Apply updates the shell only".into(),
        })
    }

    pub(super) fn load_preset(&mut self, name: &str) -> Result<(), String> {
        let mut next = Self::open(&self.root, Some(name))?;
        if next.base != self.base {
            return Err("Active file changed on disk. Choose Reload saved.".into());
        }
        next.message = "Preset preview · Apply to use this theme".into();
        next.fonts = std::mem::take(&mut self.fonts);
        next.bar_panel = self.bar_panel;
        next.copied_color = self.copied_color;
        *self = next;
        Ok(())
    }
    pub(super) fn save(&mut self, kind: Control, new_name: &str) -> Result<(), String> {
        // Coordinate editor instances even when they have different Wayland sessions.
        let directory = fs::File::open(&self.root).map_err(|e| e.to_string())?;
        directory
            .try_lock()
            .map_err(|e| format!("Cannot lock configuration for saving. {e}"))?;
        let mut draft = self.global.clone();
        let name = if kind == SaveAs { new_name } else { &self.name };
        if !valid(name) {
            return Err("Use letters, digits, _ or - for the name".into());
        }
        if draft.get("theme").and_then(Item::as_str) != Some(name) {
            replace(&mut draft["theme"], Value::from(name));
        }
        let text = draft.to_string();
        validate(&self.root, &text)?;
        if kind == Apply {
            let main = self.root.join("theme.toml");
            check(&main, &self.base)?;
            publish(&main, Some(&self.base), &text)?;
            self.base = text.clone();
            self.active = self.name.clone();
            self.message = "Applied to theme.toml · Presets untouched".into();
        } else {
            if bundled(name) {
                return Err("Bundled preset protected. Choose a new name.".into());
            }
            let path = self.root.join(format!("themes/{name}.toml"));
            if let Some((previous, snapshot)) = self.pending.take()
                && previous == name
            {
                check(&path, &snapshot)?;
                publish(&path, Some(&snapshot), &text)?;
            } else if path.exists() {
                let snapshot = read(&path)?;
                if self.custom.get(name) != Some(&snapshot) {
                    return Err("Preset changed on disk. Choose another name.".into());
                }
                self.pending = Some((name.to_owned(), snapshot));
                return Err(format!(
                    "Replace custom preset {name}? Enter again confirms · Esc cancels"
                ));
            } else {
                publish(&path, None, &text)?;
            }
            self.custom.insert(name.to_owned(), text.clone());
            self.name = name.to_owned();
            if !self.names.contains(&self.name) {
                self.names.push(self.name.clone());
                self.names.sort();
            }
            self.message = "Preset saved · Apply to activate".into();
        }
        self.global = draft;
        self.original = text;
        self.pending = None;
        Ok(())
    }
}
