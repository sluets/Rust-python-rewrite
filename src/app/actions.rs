//! Typed action dispatch, popup ownership and invalidation.
use super::*;

impl App {
    pub(super) fn bar_click(&mut self, button: Action, right: bool) {
        if button == Action::Volume && self.model.snapshot().live_audio.is_some() {
            if right {
                self.dispatch(Action::SoundMixer);
            } else {
                self.open_sound();
            }
            return;
        }
        if let Action::TrayDedicated(id) | Action::TrayBarItem(id) = button {
            self.open_tray_menu(id);
            return;
        }
        if button == Action::Toggle(6)
            && (self.model.snapshot().tray_direct.is_some() || self.model.snapshot().sound_open)
        {
            self.close_preview(PREVIEW + 6);
        }
        let Some(action) = bar_menu::click(button, right, self.config.bar.left_click_menus) else {
            return;
        };
        if self.timer_control.is_some() && matches!(action, Action::Power | Action::Toggle(9)) {
            self.open_bar_utility(if action == Action::Power { 3 } else { 9 });
            return;
        }
        if let Action::LiveWorkspace(id) = action {
            if let Some(output) = self.focus.and_then(|id| self.globals.output_names.get(&id))
                && let Some(feed) = &mut self.workspace_feed
            {
                feed.focus(output, id);
            }
            return;
        }
        if let Action::Toggle(index @ 4..=6) = action
            && self.config.views[index].0.position == Position::Bar
            && let Some(output) = self.focus
            && let Some(bar) = self.surfaces.get(&output)
            && let Some(anchor) =
                bar_menu::Anchor::read(output, index, &bar.scene, bar.width, bar.height)
        {
            // An existing layer cannot be moved between outputs. Recreate it there.
            if self.model.snapshot().open[index]
                && self.menu_anchors[index].is_none_or(|old| old.output != output)
            {
                self.close_preview(PREVIEW + index as u32);
            }
            if !self.model.snapshot().open[index] {
                self.menu_anchors[index] = Some(anchor);
                if self.debug.input {
                    eprintln!(
                        "{} output={output} {:?}",
                        FILES[index],
                        anchor.placement(&self.config.bar, &self.config.views[index].0)
                    );
                }
            }
        }
        self.dispatch(action);
    }
    fn open_sound(&mut self) {
        let anchor = if self.config.views[6].0.position == Position::Bar {
            let Some(output) = self.focus else {
                return;
            };
            let Some(bar) = self.surfaces.get(&output) else {
                return;
            };
            let Some(anchor) =
                bar_menu::Anchor::read_sound(output, &bar.scene, bar.width, bar.height)
            else {
                return;
            };
            Some(anchor)
        } else {
            None
        };
        let toggle = self.model.snapshot().sound_open
            && self.model.snapshot().open[6]
            && self.menu_anchors[6].map(|a| a.output) == anchor.map(|a| a.output);
        if self.model.snapshot().open[6] {
            self.close_preview(PREVIEW + 6);
        }
        if toggle {
            return;
        }
        self.menu_anchors[6] = anchor;
        self.model.open_sound();
        self.dispatch(Action::Toggle(6));
    }
    fn open_tray_menu(&mut self, id: u64) {
        let anchor = if self.config.views[6].0.position == Position::Bar {
            let Some(output) = self.focus else {
                return;
            };
            let Some(bar) = self.surfaces.get(&output) else {
                return;
            };
            let Some(anchor) =
                bar_menu::Anchor::read_tray_item(output, id, &bar.scene, bar.width, bar.height)
            else {
                return;
            };
            Some(anchor)
        } else {
            None
        };
        let open = self.model.snapshot().open[6];
        let same_output =
            self.menu_anchors[6].map(|anchor| anchor.output) == anchor.map(|anchor| anchor.output);
        if open
            && same_output
            && self
                .model
                .snapshot()
                .tray_direct
                .is_some_and(|(item, _)| item == id)
        {
            self.close_preview(PREVIEW + 6);
            return;
        }
        if open && (!same_output || self.model.snapshot().sound_open) {
            self.close_preview(PREVIEW + 6);
        }
        self.menu_anchors[6] = anchor;
        let request = self.model.open_tray_item(id);
        if !self.model.snapshot().open[6] {
            self.dispatch(Action::Toggle(6));
        }
        if let Some(surface) = self.surfaces.get_mut(&(PREVIEW + 6)) {
            surface.pressed = None;
            surface.hover = None;
            surface.nav = None;
            surface.frames.dirty = true;
            if let Some(anchor) = anchor
                && let Role::Overlay(layer) = &surface.role
            {
                let layout = &self.config.views[6].0;
                overlay_geometry(
                    layer,
                    layout,
                    Some(anchor.placement(&self.config.bar, layout)),
                );
                surface.requested_tray_height = None;
                surface.wl.commit();
            }
        }
        if let Some(feed) = &self.tray_feed {
            feed.request(crate::tray::Intent::DirectContext(id, request));
        }
    }
    pub(super) fn close_output_menus(&mut self, output: Id) {
        for index in 4..=6 {
            if self.menu_anchors[index].is_some_and(|a| a.output == output) {
                self.close_preview(PREVIEW + index as u32);
            }
        }
    }
    pub(super) fn close_preview(&mut self, id: Id) {
        if id == WINDOWS {
            self.close_switcher = true;
            return;
        }
        self.dispatch(Action::Close((id - PREVIEW) as usize));
        self.surfaces.remove(&id);
        if self.focus == Some(id) {
            self.focus = None
        }
    }
    pub(super) fn dispatch(&mut self, action: Action) {
        if self.host.is_some() && action == Action::Close(0) {
            self.close_launcher = true;
            return;
        }
        if let Some(player) = self.music_player.as_mut() {
            if let Action::Music(action) = action {
                let height = self
                    .surfaces
                    .get(&0)
                    .map_or(crate::music::HEIGHT as f32, |surface| {
                        surface.ui_scale.base(surface.height as f32)
                    });
                player.click(action, height);
                if let Some(surface) = self.surfaces.get_mut(&0) {
                    surface.frames.dirty = true;
                }
            }
            return;
        }
        if let Action::LivePower(choice) = action {
            if let Some(feed) = &self.power_feed
                && self.model.snapshot().open[3]
                && let Some(state) = self.model.power_state()
                && !state.pending
            {
                let delay = self.config.views[3]
                    .0
                    .screen_off_delay_ms
                    .unwrap_or(crate::power::DEFAULT_SCREEN_OFF_DELAY_MS);
                state.pending = feed.request(choice, delay);
                state.status = if state.pending {
                    format!("{}…", choice.label())
                } else {
                    "Power action unavailable".into()
                };
                if let Some(surface) = self.surfaces.get_mut(&(PREVIEW + 3)) {
                    surface.pressed = None;
                    surface.nav = None;
                    surface.frames.dirty = true;
                }
            }
            return;
        }
        if let Some(picker) = &self.wallpaper_picker
            && matches!(
                action,
                Action::WallpaperOutput(_) | Action::Choose(1, _) | Action::WallpaperApply(_)
            )
        {
            match action {
                Action::WallpaperOutput(index) => {
                    if let Some(state) = self.model.wallpaper_state()
                        && !state.pending
                    {
                        state.target = if index == 0 {
                            None
                        } else {
                            let Some(name) = state.outputs.get(index - 1) else {
                                return;
                            };
                            Some(name.clone())
                        };
                        state.status = String::new();
                    }
                }
                Action::Choose(1, index) | Action::WallpaperApply(index) => {
                    self.model.point_at(Some(Action::Choose(1, index)));
                    if let Some(state) = self.model.wallpaper_state()
                        && !state.pending
                    {
                        if state
                            .target
                            .as_ref()
                            .is_some_and(|name| !state.outputs.contains(name))
                        {
                            state.status = "Selected output disconnected".into();
                        } else if picker.request(
                            index,
                            state.target.clone(),
                            matches!(action, Action::WallpaperApply(_)),
                            self.config.views[1].0.awww.clone().unwrap_or_default(),
                        ) {
                            state.status.clear();
                            state.pending = true;
                        } else {
                            state.status = "No wallpaper selected".into();
                        }
                    }
                }
                _ => unreachable!("filtered wallpaper action"),
            }
            if let Some(surface) = self.surfaces.get_mut(&WALL) {
                surface.frames.dirty = true;
            }
            return;
        }
        if action == Action::SoundMixer {
            if self.model.snapshot().sound_open {
                self.close_preview(PREVIEW + 6);
            }
            crate::desktop::launch_bar_utility(Action::Volume);
            return;
        }
        if let Action::SoundScroll(delta) = action {
            let layout = &self.config.views[6].0;
            let height = self
                .surfaces
                .get(&(PREVIEW + 6))
                .map_or(self.tray_popup_height(&self.config), |s| {
                    s.height.max(1) as u32
                });
            let head = if layout.title || layout.show_close {
                46
            } else {
                0
            };
            self.model.scroll_sound(
                delta,
                crate::audio::output_capacity(
                    (layout.scale.base(height as f32) as u32)
                        .saturating_sub(2 * layout.padding + head),
                ),
            );
            if let Some(surface) = self.surfaces.get_mut(&(PREVIEW + 6)) {
                surface.frames.dirty = true;
            }
            return;
        }
        if matches!(
            action,
            Action::SoundVolume(_) | Action::SoundMute | Action::SoundSelect(_)
        ) {
            if let Some(feed) = &self.audio_feed {
                use crate::audio::Intent;
                let selected = self
                    .model
                    .snapshot()
                    .live_audio
                    .as_ref()
                    .and_then(|audio| audio.selected());
                let intent = match action {
                    Action::SoundSelect(index) => Some(Intent::Select(index)),
                    Action::SoundVolume(value) => {
                        selected.map(|out| Intent::Volume(out.index, value))
                    }
                    Action::SoundMute => selected.map(|out| Intent::Mute(out.index, !out.muted)),
                    _ => None,
                };
                if let Some(intent) = intent {
                    feed.request(intent);
                }
            }
            return;
        }
        if action == Action::TrayMenuClose && self.model.snapshot().tray_direct.is_some() {
            self.close_preview(PREVIEW + 6);
            return;
        }
        if let Action::TrayPage(delta) = action {
            let capacity = self.tray_menu_capacity();
            self.model
                .page_tray(delta, &self.config.bar.modules, capacity);
            if let Some(surface) = self.surfaces.get_mut(&(PREVIEW + 6)) {
                surface.frames.dirty = true;
            }
            return;
        }
        if let Some(feed) = &self.tray_feed {
            use crate::tray::Intent;
            let intent = match action {
                Action::TrayActivate(id) => Some(Intent::Activate(id)),
                Action::TrayContext(id) => Some(Intent::Context(id)),
                Action::TraySecondary(id) => Some(Intent::Secondary(id)),
                Action::TrayScroll(id, delta) => Some(Intent::Scroll(id, delta)),
                Action::TrayMenuRow(generation, id) => Some(Intent::MenuRow(generation, id)),
                Action::TrayMenuBack(generation) => Some(Intent::MenuBack(generation)),
                Action::TrayMenuClose => Some(Intent::MenuClose),
                _ => None,
            };
            if let Some(intent) = intent {
                feed.request(intent);
                return;
            }
            if matches!(action, Action::Close(6))
                || action == Action::Toggle(6) && self.model.snapshot().open[6]
            {
                feed.request(Intent::MenuClose);
            }
        }
        if let Some(feed) = &self.notification_feed {
            use crate::notifications::Intent;
            let intent = match action {
                Action::NotificationDismiss(generation) => Some(Intent::Dismiss(generation)),
                Action::NotificationInvoke(generation, index) => {
                    Some(Intent::Invoke(generation, index))
                }
                Action::Close(2) => self
                    .model
                    .snapshot()
                    .live_notification
                    .as_ref()
                    .map(|notice| Intent::Dismiss(notice.generation)),
                _ => None,
            };
            if let Some(intent) = intent {
                feed.request(intent);
                return;
            }
        }
        if self.workspace_feed.is_some() && crate::desktop::launch_bar_utility(action) {
            return;
        }
        if let Some(feed) = &self.media_feed
            && matches!(
                action,
                Action::Media
                    | Action::Track(_)
                    | Action::Seek(_)
                    | Action::MediaVolume(_)
                    | Action::MediaQuit
            )
        {
            if let Some(reading) = &self.model.snapshot().live_media {
                let queued = feed.request(reading, action);
                if action == Action::MediaQuit && reading.can_quit {
                    self.close_preview(PREVIEW + 5);
                } else if let Action::Seek(value) = action
                    && queued
                {
                    self.model.preview_seek(value);
                    if let Some(surface) = self.surfaces.get_mut(&(PREVIEW + 5)) {
                        surface.frames.dirty = true;
                    }
                }
            }
            return;
        }
        if let Some(launcher) = &mut self.desktop_launcher {
            if self.quit {
                return;
            }
            use crate::desktop::PreferenceAction;
            let preference = match action {
                Action::Choose(0, index) => {
                    let selected =
                        launcher.select(index, &self.model.snapshot().search.editor.text);
                    if self.host.is_some() {
                        self.close_launcher |= selected;
                    } else {
                        self.quit |= selected;
                    }
                    return;
                }
                Action::MoveWindow(index) => {
                    let selected =
                        launcher.select_move(index, &self.model.snapshot().search.editor.text);
                    if self.host.is_some() {
                        self.close_launcher |= selected;
                    } else {
                        self.quit |= selected;
                    }
                    return;
                }
                Action::FavoriteApp(index) => Some(PreferenceAction::Favorite(index)),
                Action::HideApp(index) => Some(PreferenceAction::Hide(index)),
                Action::ToggleHiddenApps => Some(PreferenceAction::ToggleHidden),
                _ => None,
            };
            if let Some(preference) = preference {
                if let Some(update) = launcher.change(preference) {
                    self.model.refresh_installed_apps(update, self.rows());
                    if let Some(surface) = self.surfaces.get_mut(&PREVIEW) {
                        surface.pressed = None;
                        surface.hover = None;
                        surface.nav = None;
                        surface.frames.dirty = true;
                    }
                }
                return;
            }
        }
        if self.host.is_none()
            && let Some(switcher) = &mut self.window_switcher
        {
            match action {
                Action::Choose(0, index) => {
                    self.quit |= switcher.select_focus(index);
                    return;
                }
                Action::MoveWindow(index) => {
                    self.quit |= switcher.select_move(self.model.windows_to_move(index));
                    return;
                }
                _ => (),
            }
        }
        if let Action::Theme(control) = action
            && let Some(editor) = self.editor.as_mut()
        {
            if editor.click(control) {
                self.close_editor();
            } else if let Some(s) = self.surfaces.get_mut(&0) {
                s.frames.dirty = true;
            }
            return;
        }
        if matches!(action, Action::Menu(None) | Action::Command(_))
            && let Some(icon) = self.model.snapshot().menu
            && self.keyboard_focus == Some(PREVIEW + 6)
            && let Some(s) = self.surfaces.get_mut(&(PREVIEW + 6))
        {
            s.nav = Some(Action::Menu(Some(icon)));
        }
        if self.debug.input {
            eprintln!(
                "input action={action:?} focus={:?}",
                self.focus.map(surface_name)
            );
        }
        // Avoid repainting the bar, lab and notification on each stopwatch tick.
        let before = self.model.snapshot();
        let old_timer = before.timer.bar_state();
        let old_notice = before.timer_notice.clone();
        let old_notice_revision = before.timer_notice_revision;
        self.model.activate_timed(
            action,
            self.config.views[10].1.animation_ms,
            self.config.views[7].1.animation_ms,
        );
        if let Some(control) = &self.timer_control
            && self.model.snapshot().timer_notice_revision != old_notice_revision
            && let Some(notice) = self.model.take_timer_notice()
            && let Err(error) =
                control.notify(self.model.snapshot().timer_notice_revision, notice.clone())
        {
            eprintln!("Could not start timer notification delivery: {error}");
            self.model.show_timer_notice(notice);
        }
        if self.standalone == Some(0) && !self.model.snapshot().open[0] {
            self.standalone = (8..10).find(|i| self.model.snapshot().open[*i]).or(Some(0));
        }
        if self
            .standalone
            .is_some_and(|i| !self.model.snapshot().open[i])
        {
            self.quit = true;
        }
        for i in 0..2 {
            if !self.model.snapshot().open[i] {
                self.suppress_hover[i] = false;
            }
        }
        if let Some(id) = self.keyboard_focus
            && id >= PREVIEW
            && !self.model.snapshot().open[(id - PREVIEW) as usize]
        {
            self.set_keyboard_focus(None);
        }
        let now = self.model.snapshot();
        for index in 4..=6 {
            if !now.open[index] {
                self.menu_anchors[index] = None;
            }
        }
        if action == Action::Toggle(5)
            && now.open[5]
            && let Some(feed) = &self.media_feed
        {
            feed.refresh_position();
        }
        let timer_changed = old_timer != now.timer.bar_state();
        let notice_changed = old_notice != now.timer_notice;
        for (&id, s) in &mut self.surfaces {
            let kind = surface_kind(id);
            s.frames.dirty |= kind.affected_by(action)
                || (timer_changed && kind == SurfaceKind::Bar)
                || (notice_changed && matches!(kind, SurfaceKind::Lab | SurfaceKind::Preview(2)));
        }
    }
}
