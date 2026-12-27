//! Single-line UTF-8 editing and scrollable selection, independent of Wayland.
#![forbid(unsafe_code)]

mod fuzzy;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SearchMode {
    Name,
    NameAndDetail,
    Applications { web_start: Option<usize> },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Key {
    Tab(bool),
    Text(char),
    Backspace,
    Delete,
    Left,
    Right,
    Home,
    End,
    Clear,
    SelectAll,
    Copy,
    Paste,
    Up,
    Down,
    PageUp,
    PageDown,
    Enter,
    ControlEnter,
    FavoriteApp,
    HideApp,
    ToggleHiddenApps,
    Escape,
}

pub(crate) fn window_row_click(
    action: crate::state::Action,
    control: bool,
    shift: bool,
) -> crate::state::Action {
    use crate::state::Action;
    match action {
        Action::Choose(0, index) if shift => Action::MarkWindow(index),
        Action::Choose(0, index) if control => Action::MoveWindow(index),
        _ => action,
    }
}

#[derive(Default, Debug)]
pub struct Editor {
    pub text: String,
    // Always a UTF-8 boundary. This editor supports whole-field selection.
    pub caret: usize,
    pub all: bool,
}
impl Editor {
    pub const MAX_BYTES: usize = 512;

    fn insert(&mut self, text: &str) -> bool {
        let retained = if self.all { 0 } else { self.text.len() };
        if text.is_empty()
            || text.len() > Self::MAX_BYTES.saturating_sub(retained)
            || text.chars().any(char::is_control)
        {
            return false;
        }
        if self.all {
            *self = Self::default();
        }
        self.text.insert_str(self.caret, text);
        self.caret += text.len();
        true
    }

    pub fn edit(&mut self, key: Key) -> bool {
        use Key::*;
        let previous = || {
            self.text[..self.caret]
                .char_indices()
                .next_back()
                .map_or(0, |(i, _)| i)
        };
        let next = || {
            self.caret
                + self.text[self.caret..]
                    .chars()
                    .next()
                    .map_or(0, char::len_utf8)
        };
        match key {
            Clear => *self = Self::default(),
            SelectAll => {
                self.all = !self.text.is_empty();
                self.caret = self.text.len();
                return false;
            }
            Left | Right | Home | End => {
                self.caret = match key {
                    Left if !self.all => previous(),
                    Right if !self.all => next(),
                    Left | Home => 0,
                    _ => self.text.len(),
                };
                self.all = false;
                return false;
            }
            Backspace | Delete if self.all => *self = Self::default(),
            Backspace if self.caret > 0 => {
                let at = previous();
                self.text.drain(at..self.caret);
                self.caret = at;
            }
            Delete if self.caret < self.text.len() => {
                self.text.remove(self.caret);
            }
            Text(ch) => return self.insert(ch.encode_utf8(&mut [0; 4])),
            _ => return false,
        }
        true
    }
}

#[derive(Default, Debug)]
pub struct ListCursor {
    pub index: usize,
    pub first: usize,
}
impl ListCursor {
    pub fn reveal(&mut self, count: usize, rows: usize) {
        let rows = rows.max(1);
        self.index = self.index.min(count.saturating_sub(1));
        self.first = self
            .first
            .min(self.index)
            .min(count.saturating_sub(rows))
            .max((self.index + 1).saturating_sub(rows));
    }
    pub fn move_by(&mut self, delta: isize, count: usize, rows: usize) {
        self.index = self.index.saturating_add_signed(delta);
        self.reveal(count, rows);
    }
    pub fn scroll(&mut self, delta: isize, count: usize, rows: usize) {
        self.first = self
            .first
            .saturating_add_signed(delta)
            .min(count.saturating_sub(rows));
        self.index = self.index.clamp(self.first, self.first + rows.max(1) - 1);
        self.reveal(count, rows);
    }
}

#[derive(Default)]
pub struct Search {
    pub editor: Editor,
    pub cursor: ListCursor,
    matches: Option<Vec<usize>>,
    pub focused: bool,
}
impl Search {
    pub fn count(&self, total: usize) -> usize {
        self.matches.as_ref().map_or(total, Vec::len)
    }
    pub fn app(&self, row: usize, total: usize) -> Option<usize> {
        match &self.matches {
            Some(indices) => indices.get(row).copied(),
            None => (row < total).then_some(row),
        }
    }
    fn update_matches(&mut self, apps: &[(String, String)], mode: SearchMode) {
        if let SearchMode::Applications { web_start } = mode {
            let query = self.editor.text.trim();
            let app_count = web_start.unwrap_or(apps.len());
            self.matches = if let Some(start) = web_start
                && crate::desktop::is_web_query(query)
            {
                let direct = crate::desktop::web_address(query);
                let mut matching: Vec<_> = direct.as_ref().map(|_| start).into_iter().collect();
                if let Some(needle) = query.strip_prefix('/') {
                    let needle = needle.to_lowercase();
                    matching.extend(apps.iter().enumerate().skip(start + 1).filter_map(
                        |(row, (url, _))| {
                            let address = url
                                .split_once("://")
                                .map_or(url.as_str(), |(_, address)| address);
                            (direct.as_deref() != Some(url.as_str())
                                && address.to_lowercase().contains(&needle))
                            .then_some(row)
                        },
                    ));
                }
                Some(matching)
            } else if query.is_empty() {
                web_start.map(|start| (0..start).collect())
            } else {
                Some(fuzzy::rank(query, &apps[..app_count]))
            };
            return;
        }
        let needle = self.editor.text.to_lowercase();
        self.matches = (!needle.is_empty()).then(|| {
            apps.iter()
                .enumerate()
                .filter_map(|(i, (name, detail))| {
                    (name.to_lowercase().contains(&needle)
                        || (mode == SearchMode::NameAndDetail
                            && detail.to_lowercase().contains(&needle)))
                    .then_some(i)
                })
                .collect()
        });
    }

    pub fn refresh_rows(
        &mut self,
        apps: &[(String, String)],
        previous_indices: &[Option<usize>],
        rows: usize,
        mode: SearchMode,
    ) {
        let selected = self
            .app(self.cursor.index, previous_indices.len())
            .and_then(|index| previous_indices.get(index).copied().flatten());
        self.update_matches(apps, mode);
        let count = self.count(apps.len());
        if let Some(selected) = selected
            && let Some(row) = (0..count).find(|&row| self.app(row, apps.len()) == Some(selected))
        {
            self.cursor.index = row;
        }
        self.cursor.reveal(count, rows);
    }

    pub fn paste(&mut self, text: &str, apps: &[(String, String)], mode: SearchMode) {
        if self.editor.insert(text.trim_end_matches(['\r', '\n'])) {
            self.update_matches(apps, mode);
            self.cursor = ListCursor::default();
        }
    }

    pub fn key(&mut self, key: Key, apps: &[(String, String)], rows: usize, mode: SearchMode) {
        let count = self.count(apps.len());
        match key {
            Key::Up => self.cursor.move_by(-1, count, rows),
            Key::Down => self.cursor.move_by(1, count, rows),
            Key::PageUp | Key::PageDown => {
                let delta = if key == Key::PageUp {
                    -(rows as isize)
                } else {
                    rows as isize
                };
                self.cursor.first = self.cursor.first.saturating_add_signed(delta);
                self.cursor.move_by(delta, count, rows);
            }
            _ if self.editor.edit(key) => {
                self.update_matches(apps, mode);
                self.cursor = ListCursor::default();
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Key::*;
    #[test]
    fn edit_at_unicode_boundaries() {
        let mut e = Editor::default();
        for k in [
            Text('é'),
            Text('猫'),
            Left,
            Text('ß'),
            Delete,
            Home,
            Right,
            Backspace,
        ] {
            e.edit(k);
        }
        assert_eq!(e.text, "ß");
        assert_eq!(e.caret, 0);
        for k in [End, Text('!'), SelectAll, Text('ñ')] {
            e.edit(k);
        }
        assert_eq!(e.text, "ñ");
        e.edit(Clear);
        assert_eq!(e.caret, 0);
    }
    #[test]
    fn scroll_selection_is_visible_even_after_resize() {
        let mut c = ListCursor::default();
        c.move_by(90, 100, 6);
        assert_eq!((c.index, c.first), (90, 85));
        c.scroll(30, 100, 6);
        assert_eq!((c.index, c.first), (94, 94));
        c.move_by(99, 100, 6);
        c.reveal(100, 2);
        assert_eq!((c.index, c.first), (99, 98));
        c.move_by(-110, 100, 2);
        assert_eq!((c.index, c.first), (0, 0));
        c.scroll(1, 0, 1);
        assert_eq!((c.index, c.first), (0, 0));
    }
}
