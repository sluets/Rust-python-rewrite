//! The only producer of desktop data in Rev 0.1.
#![forbid(unsafe_code)]
use crate::input::Key;
use crate::motion::Transition;
use crate::state::{Action, Snapshot};
use std::time::Instant;
#[derive(Default)]
pub struct MockProvider(Snapshot);
impl MockProvider {
    pub fn snapshot(&self) -> &Snapshot {
        &self.0
    }
    #[cfg(test)]
    pub fn expire_timer(&mut self) {
        self.0.timer.end = Some(Instant::now());
        self.0.timer.tick = self.0.timer.end;
        let action = self.due(Instant::now()).unwrap();
        self.activate(action, 0);
    }
    #[cfg(test)]
    pub fn settle(&mut self) {
        self.0.rounding.finish();
        self.0.alpha.finish();
    }
    pub fn fit_grid(&mut self, cols: usize, rows: usize) {
        let s = &mut self.0;
        let current = s.selected[1] / cols;
        let last = s.wallpapers.len().div_ceil(cols).saturating_sub(rows);
        s.first_wall_row = s
            .first_wall_row
            .min(last)
            .min(current)
            .max((current + 1).saturating_sub(rows));
    }
    pub fn move_grid(&mut self, key: Key, cols: usize, rows: usize) {
        let s = &mut self.0;
        let last = s.wallpapers.len().saturating_sub(1);
        let index = s.selected[1];
        let step = match key {
            Key::Up => -(cols as isize),
            Key::Down => cols as isize,
            Key::Left => -1,
            Key::Right => 1,
            Key::Home => -(index as isize),
            Key::End => last as isize,
            Key::PageDown | Key::PageUp => {
                let delta = if key == Key::PageDown {
                    rows as isize
                } else {
                    -(rows as isize)
                };
                s.first_wall_row = s.first_wall_row.saturating_add_signed(delta);
                delta * cols as isize
            }
            _ => return,
        };
        s.selected[1] = index.saturating_add_signed(step).min(last);
        self.fit_grid(cols, rows)
    }
    pub fn scroll_grid(&mut self, delta: isize, cols: usize, rows: usize) {
        let s = &mut self.0;
        let last = s.wallpapers.len().div_ceil(cols).saturating_sub(rows);
        s.first_wall_row = s.first_wall_row.saturating_add_signed(delta).min(last);
        let row = (s.selected[1] / cols).clamp(s.first_wall_row, s.first_wall_row + rows - 1);
        s.selected[1] =
            (row * cols + s.selected[1] % cols).min(s.wallpapers.len().saturating_sub(1));
    }
    pub fn tray_key(&self, key: Key) -> Option<Action> {
        let state = &self.0;
        match key {
            Key::Left | Key::Right => {
                let n = state.tray.len();
                let icon = match (key, state.menu) {
                    (Key::Left, Some(i)) => (i + n - 1) % n,
                    (Key::Left, None) => n - 1,
                    (_, Some(i)) => (i + 1) % n,
                    (_, None) => 0,
                };
                Some(Action::Menu(Some(icon)))
            }
            Key::Enter | Key::Up | Key::Down if state.menu.is_none() => Some(Action::Menu(Some(0))),
            Key::Enter => Some(Action::Command(state.highlighted.unwrap_or(0))),
            Key::Down => Some(Action::HighlightCommand(
                state.highlighted.map_or(0, |i| (i + 1) % 3),
            )),
            Key::Up => Some(Action::HighlightCommand(
                state.highlighted.map_or(2, |i| (i + 2) % 3),
            )),
            Key::Escape if state.menu.is_some() => Some(Action::Menu(None)),
            Key::Escape => Some(Action::Close(6)),
            _ => None,
        }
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
    // Pointer navigation shares the keyboard cursor without activating a choice.
    pub fn point_at(&mut self, target: Option<Action>) {
        match target {
            Some(Action::Command(i)) => self.0.highlighted = Some(i),
            Some(Action::Choose(0, id)) => self.highlight(id),
            Some(Action::Choose(1, id)) if id < self.0.wallpapers.len() => self.0.selected[1] = id,
            _ => (),
        }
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
        self.activate_timed(a, animation_ms, animation_ms);
    }
    pub fn activate_timed(&mut self, a: Action, animation_ms: u32, burst_ms: u32) {
        let state = &mut self.0;
        use Action::*;
        let old_open = state.open;
        match a {
            Calc(c) => state.calc.key(c),
            Tick | Time(_) => (),
            LabPage(page) => state.page = page.min(2),
            ScrollSamples(steps) => {
                state.scroll = state
                    .scroll
                    .saturating_add_signed(steps)
                    .min(state.wallpapers.len().saturating_sub(3))
            }
            SampleChoice(i) => state.sample_on = i == 1,
            RunMotion => state.motion_start = Some(Instant::now()),
            Track(_) | Media | Seek(_) if state.empty => return,
            Month(step) => state.month = (state.month + step).clamp(1900 * 12, 2100 * 12 + 11),
            Track(step) => {
                state.track = (state.track as i32 + step).rem_euclid(3) as usize;
                state.seconds = 0;
                state.media[0] = [
                    "II  NoMeansNo - Rags",
                    "II  The Very Long…",
                    "II  Unknown track",
                ][state.track]
                    .into();
            }
            Seek(n) => state.seconds = n.min(180),
            Level(n) => {
                state.level = n.min(100);
                state.volume = format!("{}%", state.level);
            }
            Menu(icon) => {
                state.menu = icon;
                state.highlighted = None;
            }
            HighlightCommand(i) => state.highlighted = Some(i),
            Command(index) => {
                state.highlighted = None;
                if let Some(icon) = state.menu.take() {
                    state.status = format!(
                        "{}  /  {}",
                        state.tray[icon].0,
                        ["Open", "Mute", "Quit"][index]
                    );
                }
            }
            Dismiss(i) => {
                if state.cards[i] {
                    state.card_motion[i].retarget(0., burst_ms);
                    state.cards[i] = false;
                }
            }
            Replay => state.cards = [true; 3],
            Workspace(n) => state.workspace = n,
            Media => state.playing ^= true,
            // External utility shortcuts have no persistent selection in the mock.
            Network | Bluetooth | Volume => {}
            Clock => state.date ^= true,
            Power => state.open[3] ^= true,
            Toggle(i) => {
                state.open[i] ^= true;
                if i == 7 && state.open[i] && !state.empty {
                    state.cards = [true; 3];
                }
            }
            Close(i) => state.open[i] = false,
            Choose(0, id) => {
                if let Some((name, _)) = state.apps.get(id) {
                    eprintln!("mock launch: {name}");
                    state.open[0] = false;
                    match name.as_str() {
                        "Calculator" => state.open[8] = true,
                        "Timer · Stopwatch · Alarm" => state.open[9] = true,
                        _ => {}
                    }
                }
            }
            Choose(1, id) => {
                if let Some(file) = state.wallpapers.get(id) {
                    state.selected[1] = id;
                    eprintln!("mock wallpaper: {file}");
                }
            }
            Choose(3, j) => {
                state.selected[3] = j;
                eprintln!("Simulated {}", state.power[j].1);
            }
            Choose(i, j) => state.selected[i] = j,
            Round => {
                state.round ^= true;
                state
                    .rounding
                    .retarget(state.round as u8 as f32, animation_ms);
            }
            Fade => {
                state.fade ^= true;
                state.alpha.retarget(state.fade as u8 as f32, animation_ms);
            }
            Reset => {
                state.round = false;
                state.fade = false;
                state.rounding.retarget(0., animation_ms);
                state.alpha.retarget(0., animation_ms);
            }
        }
        if !state.open[2] {
            state.timer_notice = None;
        }
        let command = if let Time(cmd) = a { Some(cmd) } else { None };
        if matches!(a, Time(_) | Tick) || state.open[9] != old_open[9] {
            if !state.open[9] {
                state.timer.editor = None;
            }
            let alarm = state.timer.take_alarm(crate::events::wall_seconds());
            let duration = state.timer.duration;
            let done = state.timer.update(command, Instant::now(), true);
            if alarm || done {
                let title = match (alarm, done) {
                    (true, true) => "Alarm + timer",
                    (true, false) => "Alarm",
                    _ => "Timer finished",
                };
                let detail = if alarm {
                    crate::tools::clock_time(state.timer.alarm)
                } else {
                    crate::tools::time(duration.into())
                };
                state.timer_notice = Some((title, format!("{detail}  ·  Click to dismiss")));
                state.open[2] = true;
            }
        }
        for (i, was_open) in old_open.iter().enumerate().take(8) {
            if *was_open != state.open[i] {
                state.switches[i].retarget(state.open[i] as u8 as f32, animation_ms);
            }
        }
        if state.open[7] && matches!(a, Replay | Toggle(7)) {
            for (t, visible) in state.card_motion.iter_mut().zip(state.cards) {
                *t = Transition::fixed(0.);
                if visible {
                    t.retarget(1., burst_ms);
                }
            }
        }
        if matches!(a, Toggle(0) | Close(0) | Choose(0, _)) && !state.open[0] {
            state.search = Default::default();
        }
        if !state.open[6] {
            state.menu = None;
        }
        if !state.open[7] || !state.cards[1] {
            state.expires = None;
        } else if matches!(a, Replay | Toggle(7)) {
            state.expires = Some(Instant::now() + std::time::Duration::from_secs(6));
        }
        if !state.open[5] || !state.playing {
            state.beat = None;
        } else if matches!(a, Toggle(5) | Media | Seek(_) | Track(_)) {
            state.beat = Some(Instant::now() + std::time::Duration::from_secs(1));
        }
        if !matches!(
            a,
            Seek(_) | Level(_) | Tick | Time(crate::tools::Tool::Type(_))
        ) {
            eprintln!("mock {a:?}");
        }
    }
}
impl Default for Snapshot {
    fn default() -> Self {
        Self {
            search: Default::default(),
            workspaces: vec![1, 2, 3, 5],
            first_wall_row: 0,
            wallpapers: (0..72)
                .map(|i| format!("assets/wallpapers/{i:02}.{}", ["webp", "png", "jpg"][i % 3]))
                .collect(),
            artwork: "assets/record.svg".into(),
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
                ("Timer · Stopwatch · Alarm", "Timer"),
            ]
            .into_iter()
            .map(|(a, b)| (a.into(), b.into()))
            .collect(),
            power: [
                ("⏻", "Power off"),
                ("↻", "Reboot"),
                ("↺", "Restart shell"),
                ("☾", "Suspend"),
                ("◇", "Lock"),
                ("↪", "Log out"),
            ]
            .map(|(a, b)| (a.into(), b.into()))
            .into(),
            notification: ("NoMeansNo – Rags".into(), "Tauon  /  Now playing".into()),
            media: ["II  NoMeansNo - Rags".into(), ">  Paused".into()],
            clock: ["12/16/2026  4:20 PM".into(), "4:20 PM".into()],
            volume: "64%".into(),
            workspace: 2,
            playing: true,
            date: true,
            full_date: "Wednesday   ·   December 16".into(),
            tray: vec![
                ("Chat", "Chat"),
                ("Mail", "Mail"),
                ("Music", "Music"),
                ("Files", "Files"),
            ],
            tracks: [
                ("Rags", "NoMeansNo", "assets/record.svg"),
                (
                    "The Very Long Road Back to the Edge of the World",
                    "Sample artist",
                    "assets/wallpapers/03.webp",
                ),
                ("", "", "assets/icons/Music.svg"),
            ],
            notifications: [
                ("New message", "Chat   ·   Click to dismiss", "Chat"),
                (
                    "Download complete",
                    "Files   ·   Expires in 6 seconds",
                    "Files",
                ),
                ("Now playing", "NoMeansNo   /   Rags", "Music"),
            ],
            month: 2026 * 12 + 11,
            track: 0,
            seconds: 48,
            level: 64,
            menu: None,
            highlighted: None,
            status: "Select an icon".into(),
            cards: [true; 3],
            expires: None,
            beat: None,
            open: [false; 10],
            calc: Default::default(),
            timer: Default::default(),
            timer_notice: None,
            selected: [0, 2, 0, 0],
            round: false,
            fade: false,
            rounding: Transition::fixed(0.),
            alpha: Transition::fixed(0.),
            switches: [Transition::fixed(0.); 8],
            card_motion: [Transition::fixed(1.); 3],
            page: 0,
            scroll: 0,
            sample_on: true,
            motion_start: None,
            empty: false,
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
        assert_eq!(m.snapshot().apps.len(), 51);
        for ch in "FiRe".chars() {
            m.search_key(Text(ch), 6);
        }
        assert_eq!(m.snapshot().search.count(51), 2);
        m.search_key(Down, 6);
        let intent = m.search_key(Enter, 6).unwrap();
        assert_eq!(intent, Action::Choose(0, 8));
        m.activate(intent, 0);
        assert!(!m.snapshot().open[0]);
        m.activate(Action::Toggle(0), 0);
        assert_eq!(m.snapshot().search.count(51), 51);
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

#[test]
fn gallery_navigation_and_resize() {
    let mut m = MockProvider::default();
    m.move_grid(Key::PageDown, 5, 3);
    assert_eq!((m.0.first_wall_row, m.0.selected[1]), (3, 17));
    m.scroll_grid(100, 5, 3);
    assert_eq!(m.0.first_wall_row, 12);
    m.move_grid(Key::End, 5, 3);
    m.move_grid(Key::Right, 5, 3);
    assert_eq!(m.0.selected[1], 71);
    m.fit_grid(8, 6);
    assert_eq!(m.0.first_wall_row, 3);
    m.move_grid(Key::Home, 8, 6);
    assert_eq!((m.0.first_wall_row, m.0.selected[1]), (0, 0));
}

// Monday-first calendar. The demo never reads the system clock.
pub fn calendar(month: i32) -> (usize, usize) {
    let year = month / 12;
    let y = year - 1;
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let lengths = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    let i = (month % 12) as usize;
    let days = (365 * y + y / 4 - y / 100 + y / 400) as usize + lengths[..i].iter().sum::<usize>();
    (days % 7, lengths[i])
}
impl MockProvider {
    pub fn due(&self, now: Instant) -> Option<Action> {
        let s = self.snapshot();
        if s.timer
            .alarm_at
            .is_some_and(|t| crate::events::wall_seconds() >= t)
            || s.timer.tick.is_some_and(|t| now >= t)
        {
            return Some(Action::Tick);
        }
        if s.expires.is_some_and(|at| now >= at) {
            return Some(Action::Dismiss(1));
        }
        if s.beat.is_some_and(|at| now >= at) {
            return Some(if s.seconds >= 179 {
                Action::Track(1)
            } else {
                Action::Seek(s.seconds + 1)
            });
        }
        None
    }
}

#[cfg(test)]
mod panel_tests {
    use super::*;
    use Action::*;
    #[test]
    fn month_edges() {
        assert_eq!(calendar(2026 * 12 + 11), (1, 31));
        assert_eq!(calendar(2000 * 12 + 1).1, 29);
        assert_eq!(calendar(1900 * 12 + 1).1, 28);
        let mut m = MockProvider::default();
        m.activate(Month(1), 0);
        assert_eq!(m.snapshot().month, 2027 * 12);
    }
    #[test]
    fn replay_dismiss_and_expire() {
        let mut m = MockProvider::default();
        m.activate(Toggle(7), 0);
        m.activate(Dismiss(0), 0);
        let action = m.due(m.0.deadline().unwrap()).unwrap();
        m.activate(action, 0);
        assert_eq!(m.0.cards, [false, false, true]);
        assert!(m.0.deadline().is_none());
        m.activate(Replay, 0);
        assert_eq!(m.0.cards, [true; 3]);
        m.activate(Close(7), 0);
        assert!(m.0.deadline().is_none());
    }
    #[test]
    fn player_only_ticks_when_visible_and_playing() {
        let mut m = MockProvider::default();
        assert!(m.0.deadline().is_none());
        m.activate(Toggle(5), 0);
        assert_eq!(m.due(m.0.deadline().unwrap()), Some(Seek(49)));
        m.activate(Media, 0);
        assert!(m.0.deadline().is_none());
        m.activate(Track(-1), 0);
        assert_eq!(m.0.track, 2);
        m.activate(Seek(180), 0);
        m.activate(Media, 0);
        assert_eq!(m.due(m.0.deadline().unwrap()), Some(Track(1)));
        m.activate(Close(5), 0);
        assert!(m.0.deadline().is_none());
    }
}

impl MockProvider {
    // Returns the demo previews to show. Explicit --app choices take precedence.
    pub fn scenario(&mut self, name: &str) -> Result<&'static [usize], String> {
        let s = &mut self.0;
        match name {
            "normal" => Ok(&[]),
            "empty" => {
                s.empty = true;
                s.playing = false;
                s.media = ["No media".into(), "No media".into()];
                s.cards = [false; 3];
                s.card_motion = [Transition::fixed(0.); 3];
                s.apps.clear();
                Ok(&[0, 5, 7])
            }
            "crowded" => {
                s.workspaces = (1..=20).collect();
                s.tray.extend([
                    ("Audio", "Audio"),
                    ("Web", "Browser"),
                    ("Archive", "Archive"),
                    ("Video", "Video"),
                    ("Games", "Games"),
                    ("System", "System"),
                ]);
                Ok(&[6])
            }
            "long-text" => {
                s.apps[0].0 = "A launcher entry with a very long display name — 日本語 • Åß".into();
                s.notification = (
                    "A notification with a much longer title than the available width".into(),
                    "Art, metadata and overflow • long text test".into(),
                );
                self.activate(Action::Track(1), 0);
                Ok(&[0, 2, 5])
            }
            "burst" => Ok(&[7]),
            "wallpaper" => Ok(&[1]),
            "animation" => {
                s.page = 2;
                s.motion_start = Some(Instant::now());
                Ok(&[7])
            }
            _ => Err(format!("Unknown scenario {name}. See --help")),
        }
    }
}

#[test]
fn tray_keyboard_and_pointer_agree() {
    let mut m = MockProvider::default();
    m.scenario("crowded").unwrap();
    m.activate(Action::Toggle(6), 0);
    for key in [Key::Left, Key::Up] {
        m.activate(m.tray_key(key).unwrap(), 0);
    }
    assert_eq!(m.snapshot().menu, Some(9));
    assert_eq!(m.tray_key(Key::Enter), Some(Action::Command(2)));
    m.point_at(Some(Action::Command(1)));
    assert_eq!(m.tray_key(Key::Enter), Some(Action::Command(1)));
    m.activate(m.tray_key(Key::Escape).unwrap(), 0);
    assert_eq!(m.tray_key(Key::Escape), Some(Action::Close(6)));
}

#[test]
fn motion_and_burst_reach_idle() {
    let cfg = crate::config::Config::fixture();
    let mut m = MockProvider::default();
    let scene = |m: &MockProvider| {
        let v = crate::ui::View {
            config: &cfg,
            model: m.snapshot(),
            hover: None,
            pressed: None,
        };
        (v.lab(780., 700.), v.preview(7, 400., 358.))
    };
    m.activate(Action::LabPage(2), 180);
    m.activate(Action::RunMotion, 180);
    m.activate(Action::Toggle(7), 180);
    let (lab, burst) = scene(&m);
    assert!(lab.animating && burst.animating);
    m.0.motion_start = Some(Instant::now() - std::time::Duration::from_secs(30));
    for i in 0..3 {
        m.activate(Action::Dismiss(i), 180);
        m.0.card_motion[i].finish();
    }
    let (lab, burst) = scene(&m);
    assert!(!lab.animating && !burst.animating);
    assert_eq!(burst.hits.len(), 1);
    assert!(m.0.deadline().is_none());
}

#[test]
fn utility_launch_and_timer_notification() {
    use crate::tools::Tool::*;
    use Action::*;
    let mut m = MockProvider::default();
    for (name, i) in [("calc", 8), ("timer", 9), ("alarm", 9), ("stopwatch", 9)] {
        m.activate(Toggle(0), 0);
        m.focus_search(true);
        for ch in name.chars() {
            m.search_key(Key::Text(ch), 6);
        }
        let a = m.search_key(Key::Enter, 6).unwrap();
        m.activate(a, 0);
        assert!(m.0.open[i] && !m.0.open[0]);
    }
    m.activate(Time(Set(10)), 0);
    m.activate(Time(Run), 0);
    m.activate(Close(9), 0);
    assert!(m.0.timer.status().is_some());
    m.expire_timer();
    assert!(m.0.open[2] && m.0.timer_notice.is_some() && !m.0.open[9]);
    assert!(m.0.deadline().is_none());
    m.activate(Close(2), 0);
    assert!(m.0.timer_notice.is_none());
}

#[test]
fn all_three_statuses_survive_window_close_and_alarm_dismissal() {
    use crate::tools::Tool::*;
    use Action::*;
    let mut m = MockProvider::default();
    for a in [
        Toggle(9),
        Time(Run),
        Time(Page(1)),
        Time(Watch),
        Time(Page(2)),
        Time(Arm),
        Close(9),
    ] {
        m.activate(a, 0)
    }
    let text = m.0.timer.status().unwrap();
    for part in ["Timer ", "SW ", "Alarm "] {
        assert!(text.contains(part))
    }
    assert!(m.0.timer.tick.is_some());
    m.0.timer.alarm_at = Some(crate::events::wall_seconds() - 1);
    let due = m.due(Instant::now()).unwrap();
    m.activate(due, 0);
    assert!(m.0.open[2]);
    assert_eq!(m.0.timer_notice.as_ref().unwrap().0, "Alarm");
    assert!(!m.0.timer.status().unwrap().contains("Alarm"));
    m.activate(Close(2), 0);
    assert!(m.0.timer_notice.is_none());
    m.activate(Time(Watch), 0);
    m.activate(Time(crate::tools::Tool::Reset), 0);
    assert!(m.0.timer.status().is_none());
}
