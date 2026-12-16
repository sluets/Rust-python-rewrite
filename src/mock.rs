//! The only producer of desktop data in Rev 0.1.
#![forbid(unsafe_code)]
use crate::input::Key;
use crate::state::{Action, Snapshot};
use std::time::Instant;
#[derive(Default)]
pub struct MockProvider(Snapshot);
impl MockProvider {
    pub fn snapshot(&self) -> &Snapshot {
        &self.0
    }
    #[cfg(test)]
    pub fn settle(&mut self) {
        self.0.start = Instant::now() - std::time::Duration::from_secs(3);
    }
    pub fn focus_search(&mut self, focused: bool) {
        self.0.search.focused = focused;
    }
    pub fn fit_search(&mut self, rows: usize) {
        let count = self.0.search.count(self.0.apps.len());
        self.0.search.cursor.reveal(count, rows);
    }
    pub fn scroll(&mut self, steps: isize, rows: usize) {
        let count = self.0.search.count(self.0.apps.len());
        self.0.search.cursor.scroll(steps, count, rows);
    }
    pub fn highlight(&mut self, id: usize) {
        let s = &mut self.0.search;
        if let Some(row) = (s.cursor.first..s.count(self.0.apps.len()))
            .find(|&r| s.app(r, self.0.apps.len()) == Some(id))
        {
            s.cursor.index = row;
        }
    }
    pub fn search_key(&mut self, key: Key, rows: usize) -> Option<Action> {
        let state = &mut self.0;
        if !state.open[0] || !state.search.focused {
            return None;
        }
        match key {
            Key::Escape => Some(Action::Close(0)),
            Key::Enter => state
                .search
                .app(state.search.cursor.index, state.apps.len())
                .map(|id| Action::Choose(0, id)),
            _ => {
                state.search.key(key, &state.apps, rows);
                None
            }
        }
    }
    pub fn activate(&mut self, a: Action, animation_ms: u32) {
        let state = &mut self.0;
        use Action::*;
        match a {
            Workspace(n) => state.workspace = n,
            Media => state.playing ^= true,
            // External utility shortcuts have no persistent selection in the mock.
            Network | Bluetooth | Volume => {}
            Clock => state.date ^= true,
            Power => state.open[3] ^= true,
            Toggle(i) => state.open[i] ^= true,
            Close(i) => state.open[i] = false,
            Choose(0, id) => {
                if let Some((name, _)) = state.apps.get(id) {
                    eprintln!("mock launch: {name}");
                    state.open[0] = false;
                }
            }
            Choose(i, j) => state.selected[i] = j,
            Round => {
                state.from = state.progress(animation_ms);
                state.start = Instant::now();
                state.round ^= true
            }
            Fade => state.fade ^= true,
            Reset => {
                state.round = false;
                state.fade = false;
                state.from = 0.;
            }
        }
        if matches!(a, Toggle(0) | Close(0) | Choose(0, _)) && !state.open[0] {
            state.search = Default::default();
        }
        eprintln!("mock {a:?}");
    }
}
impl Default for Snapshot {
    fn default() -> Self {
        Self {
            search: Default::default(),
            workspaces: vec![1, 2, 3, 5],
            apps: vec![
                ("Kitty", "Terminal"),
                ("Firefox", "Browser"),
                ("Kate", "Editor"),
                ("Tauon", "Music"),
                ("Dolphin", "Files"),
                ("Calculator", "Utility"),
                ("Files", "Files"),
                ("Terminal", "Terminal"),
                ("Firefox Nightly", "Browser"),
                ("Blender", "Graphics"),
                ("Krita", "Graphics"),
                ("Inkscape", "Graphics"),
                ("GIMP", "Graphics"),
                ("Thunderbird", "Mail"),
                ("Chromium", "Browser"),
                ("LibreOffice Writer", "Office"),
                ("LibreOffice Calc", "Office"),
                ("LibreOffice Impress", "Office"),
                ("Okular", "Reader"),
                ("Gwenview", "Photos"),
                ("VLC", "Video"),
                ("mpv", "Video"),
                ("Audacity", "Audio"),
                ("OBS Studio", "Video"),
                ("Kdenlive", "Video"),
                ("Steam", "Games"),
                ("Lutris", "Games"),
                ("Discord", "Chat"),
                ("Signal", "Chat"),
                ("Telegram", "Chat"),
                ("Spotify", "Music"),
                ("Strawberry", "Music"),
                ("Visual Studio Code", "Editor"),
                ("Neovim", "Editor"),
                ("Micro", "Editor"),
                ("Konsole", "Terminal"),
                ("Alacritty", "Terminal"),
                ("Foot", "Terminal"),
                ("Yazi", "Files"),
                ("Thunar", "Files"),
                ("Ark", "Archive"),
                ("System Monitor", "System"),
                ("Disks", "System"),
                ("Bluetooth Manager", "System"),
                ("Volume Control", "Audio"),
                ("Calendar", "Utility"),
                ("Clock", "Utility"),
                ("Éditeur", "Editor"),
                ("Text Editor", "Editor"),
                ("Wallpaper Picker", "Utility"),
            ]
            .into_iter()
            .map(|(a, b)| (a.into(), b.into()))
            .collect(),
            power: [("⏻", "Power off"), ("↻", "Reboot"), ("↺", "Restart shell")]
                .map(|(a, b)| (a.into(), b.into()))
                .into(),
            notification: ("NoMeansNo – Rags".into(), "Tauon  /  Now playing".into()),
            media: ["II  NoMeansNo - Rags".into(), ">  Paused".into()],
            clock: ["12/16/2026  4:20 PM".into(), "4:20 PM".into()],
            volume: "64%".into(),
            workspace: 2,
            playing: true,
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn close_is_idempotent_and_preserves_selection() {
        let mut provider = MockProvider::default();
        provider.activate(Action::Toggle(1), 0);
        provider.activate(Action::Choose(1, 4), 0);
        provider.activate(Action::Close(1), 0);
        provider.activate(Action::Close(1), 0);
        assert!(!provider.snapshot().open[1]);
        assert_eq!(provider.snapshot().selected[1], 4);
    }
}

#[cfg(test)]
mod launcher_tests {
    use super::*;
    use Key::*;
    fn open() -> MockProvider {
        let mut m = MockProvider::default();
        m.activate(Action::Toggle(0), 0);
        m.focus_search(true);
        m
    }
    #[test]
    fn filtered_row_uses_original_id_and_reopens_clean() {
        let mut m = open();
        assert_eq!(m.snapshot().apps.len(), 50);
        for ch in "FiRe".chars() {
            m.search_key(Text(ch), 6);
        }
        assert_eq!(m.snapshot().search.count(50), 2);
        m.search_key(Down, 6);
        let intent = m.search_key(Enter, 6).unwrap();
        assert_eq!(intent, Action::Choose(0, 8));
        m.activate(intent, 0);
        assert!(!m.snapshot().open[0]);
        m.activate(Action::Toggle(0), 0);
        assert_eq!(m.snapshot().search.count(50), 50);
        assert!(!m.snapshot().search.focused);
    }
    #[test]
    fn no_results_and_focus_loss() {
        let mut m = open();
        for ch in "qqq".chars() {
            m.search_key(Text(ch), 6);
        }
        assert_eq!(m.search_key(Enter, 6), None);
        assert!(m.snapshot().open[0]);
        m.focus_search(false);
        m.search_key(Clear, 6);
        assert_eq!(m.snapshot().search.editor.text, "qqq");
        m.focus_search(true);
        m.search_key(Clear, 6);
        assert_eq!(m.search_key(Enter, 6), Some(Action::Choose(0, 0)));
        assert_eq!(m.search_key(Escape, 6), Some(Action::Close(0)));
    }
    #[test]
    fn paging_then_reload_and_pointer_selection() {
        let mut m = open();
        m.search_key(PageDown, 6);
        assert_eq!(m.snapshot().search.cursor.first, 6);
        m.search_key(Down, 6);
        m.fit_search(2);
        assert_eq!(m.snapshot().search.cursor.first, 6);
        m.scroll(3, 2);
        assert_eq!(m.search_key(Enter, 2), Some(Action::Choose(0, 9)));
        m.highlight(10);
        assert_eq!(m.search_key(Enter, 2), Some(Action::Choose(0, 10)));
        m.search_key(Text('é'), 2);
        assert_eq!(m.snapshot().search.cursor.first, 0);
        assert_eq!(m.search_key(Enter, 2), Some(Action::Choose(0, 47)));
    }
}
