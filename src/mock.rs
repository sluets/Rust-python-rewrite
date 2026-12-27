//! The only producer of desktop data in Rev 0.1.
#![forbid(unsafe_code)]
mod fixture;
mod scenarios;
use crate::input::{Key, SearchMode};
use crate::motion::Transition;
use crate::state::{Action, LauncherSource, Snapshot};
use std::time::Instant;
#[derive(Default)]
pub struct MockProvider(Snapshot);
impl MockProvider {
    pub fn take_timer_notice(&mut self) -> Option<(&'static str, String)> {
        let notice = self.0.timer_notice.take();
        if notice.is_some() {
            self.0.open[2] = self.0.live_notification.is_some();
        }
        notice
    }
    pub fn show_timer_notice(&mut self, notice: (&'static str, String)) {
        self.0.timer_notice = Some(notice);
        self.0.open[2] = true;
    }
    pub fn set_volume_icons(&mut self, icons: crate::audio::VolumeIcons) {
        self.0.volume_icons = Some(icons);
    }
    pub fn update_audio(&mut self, snapshot: crate::audio::Snapshot) {
        self.0.live_audio = Some(snapshot);
    }
    pub fn open_sound(&mut self) {
        self.0.sound_open = true;
        self.0.sound_scroll = 0;
        self.0.tray_direct = None;
    }
    pub fn scroll_sound(&mut self, delta: isize, capacity: usize) {
        let count = self
            .0
            .live_audio
            .as_ref()
            .map_or(0, |audio| audio.outputs.len());
        self.0.sound_scroll = self
            .0
            .sound_scroll
            .saturating_add_signed(delta)
            .min(count.saturating_sub(capacity));
    }
    pub fn update_tray(
        &mut self,
        snapshot: crate::tray::Snapshot,
        modules: &[crate::config::Module],
    ) {
        if let Some((id, request)) = self.0.tray_direct {
            let available = modules.iter().any(|module| {
                snapshot
                    .dedicated(*module)
                    .is_some_and(|item| item.id == id)
            }) || (modules.contains(&crate::config::Module::Tray)
                && snapshot.remaining(modules).any(|item| item.id == id));
            let completed_without_menu = snapshot.context_ack == Some(request)
                && snapshot.menu.as_ref().is_none_or(|menu| menu.item != id);
            if !available || completed_without_menu {
                self.0.open[6] = false;
                self.0.tray_direct = None;
            }
        } else if !self.0.sound_open && snapshot.remaining(modules).next().is_none() {
            self.0.open[6] = false;
        }
        self.0.tray_page = self
            .0
            .tray_page
            .min(snapshot.remaining(modules).count().saturating_sub(1) / crate::tray::ITEM_PAGE);
        let previous = self
            .0
            .live_tray
            .as_ref()
            .and_then(|tray| tray.menu.as_ref())
            .map(|menu| menu.generation);
        if snapshot.menu.as_ref().map(|menu| menu.generation) != previous {
            self.0.tray_menu_scroll = 0;
        }
        self.0.live_tray = Some(snapshot);
    }
    pub fn open_tray_item(&mut self, id: u64) -> u64 {
        self.0.sound_open = false;
        self.0.tray_request = self.0.tray_request.wrapping_add(1).max(1);
        self.0.tray_direct = Some((id, self.0.tray_request));
        self.0.tray_menu_scroll = 0;
        self.0.tray_request
    }
    pub fn page_tray(
        &mut self,
        delta: isize,
        modules: &[crate::config::Module],
        menu_capacity: usize,
    ) {
        let state = &mut self.0;
        if let Some(tray) = &state.live_tray {
            if let Some(menu) = &tray.menu {
                state.tray_menu_scroll = state
                    .tray_menu_scroll
                    .saturating_add_signed(delta)
                    .min(menu.rows.len().saturating_sub(menu_capacity));
            } else {
                state.tray_page = state.tray_page.saturating_add_signed(delta).min(
                    tray.remaining(modules).count().saturating_sub(1) / crate::tray::ITEM_PAGE,
                );
            }
        }
    }
    pub fn update_notification(
        &mut self,
        notice: Option<crate::notifications::Notice>,
        animate: bool,
        now: Instant,
    ) {
        self.0.notification_text.retarget(
            notice.as_ref(),
            animate && self.0.live_notification.is_some(),
            now,
        );
        self.0.open[2] = notice.is_some();
        self.0.live_notification = notice;
        self.0.timer_notice = None;
    }
    pub fn advance_notification_text(&mut self, now: Instant) -> bool {
        self.0.notification_text.advance(now)
    }
    pub fn settle_notification_text(&mut self) {
        self.0
            .notification_text
            .retarget(self.0.live_notification.as_ref(), false, Instant::now());
    }
    pub fn snapshot(&self) -> &Snapshot {
        &self.0
    }
    pub fn set_open_windows(
        &mut self,
        windows: Vec<(String, String)>,
        destination: Option<String>,
    ) {
        self.0.launcher_source = LauncherSource::Windows;
        self.0.window_move_destination = destination;
        self.0.marked_windows.clear();
        self.0.apps = windows;
        self.0.search = Default::default();
    }
    pub fn set_installed_apps(
        &mut self,
        apps: Vec<(String, String)>,
        icons: Vec<Option<String>>,
        website_row: Option<usize>,
        rows: usize,
    ) {
        let state = &mut self.0;
        state.launcher_source = LauncherSource::Installed;
        state.hidden_apps_only = false;
        state.apps = apps;
        state.desktop_icons = icons;
        state.website_row = website_row;
        state.status.clear();
        state.search = Default::default();
        state.search.refresh_rows(
            &state.apps,
            &[],
            rows,
            SearchMode::Applications {
                web_start: website_row,
            },
        );
    }
    pub fn refresh_installed_apps(&mut self, update: crate::desktop::RowsUpdate, rows: usize) {
        let state = &mut self.0;
        state.search.refresh_rows(
            &update.rows,
            &update.previous_indices,
            rows,
            SearchMode::Applications {
                web_start: update.web_start,
            },
        );
        state.apps = update.rows;
        state.desktop_icons = update.icons;
        state.hidden_apps_only = update.hidden_only;
        state.website_row = update.web_start;
        state.status.clear();
    }
    pub fn launcher_status(&mut self, message: String) {
        self.0.status = message;
    }
    pub fn windows_to_move(&self, fallback: usize) -> Vec<usize> {
        if self.0.marked_windows.is_empty() {
            vec![fallback]
        } else {
            self.0.marked_windows.iter().copied().collect()
        }
    }
    pub fn refresh_open_windows(
        &mut self,
        next: Vec<(String, String)>,
        previous_indices: &[Option<usize>],
        destination: Option<String>,
        rows: usize,
    ) {
        let state = &mut self.0;
        state.window_move_destination = destination;
        state.marked_windows = state
            .marked_windows
            .iter()
            .filter_map(|&old| previous_indices.get(old).copied().flatten())
            .collect();
        state
            .search
            .refresh_rows(&next, previous_indices, rows, SearchMode::NameAndDetail);
        state.apps = next;
    }
    pub fn preview_seek(&mut self, value: u8) {
        self.0.seek_preview = self
            .0
            .live_media
            .as_ref()
            .filter(|reading| reading.seekable())
            .and_then(|reading| reading.seek_position(value))
            .map(crate::media::SeekPreview::new);
    }
    pub fn expire_seek(&mut self, now: Instant) -> bool {
        self.0
            .seek_preview
            .take_if(|preview| now >= preview.deadline)
            .is_some()
    }
    pub fn update_media(
        &mut self,
        reading: crate::media::Reading,
        max_title_chars: u32,
        animate: bool,
    ) -> bool {
        self.0.beat = None;
        if self.0.live_media.as_ref() == Some(&reading) {
            return false;
        }
        if let Some(preview) = self.0.seek_preview
            && (!reading.seekable()
                || self.0.live_media.as_ref().is_none_or(|old| {
                    old.connection_generation != reading.connection_generation
                        || !old.same_track(&reading)
                        || old.length_us != reading.length_us
                })
                || reading
                    .position
                    .is_some_and(|sample| preview.confirmed(sample.micros)))
        {
            self.0.seek_preview = None;
        }
        // Animate only a visible track-to-track change. Startup, no-player,
        // paused and resume states retain the existing immediate behavior.
        let animate = animate
            && reading.playing
            && !reading.owner.is_empty()
            && self
                .0
                .live_media
                .as_ref()
                .is_some_and(|old| old.playing && !old.owner.is_empty());
        self.0
            .live_title
            .retarget(reading.bar_title(max_title_chars), animate, Instant::now());
        self.0.playing = reading.playing;
        self.0.live_media = Some(reading);
        true
    }
    pub fn advance_media_title(&mut self, now: Instant) -> bool {
        self.0.live_title.advance(now)
    }
    pub fn settle_media_title(&mut self, max_title_chars: u32) {
        if let Some(reading) = &self.0.live_media {
            self.0
                .live_title
                .retarget(reading.bar_title(max_title_chars), false, Instant::now());
        }
    }
    pub fn update_clock(&mut self, clock: crate::clock::Reading) -> bool {
        let state = &mut self.0;
        if clock == state.clock {
            return false;
        }
        // Follow the new month only when displaying the current month.
        if state.month == state.clock.month {
            state.month = clock.month;
        }
        state.clock = clock;
        true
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
    pub fn enable_live_power(&mut self) {
        self.0.live_power = Some(Default::default());
    }
    pub fn power_state(&mut self) -> Option<&mut crate::power::ViewState> {
        self.0.live_power.as_mut()
    }
    pub fn set_wallpapers(&mut self, previews: Vec<String>, status: String) {
        self.0.wallpapers = previews;
        self.0.first_wall_row = 0;
        self.0.selected[1] = 0;
        self.0.live_wallpaper = Some(crate::wallpaper::ViewState {
            status,
            ..Default::default()
        });
    }
    pub fn clear_wallpapers(&mut self) {
        self.0.wallpapers.clear();
        self.0.live_wallpaper = None;
    }
    pub fn wallpaper_state(&mut self) -> Option<&mut crate::wallpaper::ViewState> {
        self.0.live_wallpaper.as_mut()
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
    fn search_mode(state: &Snapshot) -> SearchMode {
        match state.launcher_source {
            LauncherSource::Demo => SearchMode::Name,
            LauncherSource::Windows => SearchMode::NameAndDetail,
            LauncherSource::Installed => SearchMode::Applications {
                web_start: state.website_row,
            },
        }
    }
    pub fn paste_search(&mut self, text: &str) {
        let state = &mut self.0;
        if state.open[0] && state.search.focused {
            let mode = Self::search_mode(state);
            if state.launcher_source == LauncherSource::Installed {
                state.status.clear();
            }
            state.search.paste(text, &state.apps, mode);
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
            Key::FavoriteApp | Key::HideApp
                if state.launcher_source == LauncherSource::Installed
                    && (state.website_row.is_none()
                        || !crate::desktop::is_web_query(&state.search.editor.text)) =>
            {
                state
                    .search
                    .app(state.search.cursor.index, state.apps.len())
                    .map(|index| {
                        if key == Key::FavoriteApp {
                            Action::FavoriteApp(index)
                        } else {
                            Action::HideApp(index)
                        }
                    })
            }
            Key::ToggleHiddenApps if state.launcher_source == LauncherSource::Installed => {
                Some(Action::ToggleHiddenApps)
            }
            Key::ControlEnter
                if state.window_move_destination.is_some()
                    || state.launcher_source == LauncherSource::Installed =>
            {
                state
                    .marked_windows
                    .first()
                    .copied()
                    .or_else(|| {
                        state
                            .search
                            .app(state.search.cursor.index, state.apps.len())
                    })
                    .map(Action::MoveWindow)
            }
            _ => {
                if state.launcher_source == LauncherSource::Installed {
                    state.status.clear();
                }
                let mode = Self::search_mode(state);
                state.search.key(key, &state.apps, rows, mode);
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
            Theme(_) | Music(_) => (),
            SampleChoice(i) => state.sample_on = i == 1,
            RunMotion => state.motion_start = Some(Instant::now()),
            Track(_) | Media | Seek(_) if state.empty => return,
            Month(step) => state.month = (state.month + step).clamp(1900 * 12, 2100 * 12 + 11),
            Track(step) => {
                state.track = (state.track as i32 + step).rem_euclid(3) as usize;
                state.seconds = 0;
            }
            Seek(n) => state.seconds = n.min(180),
            MediaVolume(_) | MediaQuit => return,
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
            NotificationDismiss(_) | NotificationInvoke(_, _) => return,
            Replay => state.cards = [true; 3],
            Workspace(n) => state.workspace = n,
            LiveWorkspace(_) => return,
            MoveWindow(_) => return,
            FavoriteApp(_) | HideApp(_) | ToggleHiddenApps => return,
            MarkWindow(index) => {
                if state.launcher_source == LauncherSource::Windows
                    && state.window_move_destination.is_some()
                    && index < state.apps.len()
                    && !state.marked_windows.remove(&index)
                {
                    state.marked_windows.insert(index);
                }
            }
            Media => state.playing ^= true,
            // External utility shortcuts have no persistent selection in the mock.
            Network | Bluetooth | Volume => {}
            TrayActivate(_)
            | TrayBarItem(_)
            | TrayDedicated(_)
            | TrayContext(_)
            | TraySecondary(_)
            | TrayScroll(_, _)
            | TrayMenuRow(_, _)
            | TrayMenuBack(_)
            | TrayMenuClose
            | TrayPage(_)
            | SoundVolume(_)
            | SoundMute
            | SoundSelect(_)
            | SoundMixer
            | SoundScroll(_) => return,
            Clock => state.date ^= true,
            Power => state.open[3] ^= true,
            LivePower(_) => return,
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
            WallpaperOutput(_) | WallpaperApply(_) => return,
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
        if !state.open[6] {
            state.tray_direct = None;
            state.sound_open = false;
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
                state.timer_notice_revision = state.timer_notice_revision.wrapping_add(1);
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
        if !state.open[5] {
            state.seek_preview = None;
        }
        if state.live_media.is_some() || !state.open[5] || !state.playing {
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

#[test]
fn refreshed_window_rows_keep_search_and_marks_on_surviving_windows() {
    use crate::input::Key;

    let mut model = MockProvider::default();
    model.set_open_windows(
        vec![
            ("Doc A".into(), "editor".into()),
            ("Doc B".into(), "editor".into()),
            ("Doc C".into(), "editor".into()),
        ],
        Some("1".into()),
    );
    model.activate(Action::Toggle(0), 0);
    model.focus_search(true);
    model.activate(Action::MarkWindow(0), 0);
    model.activate(Action::MarkWindow(2), 0);
    model.search_key(Key::Text('d'), 6);
    model.search_key(Key::Down, 6);
    model.search_key(Key::Down, 6);
    model.refresh_open_windows(
        vec![
            ("Doc B".into(), "editor".into()),
            ("Doc C edited".into(), "editor".into()),
            ("Doc D".into(), "editor".into()),
        ],
        &[None, Some(0), Some(1)],
        Some("3".into()),
        6,
    );
    assert_eq!(
        model.snapshot().window_move_destination.as_deref(),
        Some("3")
    );
    assert_eq!(model.snapshot().search.editor.text, "d");
    assert_eq!(model.windows_to_move(2), [1]);
    assert_eq!(model.search_key(Key::Enter, 6), Some(Action::Choose(0, 1)));
}
#[cfg(test)]
mod tests;

#[cfg(test)]
mod launcher_tests;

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
mod panel_tests;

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
