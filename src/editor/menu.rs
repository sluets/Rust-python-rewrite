use super::*;
pub(super) const ROWS: usize = 7;
impl ThemeEditor {
    pub fn load_fonts(&mut self, fonts: &cosmic_text::FontSystem) {
        if self.fonts.is_empty() {
            self.fonts = fonts
                .db()
                .faces()
                .filter_map(|face| face.families.first().map(|(name, _)| name.clone()))
                .collect();
            self.fonts.sort_by_cached_key(|name| name.to_lowercase());
            self.fonts.dedup();
        }
    }
    pub(super) fn open_menu(&mut self, id: Control) {
        self.field = Some(id);
        self.input = Editor::default();
        self.options = match id {
            BarEffect(_) => EFFECTS.iter().map(|(_, label)| label.to_string()).collect(),
            Font => self.fonts.clone(),
            Presets => self.names.clone(),
            Size => (10..=32).map(|v| v.to_string()).collect(),
            Opacity => (0..=100).map(|v| v.to_string()).collect(),
            _ => unreachable!(),
        };
        let current = if id == Presets {
            self.name.clone()
        } else {
            self.field_text(id)
        };
        self.cursor = self.options.iter().position(|v| v == &current).unwrap_or(0);
        self.message = if id == Presets {
            "Type to find a preset · Enter previews"
        } else if id == Font {
            "Type to filter installed fonts · Enter selects"
        } else {
            "Scroll or use arrow keys · Enter selects"
        }
        .into();
    }
    pub(super) fn offset(&self) -> usize {
        self.cursor
            .saturating_sub(ROWS / 2)
            .min(self.options.len().saturating_sub(ROWS))
    }
    pub fn scroll_menu(&mut self, steps: isize) {
        self.cursor = self
            .cursor
            .saturating_add_signed(steps)
            .min(self.options.len().saturating_sub(1));
    }
    pub(super) fn menu_key(&mut self, key: Key) {
        match key {
            Key::Escape | Key::Tab(_) => {
                self.field = None;
                self.message = "Menu closed".into();
            }
            Key::Enter => {
                self.click(Pick(self.cursor));
            }
            Key::Up => self.scroll_menu(-1),
            Key::Down => self.scroll_menu(1),
            Key::PageUp => self.scroll_menu(-(ROWS as isize)),
            Key::PageDown => self.scroll_menu(ROWS as isize),
            Key::Home => self.cursor = 0,
            Key::End => self.cursor = self.options.len().saturating_sub(1),
            _ if matches!(self.field, Some(Font | Presets)) && self.input.edit(key) => {
                let query = self.input.text.to_lowercase();
                self.options = if self.field == Some(Presets) {
                    &self.names
                } else {
                    &self.fonts
                }
                .iter()
                .filter(|v| v.to_lowercase().contains(&query))
                .cloned()
                .collect();
                self.cursor = 0;
            }
            _ => (),
        }
    }
    pub fn in_menu(&self) -> bool {
        matches!(
            self.field,
            Some(Font | Size | Opacity | Presets | BarEffect(_))
        )
    }
    pub(super) fn menu_click(&mut self, id: Control) -> bool {
        match id {
            Pick(i) if self.field == Some(Presets) => {
                if let Some(name) = self.options.get(i).cloned() {
                    if self.dirty() && self.confirm != Some(id) {
                        self.confirm = Some(id);
                        self.message = "Discard draft? Select this preset again to confirm".into();
                    } else if let Err(err) = self.load_preset(&name) {
                        self.message = err;
                    }
                }
                true
            }
            Pick(i) if self.in_menu() => {
                if let Some(text) = self.options.get(i) {
                    self.input.text = text.clone();
                    self.message = "Draft updated".into();
                    if let Err(e) = self.commit() {
                        self.message = e;
                    }
                }
                true
            }
            Page(steps) if self.in_menu() => {
                self.scroll_menu(steps);
                true
            }
            _ => {
                let old = self.field.take();
                if old == Some(id) {
                    self.message = "Edit cancelled".into();
                    return true;
                }
                if matches!(id, Font | Size | Opacity) {
                    self.open_menu(id);
                    return true;
                }
                false
            }
        }
    }
}
