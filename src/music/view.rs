//! Compact searchable music library and playback controls.
use super::*;
use crate::{
    config::{Color, Theme},
    layout::Rect,
    state::Action as UiAction,
    widgets::{Paint, Pointer, Scene},
};

const ROW: f32 = 26.;
const TOP: f32 = 43.;
const FOOT: f32 = 82.;
const MENU_ROW: f32 = 30.;
pub(super) fn capacity(height: f32) -> usize {
    (((height - TOP - FOOT - 8.) / ROW).floor() as usize).max(1)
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
    fn icon(&mut self, bounds: Rect, glyph: &str, action: Action, selected: bool, enabled: bool) {
        let button = self.scene.control(
            bounds,
            UiAction::Music(action),
            self.pointer,
            selected,
            enabled,
        );
        if button.hot {
            self.scene
                .shape(bounds, self.theme.background, self.theme.background, 5.);
        }
        let color = if selected {
            self.theme.accent
        } else if enabled {
            self.theme.foreground
        } else {
            let mut color = self.theme.secondary;
            color[3] *= 0.5;
            color
        };
        self.icon_glyph(bounds, glyph, color);
    }

    fn icon_glyph(&mut self, bounds: Rect, glyph: &str, color: Color) {
        self.scene.paint.push(Paint::StyledLabel(
            bounds,
            glyph.into(),
            self.size * 1.25,
            color,
            "JetBrainsMono Nerd Font".into(),
            false,
        ));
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
        let field = Rect(10., 8., (w - 245.).max(1.), 29.);
        d.entry(
            field,
            &self.search,
            "Search music",
            focused && self.context.is_none(),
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
            Rect(w - 232., 8., 142., 29.),
            &indicator,
            d.size * 0.75,
            theme.secondary,
        );
        d.button(
            Rect(w - 88., 8., 78., 29.),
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
                Row::Track { path } => {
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
                    let Some(track) = self.track(path) else {
                        continue;
                    };
                    let color = theme.foreground;
                    let artist = if self.resident()
                        && self
                            .saved
                            .queue_cursor
                            .and_then(|i| self.saved.queue.get(i))
                            == Some(path)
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
        // Flat icon controls occupy the left group. The remaining width
        // belongs to track metadata and the timeline.
        let available = self
            .selected_track()
            .is_some_and(|path| self.track(path).is_some())
            || !self.saved.queue.is_empty();
        let playing = self.playing();
        let paused = self.playback_state.status == playback::Status::Paused;
        for (index, (glyph, action, selected, enabled)) in [
            ("\u{f040a}", Action::Play, playing, available && !playing),
            ("\u{f03e4}", Action::Pause, paused, playing),
            ("\u{f04db}", Action::Stop, false, self.resident()),
            (
                "\u{f045f}",
                Action::Previous,
                false,
                self.playback_state.previous,
            ),
            ("\u{f0211}", Action::Next, false, self.playback_state.next),
        ]
        .into_iter()
        .enumerate()
        {
            d.icon(
                Rect(18. + index as f32 * 44., bottom + 3., 40., 32.),
                glyph,
                action,
                selected,
                enabled,
            );
        }
        d.icon(
            Rect(18., bottom + 37., 40., 32.),
            "\u{f0458}",
            Action::Repeat,
            self.saved.repeat,
            true,
        );
        d.icon(
            Rect(62., bottom + 37., 40., 32.),
            "\u{f049d}",
            Action::Shuffle,
            self.saved.shuffle,
            true,
        );
        let volume = match pointer.pressed {
            Some(UiAction::Music(Action::Volume(value))) => u16::from(value),
            _ => (self.playback_state.volume * 100.).round().clamp(0., 200.) as u16,
        };
        let speaker = match volume {
            0 => "\u{f075f}",
            1..=33 => "\u{f057f}",
            34..=66 => "\u{f0580}",
            _ => "\u{f057e}",
        };
        d.icon_glyph(
            Rect(106., bottom + 37., 36., 32.),
            speaker,
            theme.foreground,
        );
        let volume_track = Rect(146., bottom + 37., 102., 32.);
        let bar_y = volume_track.1 + volume_track.3 / 2.;
        let fraction = f32::from(volume.min(100)) / 100.;
        let thumb_x = volume_track.0 + volume_track.2 * (0.025 + 0.95 * fraction);
        d.scene.shape(
            Rect(volume_track.0, bar_y - 2., volume_track.2, 4.),
            theme.background,
            theme.background,
            2.,
        );
        d.scene.shape(
            Rect(volume_track.0, bar_y - 2., thumb_x - volume_track.0, 4.),
            theme.accent,
            theme.accent,
            2.,
        );
        d.scene.shape(
            Rect(thumb_x - 5., bar_y - 5., 10., 10.),
            theme.foreground,
            theme.foreground,
            5.,
        );
        d.scene
            .sliders
            .push((volume_track, volume_track, 100, |value| {
                UiAction::Music(Action::Volume(value))
            }));

        let timeline = Rect(272., bottom + 37., (w - 344.).max(1.), 32.);
        let progress = Rect(
            timeline.0 + timeline.2 * 0.025,
            bar_y - 2.,
            timeline.2 * 0.95,
            4.,
        );
        let footer_text = if self.title.text().is_empty() {
            &self.status
        } else {
            self.title.text()
        };
        if !footer_text.is_empty() {
            d.text(
                Rect(progress.0, bottom + 3., (w - progress.0 - 18.).max(1.), 32.),
                footer_text,
                d.size * 0.82,
                theme.foreground,
            );
        }
        let mut position = self
            .seek_preview
            .map(|preview| preview.target)
            .unwrap_or_else(|| self.playback_state.position_at(Instant::now()));
        d.scene
            .shape(progress, theme.background, theme.background, 2.);
        if let Some(length) = self
            .playback_state
            .track
            .as_ref()
            .and_then(|track| track.length)
            .filter(|length| *length > 0)
        {
            if let Some(UiAction::Music(Action::Seek(value))) = pointer.pressed {
                position = length.saturating_mul(u64::from(value)) / 100;
            }
            let fraction = (position as f32 / length as f32).clamp(0., 1.);
            d.scene.shape(
                Rect(progress.0, progress.1, progress.2 * fraction, progress.3),
                theme.accent,
                theme.accent,
                2.,
            );
            if self.playback_state.status != playback::Status::Stopped {
                d.scene.sliders.push((timeline, timeline, 100, |value| {
                    UiAction::Music(Action::Seek(value))
                }));
            }
        }
        d.center(
            Rect(w - 68., bottom + 37., 50., 32.),
            &crate::media::format_time(position),
            d.size * 0.76,
            theme.foreground,
        );
        if let Some(menu) = &self.context {
            let height = MENU_ROW + 8.;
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
            d.menu_item(
                Rect(mx + 4., my + 4., mw - 8., MENU_ROW),
                "Play from here",
                Action::PlaySelection,
                true,
            );
        }
        d.scene
    }
}
