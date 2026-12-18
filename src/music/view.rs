//! Compact music library and playlist tabs with track context menus.
use super::*;
use crate::{
    config::{Color, Theme},
    layout::Rect,
    state::Action as UiAction,
    widgets::{Paint, Pointer, Scene},
};

const ROW: f32 = 26.;
const TOP: f32 = 78.;
const FOOT: f32 = 48.;
pub(super) const TAB_HEIGHT: f32 = 40.;
const TAB_WIDTH: f32 = 128.;
const MENU_ROW: f32 = 30.;
pub(super) fn capacity(height: f32) -> usize {
    (((height - TOP - FOOT - 8.) / ROW).floor() as usize).max(1)
}
pub(super) fn tab_capacity(width: f32) -> usize {
    (((width - 308.) / TAB_WIDTH).floor() as usize).max(1)
}
pub(super) fn menu_capacity(height: f32) -> usize {
    (((height - 20.) / MENU_ROW).floor() as usize).clamp(1, 12)
}

pub(super) struct Scrollbar {
    pub track: Rect,
    pub thumb: Rect,
    maximum: usize,
}
impl Scrollbar {
    pub fn row_at(&self, y: f32, grab: f32) -> usize {
        let travel = (self.track.3 - self.thumb.3).max(1.);
        let fraction = ((y - self.track.1 - grab) / travel).clamp(0., 1.);
        (fraction * self.maximum as f32).round() as usize
    }
}
pub(super) fn scrollbar(
    width: f32,
    height: f32,
    row_count: usize,
    first: usize,
) -> Option<Scrollbar> {
    let visible = capacity(height);
    let maximum = row_count.saturating_sub(visible);
    if maximum == 0 {
        return None;
    }
    let track = Rect(width - 18., TOP, 8., (height - TOP - FOOT - 8.).max(1.));
    let thumb_height = (track.3 * visible as f32 / row_count as f32)
        .max(22.)
        .min(track.3);
    let offset = (track.3 - thumb_height) * first.min(maximum) as f32 / maximum as f32;
    Some(Scrollbar {
        track,
        thumb: Rect(track.0, track.1 + offset, track.2, thumb_height),
        maximum,
    })
}

struct Draw<'a> {
    scene: Scene,
    theme: &'a Theme,
    pointer: Pointer,
    size: f32,
}
impl Draw<'_> {
    fn text(&mut self, bounds: Rect, text: &str, size: f32, color: Color) {
        self.scene
            .paint
            .push(Paint::LeftLabel(bounds, text.into(), size, color));
    }
    fn center(&mut self, bounds: Rect, text: &str, size: f32, color: Color) {
        self.scene
            .paint
            .push(Paint::Flow(bounds, text.into(), size, color, false));
    }
    fn button(&mut self, bounds: Rect, text: &str, action: Action, selected: bool, enabled: bool) {
        let button = self.scene.control(
            bounds,
            UiAction::Music(action),
            self.pointer,
            selected,
            enabled,
        );
        let fill = if selected || button.hot {
            self.theme.panel
        } else {
            self.theme.background
        };
        button.panel(&mut self.scene, self.theme, [fill, fill], 6., 1.);
        self.center(
            bounds,
            text,
            self.size * 0.82,
            if enabled {
                self.theme.foreground
            } else {
                self.theme.secondary
            },
        );
    }
    fn entry(&mut self, bounds: Rect, editor: &Editor, placeholder: &str, focused: bool) {
        self.scene
            .shape(bounds, self.theme.panel, self.theme.panel, 6.);
        if editor.text.is_empty() {
            self.text(
                Rect(bounds.0 + 10., bounds.1, bounds.2 - 20., bounds.3),
                placeholder,
                self.size * 0.84,
                self.theme.secondary,
            );
        }
        self.scene.paint.push(Paint::Input(
            Rect(bounds.0 + 10., bounds.1, bounds.2 - 20., bounds.3),
            editor.text.clone(),
            editor.caret,
            self.size * 0.84,
            self.theme.foreground,
            if focused { self.theme.accent } else { [0.; 4] },
            focused && editor.all,
        ));
    }
}

impl Draw<'_> {
    fn menu_item(&mut self, r: Rect, text: &str, action: Action, enabled: bool) {
        let button = self
            .scene
            .control(r, UiAction::Music(action), self.pointer, false, enabled);
        if button.hot {
            button.panel(&mut self.scene, self.theme, [self.theme.panel; 2], 5., 1.);
        }
        self.text(
            Rect(r.0 + 10., r.1, r.2 - 20., r.3),
            text,
            self.size * 0.82,
            if enabled {
                self.theme.foreground
            } else {
                self.theme.secondary
            },
        );
    }
}
impl Player {
    pub fn scene(&self, w: f32, h: f32, theme: &Theme, pointer: Pointer, focused: bool) -> Scene {
        let mut d = Draw {
            scene: Scene::frame(w, h, theme),
            theme,
            pointer,
            size: (theme.size as f32).clamp(14., 22.),
        };
        let bottom = h - FOOT;
        d.button(
            Rect(10., 8., 88., 28.),
            "Library",
            Action::Mode(Mode::Library),
            self.mode == Mode::Library,
            true,
        );
        d.button(
            Rect(104., 8., 100., 28.),
            &format!("Queue · {}", self.saved.queue.len()),
            Action::Mode(Mode::Queue),
            self.mode == Mode::Queue,
            true,
        );
        let tabs = tab_capacity(w);
        let first = self
            .playlist_first
            .min(self.saved.playlists.len().saturating_sub(tabs));
        for (i, list) in self
            .saved
            .playlists
            .iter()
            .skip(first)
            .take(tabs)
            .enumerate()
        {
            d.button(
                Rect(210. + i as f32 * TAB_WIDTH, 8., TAB_WIDTH - 6., 28.),
                &list.name,
                Action::Mode(Mode::Playlist(list.id)),
                self.mode == Mode::Playlist(list.id),
                true,
            );
        }
        if self.saved.playlists.len() > tabs {
            d.button(
                Rect(w - 103., 8., 25., 28.),
                "‹",
                Action::TabScroll(first.saturating_sub(1)),
                false,
                first > 0,
            );
            d.button(
                Rect(w - 73., 8., 25., 28.),
                "›",
                Action::TabScroll(first + 1),
                false,
                first + tabs < self.saved.playlists.len(),
            );
        }
        d.button(
            Rect(w - 41., 8., 31., 28.),
            "+",
            Action::NewPlaylist,
            false,
            true,
        );
        let field = Rect(10., 43., (w - 245.).max(1.), 29.);
        d.entry(
            field,
            &self.search,
            "Search music",
            focused && self.name.is_none() && self.context.is_none(),
        );
        d.scene.hits.push((field, UiAction::Music(Action::Search)));
        let count = self.rows.iter().filter(|row| row.track().is_some()).count();
        let indicator = if self.importing {
            self.progress.map_or("Scanning…".into(), |(done, total)| {
                format!("Importing {done}/{total}")
            })
        } else {
            format!("{count} tracks")
        };
        d.center(
            Rect(w - 232., 43., 142., 29.),
            &indicator,
            d.size * 0.75,
            theme.secondary,
        );
        d.button(
            Rect(w - 88., 43., 78., 29.),
            if self.importing {
                "Importing"
            } else {
                "Refresh"
            },
            Action::Refresh,
            false,
            !self.importing,
        );
        let rows = capacity(h);
        let first = self.first.min(self.rows.len().saturating_sub(rows));
        let x = 10.;
        let bar = scrollbar(w, h, self.rows.len(), first);
        let cw = w - 20. - if bar.is_some() { 16. } else { 0. };
        let artist_width = (cw * 0.26).min(280.);
        let title_width = (cw - artist_width - 70.).max(1.);
        d.scene
            .begin_clip(Rect(x, TOP, cw, (bottom - TOP - 6.).max(0.)));
        for (index, row) in self.rows.iter().enumerate().skip(first).take(rows) {
            let y = TOP + (index - first) as f32 * ROW;
            let bounds = Rect(x, y, cw, ROW - 1.);
            match row {
                Row::Album { artist, album } => {
                    d.scene.shape(
                        Rect(x + 4., y + 3., cw - 8., 1.),
                        theme.panel,
                        theme.panel,
                        0.,
                    );
                    d.text(
                        Rect(x + 6., y + 4., cw - 12., ROW - 5.),
                        &format!("{artist}  ·  {album}"),
                        d.size * 0.75,
                        theme.secondary,
                    );
                }
                Row::Track { path, position } => {
                    let selected = self.selected == Some(index);
                    let button = d.scene.button(
                        bounds,
                        UiAction::Music(Action::Select(index)),
                        pointer,
                        selected,
                    );
                    if selected || button.hot {
                        button.panel(
                            &mut d.scene,
                            theme,
                            [theme.panel; 2],
                            4.,
                            if selected { 1. } else { 0. },
                        );
                    }
                    let fallback;
                    let track = match self.track(path) {
                        Some(track) => track,
                        None => {
                            fallback = catalog::metadata(path);
                            &fallback
                        }
                    };
                    let available = self.track(path).is_some();
                    let color = if available {
                        theme.foreground
                    } else {
                        theme.secondary
                    };
                    let artist = if self.mode == Mode::Queue
                        && position.is_some()
                        && *position == self.saved.queue_cursor
                    {
                        format!("▸ {}", track.artist)
                    } else {
                        track.artist.clone()
                    };
                    d.text(
                        Rect(x + 6., y, artist_width - 10., ROW - 1.),
                        &artist,
                        d.size * 0.80,
                        theme.accent,
                    );
                    d.text(
                        Rect(x + artist_width, y, title_width - 6., ROW - 1.),
                        &track.title,
                        d.size * 0.80,
                        color,
                    );
                    let duration = track
                        .duration
                        .map(crate::tools::time)
                        .unwrap_or_else(|| "–".into());
                    d.center(
                        Rect(x + cw - 66., y, 60., ROW - 1.),
                        &duration,
                        d.size * 0.72,
                        theme.secondary,
                    );
                }
            }
        }
        if self.rows.is_empty() {
            d.center(
                Rect(x, TOP + 14., cw, 34.),
                if self.importing {
                    "Importing your library…"
                } else {
                    "No tracks"
                },
                d.size * 0.9,
                theme.secondary,
            );
        }
        d.scene.end_clip();
        if let Some(bar) = bar {
            let hovered = pointer.hover == Some(UiAction::Music(Action::Scrollbar))
                || self.scroll_drag.is_some();
            d.scene.shape(bar.track, theme.panel, theme.panel, 4.);
            let color = if hovered {
                theme.accent
            } else {
                theme.secondary
            };
            d.scene.shape(bar.thumb, color, color, 4.);
            d.scene.hits.push((
                Rect(bar.track.0 - 4., bar.track.1, bar.track.2 + 8., bar.track.3),
                UiAction::Music(Action::Scrollbar),
            ));
        }
        d.scene.shape(
            Rect(10., bottom, w - 20., FOOT - 8.),
            theme.panel,
            theme.panel,
            5.,
        );
        if !self.status.is_empty() {
            d.text(
                Rect(20., bottom + 2., (w * 0.34).max(1.), 34.),
                &self.status,
                d.size * 0.71,
                theme.secondary,
            );
        }
        let center = w / 2.;
        for (offset, icon) in [(-70., "‹‹"), (30., "››")] {
            d.center(
                Rect(center + offset, bottom + 1., 40., 36.),
                icon,
                d.size,
                theme.secondary,
            );
        }
        let available = self
            .selected_track()
            .is_some_and(|(path, _)| self.track(path).is_some());
        d.button(
            Rect(center - 20., bottom + 3., 40., 32.),
            "▶︎",
            Action::PlaySelection,
            false,
            available,
        );
        d.button(
            Rect(w - 310., bottom + 3., 90., 32.),
            "Shuffle",
            Action::Shuffle,
            self.saved.shuffle,
            true,
        );
        d.scene.shape(
            Rect(w - 204., bottom + 19., 138., 3.),
            theme.background,
            theme.background,
            1.,
        );
        d.center(
            Rect(w - 60., bottom + 2., 48., 34.),
            "00:00",
            d.size * 0.73,
            theme.secondary,
        );
        if let Some(menu) = &self.context {
            let mut items = Vec::<(String, Action, bool)>::new();
            match menu.kind {
                MenuKind::Track => {
                    let selected = self.selected_track();
                    let available = selected.is_some_and(|(path, _)| self.track(path).is_some());
                    items.push(("Play from here".into(), Action::PlaySelection, available));
                    items.push(("Add to queue".into(), Action::AddQueue, available));
                    items.push(("Add to playlist  ›".into(), Action::AddPlaylist, available));
                    if self.mode != Mode::Library {
                        let pos = selected.and_then(|(_, index)| index);
                        let total = self.active_tracks().map_or(0, <[String]>::len);
                        items.push((
                            "Move up".into(),
                            Action::Move(-1),
                            pos.is_some_and(|index| index > 0),
                        ));
                        items.push((
                            "Move down".into(),
                            Action::Move(1),
                            pos.is_some_and(|index| index + 1 < total),
                        ));
                        items.push(("Remove track".into(), Action::Remove, pos.is_some()));
                    }
                }
                MenuKind::Playlist => {
                    items.push(("Rename playlist".into(), Action::RenamePlaylist, true));
                    items.push(("Delete playlist".into(), Action::DeletePlaylist, true));
                }
                MenuKind::Destinations => {
                    items.extend(
                        self.saved
                            .playlists
                            .iter()
                            .map(|list| (list.name.clone(), Action::Destination(list.id), true)),
                    );
                    items.push(("New playlist…".into(), Action::NewDestination, true));
                }
            }
            let capacity = menu_capacity(h);
            let first = menu.first.min(items.len().saturating_sub(capacity));
            let height = items.len().min(capacity) as f32 * MENU_ROW + 8.;
            let mw = 220f32.min((w - 12.).max(1.));
            let mx = menu.x.clamp(6., (w - mw - 6.).max(6.));
            let my = menu.y.clamp(6., (h - height - 6.).max(6.));
            d.scene
                .hits
                .push((Rect(0., 0., w, h), UiAction::Music(Action::DismissMenu)));
            d.scene.paint.push(Paint::Box(
                Rect(mx, my, mw, height),
                theme.background,
                theme.background,
                6.,
                1.,
                theme.accent,
            ));
            for (index, (label, action, enabled)) in
                items.iter().skip(first).take(capacity).enumerate()
            {
                d.menu_item(
                    Rect(
                        mx + 4.,
                        my + 4. + index as f32 * MENU_ROW,
                        mw - 8.,
                        MENU_ROW,
                    ),
                    label,
                    *action,
                    *enabled,
                );
            }
        }
        if self.name.is_some() || self.confirm_delete {
            let mw = 350f32.min((w - 12.).max(1.));
            let mx = (w - mw) * 0.5;
            let my = (h - 142.) * 0.5;
            d.scene
                .hits
                .push((Rect(0., 0., w, h), UiAction::Music(Action::Cancel)));
            d.scene.paint.push(Paint::Box(
                Rect(mx, my, mw, 142.),
                theme.background,
                theme.background,
                8.,
                1.,
                theme.accent,
            ));
            if let Some(name) = &self.name {
                d.text(
                    Rect(mx + 12., my + 8., mw - 24., 27.),
                    if name.id.is_some() {
                        "Rename playlist"
                    } else {
                        "New playlist"
                    },
                    d.size * 0.85,
                    theme.foreground,
                );
                let field = Rect(mx + 12., my + 40., mw - 24., 33.);
                d.entry(field, &name.editor, "Playlist name", focused);
                d.scene
                    .hits
                    .push((field, UiAction::Music(Action::NameField)));
                d.button(
                    Rect(mx + 12., my + 91., (mw - 30.) / 2., 34.),
                    "Save",
                    Action::CommitName,
                    false,
                    true,
                );
            } else {
                d.text(
                    Rect(mx + 12., my + 20., mw - 24., 44.),
                    "Delete this playlist?",
                    d.size * 0.85,
                    theme.foreground,
                );
                d.button(
                    Rect(mx + 12., my + 91., (mw - 30.) / 2., 34.),
                    "Delete",
                    Action::ConfirmDelete,
                    false,
                    true,
                );
            }
            d.button(
                Rect(mx + mw / 2. + 3., my + 91., (mw - 30.) / 2., 34.),
                "Cancel",
                Action::Cancel,
                false,
                true,
            );
        }
        d.scene
    }
}
