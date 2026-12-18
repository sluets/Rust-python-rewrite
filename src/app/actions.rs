//! Typed action dispatch, popup ownership and invalidation.
use super::*;

impl App {
    pub(super) fn bar_click(&mut self, button: Action, right: bool) {
        let Some(action) = bar_menu::click(button, right, self.config.bar.left_click_menus) else {
            return;
        };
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
    pub(super) fn close_output_menus(&mut self, output: Id) {
        for index in 4..=6 {
            if self.menu_anchors[index].is_some_and(|a| a.output == output) {
                self.close_preview(PREVIEW + index as u32);
            }
        }
    }
    pub(super) fn close_preview(&mut self, id: Id) {
        self.dispatch(Action::Close((id - PREVIEW) as usize));
        self.surfaces.remove(&id);
        if self.focus == Some(id) {
            self.focus = None
        }
    }
    pub(super) fn dispatch(&mut self, action: Action) {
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
            && matches!(action, Action::Media | Action::Track(_) | Action::Seek(_))
        {
            if let Some(reading) = &self.model.snapshot().live_media {
                feed.request(reading, action);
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
                    self.quit |= launcher.select(index, &self.model.snapshot().search.editor.text);
                    return;
                }
                Action::MoveWindow(index) => {
                    self.quit |=
                        launcher.select_move(index, &self.model.snapshot().search.editor.text);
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
        if let Some(switcher) = &mut self.window_switcher {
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
        if let Some(editor) = self.editor.as_mut() {
            if let Action::Theme(control) = action {
                self.quit = editor.click(control);
                if let Some(s) = self.surfaces.get_mut(&0) {
                    s.frames.dirty = true;
                }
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
        self.model.activate_timed(
            action,
            self.config.views[10].1.animation_ms,
            self.config.views[7].1.animation_ms,
        );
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
