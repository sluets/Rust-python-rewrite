//! Keyboard, pointer and scrolling interaction.
use super::*;

impl App {
    pub(super) fn rows(&self) -> usize {
        self.config.views[0].0.rows.unwrap_or(1) as usize
    }
    pub(super) fn set_keyboard_focus(&mut self, id: Option<Id>) {
        self.clipboard.cancel_paste();
        if id.is_none()
            && let Some(e) = self.editor.as_mut()
            && e.in_menu()
        {
            e.click(editor::Control::Dismiss);
        }
        if self.keyboard_focus == Some(PREVIEW + 6)
            && id != self.keyboard_focus
            && self.model.snapshot().menu.is_some()
        {
            self.dispatch(Action::Menu(None));
        }
        self.keyboard.cancel();
        for key in [self.keyboard_focus, id].into_iter().flatten() {
            if let Some(surface) = self.surfaces.get_mut(&key) {
                surface.frames.dirty = true;
            }
        }
        self.keyboard_focus = id;
        self.model.focus_search(id == Some(PREVIEW));
        if let Some(model) = &mut self.window_model {
            model.focus_search(id == Some(WINDOWS));
        }
        if let Some(s) = self.surfaces.get_mut(&PREVIEW) {
            s.frames.dirty = true;
        }
    }
    pub(super) fn grid(&self) -> (usize, usize) {
        let l = &self.config.views[1].0;
        (l.columns.unwrap() as usize, l.rows.unwrap() as usize)
    }
    pub(super) fn suppressed(flags: [bool; 2], id: Id) -> bool {
        (PREVIEW..=WALL).contains(&id) && flags[(id - PREVIEW) as usize]
    }
    pub(super) fn suppress_pointer(&mut self, id: Id) {
        self.suppress_hover[(id - PREVIEW) as usize] = true;
        if let Some(s) = self.surfaces.get_mut(&id) {
            s.hover = None;
            s.pressed = None;
            s.frames.dirty = true;
        }
    }
    pub(super) fn on_key(&mut self, key: Key) {
        self.clipboard.cancel_paste();
        let Some(id) = self.keyboard_focus else {
            return;
        };
        let Some(s) = self.surfaces.get_mut(&id) else {
            return;
        };
        if let Some(player) = self.music_player.as_mut() {
            self.quit |= player.key(key, s.ui_scale.base(s.height as f32));
            s.frames.dirty = true;
            return;
        }
        if id == 0
            && let Some(editor) = self.editor.as_mut()
        {
            if editor.typing() {
                editor.key(key);
                s.frames.dirty = true;
                return;
            }
            if key == Key::Escape {
                s.frames.dirty = true;
                if editor.click(editor::Control::Close) {
                    self.close_editor();
                }
                return;
            }
            if !matches!(key, Key::Tab(_) | Key::Enter | Key::Text(' ')) {
                return;
            }
        }
        if id == PREVIEW + 9 && self.model.snapshot().timer.editor.is_some() {
            s.nav = None;
            self.dispatch(Action::Time(crate::tools::Tool::Type(key)));
            return;
        }
        if let Key::Tab(reverse) = key {
            s.nav = s.scene.traverse(s.nav, reverse);
            s.frames.dirty = true;
            s.hover = None;
            if let Some(a) = s.nav {
                if id == WINDOWS
                    && let Some(model) = &mut self.window_model
                {
                    model.point_at(Some(a));
                } else {
                    self.model.point_at(Some(a));
                }
                if matches!(id, PREVIEW | WALL) {
                    self.suppress_pointer(id);
                }
            }
            return;
        }
        if id == PREVIEW + 3
            && self.model.snapshot().live_power.is_some()
            && matches!(key, Key::Left | Key::Right | Key::Up | Key::Down)
        {
            s.nav = s.scene.traverse(s.nav, matches!(key, Key::Left | Key::Up));
            s.frames.dirty = true;
            s.hover = None;
            return;
        }
        if id == PREVIEW + 6
            && self.model.snapshot().live_tray.is_some()
            && !(self.model.snapshot().sound_open
                && matches!(s.nav, Some(Action::SoundVolume(_)))
                && matches!(key, Key::Left | Key::Right))
            && matches!(key, Key::Left | Key::Right | Key::Up | Key::Down)
        {
            s.nav = s.scene.traverse(s.nav, matches!(key, Key::Left | Key::Up));
            s.frames.dirty = true;
            s.hover = None;
            return;
        }
        if let Some(target) = s.nav {
            let m = self.model.snapshot();
            let delta = if key == Key::Left { -5 } else { 5 };
            match (target, key) {
                (Action::Seek(_), Key::Left | Key::Right) => {
                    let value = m
                        .live_media
                        .as_ref()
                        .and_then(|reading| {
                            reading.seek_value(m.media_position(std::time::Instant::now())?)
                        })
                        .unwrap_or(m.seconds);
                    self.dispatch(Action::Seek(value.saturating_add_signed(delta)));
                    return;
                }
                (Action::MediaVolume(_), Key::Left | Key::Right) => {
                    if let Some(volume) = m
                        .live_media
                        .as_ref()
                        .and_then(|reading| reading.volume_percent)
                    {
                        self.dispatch(Action::MediaVolume(
                            (volume.min(100) as u8)
                                .saturating_add_signed(delta)
                                .min(100),
                        ));
                    }
                    return;
                }
                (Action::SoundVolume(_), Key::Left | Key::Right) => {
                    if let Some(output) = m.live_audio.as_ref().and_then(|audio| audio.selected()) {
                        self.dispatch(Action::SoundVolume(
                            (output.volume.min(100) as u8)
                                .saturating_add_signed(delta)
                                .min(100),
                        ));
                    }
                    return;
                }
                (Action::Level(_), Key::Left | Key::Right) => {
                    self.dispatch(Action::Level(m.level.saturating_add_signed(delta)));
                    return;
                }
                (
                    Action::Seek(_)
                    | Action::Level(_)
                    | Action::SoundVolume(_)
                    | Action::MediaVolume(_),
                    Key::Enter | Key::Text(' '),
                ) => return,
                (_, Key::Enter | Key::Text(' ')) => {
                    if matches!(target, Action::Menu(Some(_))) {
                        s.nav = Some(Action::Command(0));
                    }
                    if let Action::Choose(1, index) = target
                        && self.wallpaper_picker.is_some()
                    {
                        self.dispatch(Action::WallpaperApply(index));
                        return;
                    }
                    if id == WINDOWS {
                        self.dispatch_window(target);
                        return;
                    }
                    self.dispatch(target);
                    if matches!(target, Action::Menu(Some(_))) {
                        self.dispatch(Action::HighlightCommand(0));
                    }
                    if matches!(target, Action::Choose(1, _)) {
                        self.dispatch(Action::Close(1));
                    }
                    return;
                }
                _ => {
                    s.nav = None;
                    s.frames.dirty = true;
                }
            }
        }
        match self.keyboard_focus {
            Some(id) if id == PREVIEW + 8 && key != Key::Escape => {
                let op = match key {
                    Key::Text(c) if "0123456789.+-*/=".contains(c) => c,
                    Key::Text('c' | 'C') | Key::Clear | Key::Delete => 'C',
                    Key::Text('%') => '%',
                    Key::Enter => '=',
                    Key::Backspace => '←',
                    _ => return,
                };
                self.dispatch(Action::Calc(op));
            }
            Some(WINDOWS) => {
                s.frames.dirty = true;
                let rows = self.rows();
                if let Some(model) = &mut self.window_model
                    && let Some(action) = model.search_key(key, rows)
                {
                    self.dispatch_window(action);
                }
            }
            Some(PREVIEW) => {
                self.suppress_pointer(PREVIEW);
                if let Some(action) = self.model.search_key(key, self.rows()) {
                    self.dispatch(action);
                }
            }
            Some(WALL) if key != Key::Escape => {
                self.suppress_pointer(WALL);
                if key == Key::Enter {
                    let index = self.model.snapshot().selected[1];
                    if self.wallpaper_picker.is_some() {
                        self.dispatch(Action::WallpaperApply(index));
                    } else {
                        self.dispatch(Action::Choose(1, index));
                        self.dispatch(Action::Close(1));
                    }
                } else {
                    let (cols, rows) = self.grid();
                    self.model.move_grid(key, cols, rows);
                }
            }
            Some(id) if id == PREVIEW + 6 => {
                if self.model.snapshot().sound_open {
                    match key {
                        Key::Escape => self.dispatch(Action::Close(6)),
                        Key::PageUp => self.dispatch(Action::SoundScroll(-1)),
                        Key::PageDown => self.dispatch(Action::SoundScroll(1)),
                        _ => (),
                    }
                } else if let Some(tray) = &self.model.snapshot().live_tray {
                    let action = match key {
                        Key::Escape if tray.menu.is_some() => Some(Action::TrayMenuClose),
                        Key::Escape => Some(Action::Close(6)),
                        Key::PageUp => Some(Action::TrayPage(-1)),
                        Key::PageDown => Some(Action::TrayPage(1)),
                        _ => None,
                    };
                    if let Some(action) = action {
                        self.dispatch(action);
                    }
                } else if let Some(action) = self.model.tray_key(key) {
                    self.dispatch(action);
                }
            }
            Some(id) if id == PREVIEW + 4 && matches!(key, Key::Right | Key::Left) => {
                self.dispatch(Action::Month(if key == Key::Right { 1 } else { -1 }))
            }
            Some(id) if id > PREVIEW && key == Key::Escape => {
                self.dispatch(Action::Close((id - PREVIEW) as usize))
            }
            _ => (),
        }
    }
    pub(super) fn scroll_view(&mut self, value: f64) {
        if let Some(player) = self.music_player.as_mut() {
            if let Some(surface) = self.surfaces.get_mut(&0) {
                self.wheel += value;
                let steps = (self.wheel / 10.).trunc() as isize;
                if steps != 0 {
                    self.wheel -= steps as f64 * 10.;
                    player.scroll(steps, surface.ui_scale.base(surface.height as f32));
                    surface.frames.dirty = true;
                }
            }
            return;
        }
        if let Some(s) = self.focus.and_then(|id| self.surfaces.get_mut(&id)) {
            s.frames.dirty |= s.nav.take().is_some();
        }
        if self.model.snapshot().sound_open && self.focus == Some(PREVIEW + 6) {
            self.wheel += value;
            let steps = (self.wheel / 10.).trunc() as i32;
            if steps != 0 {
                self.wheel -= f64::from(steps) * 10.;
                let hit = self
                    .surfaces
                    .get(&(PREVIEW + 6))
                    .and_then(|s| s.scene.hit(self.pointer_xy.0, self.pointer_xy.1));
                if matches!(hit, Some(Action::SoundVolume(_))) {
                    if let Some(output) = self
                        .model
                        .snapshot()
                        .live_audio
                        .as_ref()
                        .and_then(|audio| audio.selected())
                    {
                        self.dispatch(Action::SoundVolume(
                            (output.volume as i32 - steps * 5).clamp(0, 100) as u8,
                        ));
                    }
                } else {
                    self.dispatch(Action::SoundScroll(steps as isize));
                }
            }
            return;
        }
        if self.model.snapshot().live_tray.is_some()
            && let Some(id) = self.focus
        {
            let action = self
                .surfaces
                .get(&id)
                .and_then(|s| s.scene.hit(self.pointer_xy.0, self.pointer_xy.1));
            if matches!(
                action,
                Some(Action::TrayActivate(_) | Action::TrayBarItem(_) | Action::TrayDedicated(_))
            ) || id == PREVIEW + 6
            {
                self.wheel += value;
                let steps = (self.wheel / 10.).trunc() as i32;
                if steps != 0 {
                    self.wheel -= f64::from(steps) * 10.;
                    if let Some(
                        Action::TrayActivate(item)
                        | Action::TrayBarItem(item)
                        | Action::TrayDedicated(item),
                    ) = action
                    {
                        self.dispatch(Action::TrayScroll(item, steps.saturating_mul(-120)));
                    } else {
                        self.dispatch(Action::TrayPage(steps.signum() as isize));
                    }
                }
                return;
            }
        }
        if self.focus == Some(0)
            && let Some(e) = self.editor.as_mut()
            && e.in_menu()
        {
            self.wheel += value;
            let steps = (self.wheel / 10.).trunc();
            self.wheel -= steps * 10.;
            e.scroll_menu(steps as isize);
            if let Some(s) = self.surfaces.get_mut(&0) {
                s.frames.dirty = true;
            }
            return;
        }
        if self.focus == Some(0) && self.model.snapshot().page == 1 {
            self.wheel += value;
            let steps = (self.wheel / 10.).trunc();
            if steps != 0. {
                self.wheel -= steps * 10.;
                self.dispatch(Action::ScrollSamples(steps as isize));
            }
            return;
        }
        if self.focus == Some(WINDOWS) {
            self.wheel += value;
            let steps = (self.wheel / 10.).trunc();
            self.wheel -= steps * 10.;
            let rows = self.rows();
            if let Some(model) = &mut self.window_model {
                model.scroll(steps as isize, rows);
                if let Some(surface) = self.surfaces.get_mut(&WINDOWS) {
                    surface.hover = None;
                    surface.pressed = None;
                    surface.frames.dirty = true;
                }
            }
            return;
        }
        let Some(id @ (PREVIEW | WALL)) = self.focus else {
            return;
        };
        if !self.model.snapshot().open[(id - PREVIEW) as usize] {
            return;
        }
        self.wheel += value;
        let steps = (self.wheel / 10.).trunc();
        if steps != 0. {
            self.wheel -= steps * 10.;
            self.suppress_pointer(id);
            if id == WALL {
                let (cols, rows) = self.grid();
                self.model.scroll_grid(steps as isize, cols, rows);
            } else {
                self.model.scroll(steps as isize, self.rows());
            }
        }
    }
    pub(super) fn motion(&mut self, x: f64, y: f64, moved: bool) {
        let moved = moved && (x as f32, y as f32) != self.pointer_xy;
        self.pointer_xy = (x as f32, y as f32);
        if self.focus == Some(0)
            && let Some(player) = self.music_player.as_mut()
            && let Some(surface) = self.surfaces.get_mut(&0)
            && player.drag_scrollbar(
                surface.ui_scale.base(y as f32),
                surface.ui_scale.base(surface.width as f32),
                surface.ui_scale.base(surface.height as f32),
            )
        {
            surface.frames.dirty = true;
            return;
        }
        if let Some(id) = self.focus
            && Self::suppressed(self.suppress_hover, id)
        {
            if !moved {
                return;
            }
            self.suppress_hover[(id - PREVIEW) as usize] = false;
        }
        if let Some(s) = self.focus.and_then(|id| self.surfaces.get_mut(&id)) {
            if !moved && s.nav.is_some() {
                return;
            }
            let next = s.scene.hit(x as f32, y as f32);
            if self.debug.input && next != s.hover {
                eprintln!("pointer {x:.1},{y:.1} target={next:?}");
            }
            let previous = self.model.snapshot().selected[1];
            let old_command = self.model.snapshot().highlighted;
            if moved {
                s.frames.dirty |= s.nav.take().is_some();
                if self.focus == Some(WINDOWS)
                    && let Some(model) = &mut self.window_model
                {
                    model.point_at(next);
                } else {
                    self.model.point_at(next);
                }
            }
            s.frames.dirty |= old_command != self.model.snapshot().highlighted
                || next != s.hover
                || (moved && matches!(next, Some(Action::Choose(1, id)) if id != previous));
            s.hover = next;
            // A pressed music-volume slider keeps its target when the pointer
            // leaves the track. Only the horizontal coordinate sets the gain.
            if let Some(
                pressed @ (Action::MediaVolume(_) | Action::Music(crate::music::Action::Volume(_))),
            ) = s.pressed
            {
                let volume = s.scene.sliders.iter().find_map(|(_, track, max, action)| {
                    let same_slider = matches!(
                        (pressed, action(0)),
                        (Action::MediaVolume(_), Action::MediaVolume(_))
                            | (
                                Action::Music(crate::music::Action::Volume(_)),
                                Action::Music(crate::music::Action::Volume(_))
                            )
                    );
                    same_slider.then(|| {
                        let fraction = ((x as f32 - track.0) / track.2 - 0.025) / 0.95;
                        action((fraction.clamp(0., 1.) * f32::from(*max)).round() as u8)
                    })
                });
                if let Some(volume) = volume
                    && volume != pressed
                {
                    s.pressed = Some(volume);
                    s.frames.dirty = true;
                    self.dispatch(volume);
                }
                return;
            }
            if let (
                Some(Action::Theme(editor::Control::Channel(i, _))),
                Some(Action::Theme(editor::Control::Channel(j, _))),
            ) = (s.pressed, next)
                && i == j
                && s.pressed != next
            {
                s.pressed = next;
                if let Some(a) = next {
                    self.dispatch(a)
                }
                return;
            }
            if matches!(
                (s.pressed, next),
                (Some(Action::Level(_)), Some(Action::Level(_)))
                    | (Some(Action::Seek(_)), Some(Action::Seek(_)))
                    | (Some(Action::SoundVolume(_)), Some(Action::SoundVolume(_)))
                    | (
                        Some(Action::Music(crate::music::Action::Seek(_))),
                        Some(Action::Music(crate::music::Action::Seek(_)))
                    )
            ) && s.pressed != next
            {
                s.pressed = next;
                if let Some(a) = next
                    && !(self.media_feed.is_some() && matches!(a, Action::Seek(_)))
                    && !matches!(
                        a,
                        Action::SoundVolume(_) | Action::Music(crate::music::Action::Seek(_))
                    )
                {
                    self.dispatch(a);
                }
            }
        }
    }
    pub(super) fn leave(&mut self) {
        self.wheel = 0.;
        if let Some(player) = &mut self.music_player {
            player.end_scrollbar_drag();
        }
        if let Some(s) = self.focus.take().and_then(|id| self.surfaces.get_mut(&id)) {
            s.hover = None;
            s.pressed = None;
            s.frames.dirty = true
        }
    }
}
