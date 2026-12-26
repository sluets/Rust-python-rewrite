use super::*;
use crate::hyprland::workspaces::Label;

// Private-use bar glyphs. Shape and measure with
// the patched font explicitly, independent of the configured text font.
pub(crate) const BAR_ICON_FONT: &str = "JetBrainsMono Nerd Font Propo";
const PLAY_GLYPH: &str = "\u{f040a}";
const PAUSE_GLYPH: &str = "\u{f03e4}";

pub(crate) fn utility_icon(module: Module) -> Option<&'static str> {
    match module {
        Module::Network => Some("\u{f1eb}"),
        Module::Bluetooth => Some("\u{f00af}"),
        Module::Volume => Some(crate::audio::volume_glyph(None)),
        _ => None,
    }
}

enum WorkspaceDisplay<'a> {
    Demo,
    Live(Option<&'a [Label]>),
}
impl View<'_> {
    pub fn bar(&self, w: f32, h: f32, measure: impl FnMut(&str, f32, &str, bool) -> f32) -> Scene {
        self.build_bar(w, h, WorkspaceDisplay::Demo, measure)
    }

    pub fn live_bar(
        &self,
        w: f32,
        h: f32,
        labels: Option<&[Label]>,
        measure: impl FnMut(&str, f32, &str, bool) -> f32,
    ) -> Scene {
        self.build_bar(w, h, WorkspaceDisplay::Live(labels), measure)
    }

    fn build_bar(
        &self,
        w: f32,
        h: f32,
        display: WorkspaceDisplay<'_>,
        mut measure: impl FnMut(&str, f32, &str, bool) -> f32,
    ) -> Scene {
        let t = &self.config.theme;
        let b = &self.config.bar;
        let m = self.model;
        let live = matches!(&display, WorkspaceDisplay::Live(_));
        let media_font = if live {
            b.media_font.as_deref().unwrap_or(&t.font)
        } else {
            &t.font
        };
        let media_size = if live {
            b.media_font_size.unwrap_or(t.size)
        } else {
            t.size
        } as f32;
        let media_override = live && (b.media_font.is_some() || b.media_font_size.is_some());
        let mut s = Scene::frame(w, h, t);
        let media_hidden = live
            && m.live_media
                .as_ref()
                .is_none_or(|reading| reading.owner.is_empty() || reading.stopped);
        let media = if media_hidden {
            [String::new(), String::new()]
        } else if m.live_media.is_some() {
            [m.live_title.text().into(), m.live_title.text().into()]
        } else if m.empty {
            ["No media".into(), "No media".into()]
        } else {
            let (title, artist, _) = m.tracks[m.track];
            let title = if title.is_empty() {
                "Unknown track"
            } else {
                title
            };
            let title = if b.max_title_chars > 0
                && let Some((i, _)) = title.char_indices().nth(b.max_title_chars as usize)
            {
                format!("{}…", &title[..i])
            } else {
                title.into()
            };
            let label = if artist.is_empty() {
                title
            } else {
                format!("{artist} - {title}")
            };
            [format!("II  {label}"), ">  Paused".into()]
        };
        let media_status = live && m.live_media.is_some() && !media_hidden;
        let status_icon = if m.playing { PLAY_GLYPH } else { PAUSE_GLYPH };
        let status_size = media_size * 1.15;
        let status_gap = if media_status {
            measure("  ", media_size, media_font, false).max(media_size * 0.5)
        } else {
            0.
        };
        let status_width = if media_status {
            measure(PLAY_GLYPH, status_size, BAR_ICON_FONT, false).max(measure(
                PAUSE_GLYPH,
                status_size,
                BAR_ICON_FONT,
                false,
            )) + status_gap
                + 2.
        } else {
            0.
        };
        let live_tray = if live { m.live_tray.as_ref() } else { None };
        let volume_icon = if live && !b.utility_glyphs {
            m.volume_icons
                .as_ref()
                .and_then(|icons| icons.path(m.live_audio.as_ref()))
        } else {
            None
        };
        let pointer = self.pointer();
        let count = live_tray.map_or(m.tray.len().min(2), |tray| {
            tray.remaining(&b.modules).count()
        });
        let auto = (h - 12.).max(0.);
        let (tile, step, icon) = b
            .tray
            .as_ref()
            .map_or((auto, auto, auto), |v| v.metrics(count, w, h - 8.));
        let mut items = vec![];
        use Module::*;
        for &module in &b.modules {
            let mut item = |text: String, action, active| {
                let text = if live {
                    if module == Volume {
                        crate::audio::volume_glyph(m.live_audio.as_ref()).to_owned()
                    } else {
                        utility_icon(module).map_or(text, str::to_owned)
                    }
                } else {
                    text
                };
                items.push((module, text, action, active));
            };
            match module {
                Workspaces => match display {
                    WorkspaceDisplay::Demo => {
                        for &n in &m.workspaces {
                            item(n.to_string(), Some(Action::Workspace(n)), m.workspace == n);
                        }
                    }
                    WorkspaceDisplay::Live(Some([])) => {
                        item("No workspaces".into(), None, false);
                    }
                    WorkspaceDisplay::Live(Some(labels)) => {
                        for label in labels {
                            let action = label
                                .can_focus()
                                .then_some(Action::LiveWorkspace(label.key));
                            item(label.name.clone(), action, label.active);
                        }
                    }
                    WorkspaceDisplay::Live(None) => {
                        item("Workspaces unavailable".into(), None, false);
                    }
                },
                Media if media_hidden => (),
                Media => item(
                    media[usize::from(!m.playing)].clone(),
                    Some(Action::Media),
                    false,
                ),
                Space => item(String::new(), None, false),
                Network | Bluetooth => {
                    if let Some(tray_item) = live_tray.and_then(|tray| tray.dedicated(module)) {
                        item(
                            String::new(),
                            Some(Action::TrayDedicated(tray_item.id)),
                            m.open[6] && m.tray_direct.is_some_and(|(id, _)| id == tray_item.id),
                        );
                    } else if module == Network {
                        item("WiFi".into(), Some(Action::Network), false);
                    } else {
                        item("BT".into(), Some(Action::Bluetooth), false);
                    }
                }
                Volume => item(
                    m.volume.clone(),
                    Some(Action::Volume),
                    live && m.open[6] && m.sound_open,
                ),
                Clock => item(m.clock.bar_label(m.date).into(), Some(Action::Clock), false),
                Timer => {
                    if let Some(text) = m.timer.status() {
                        item(text, Some(Action::Toggle(9)), m.timer.paused);
                    }
                }
                Tray if count == 0 => (),
                Tray if live_tray.is_some() => item(String::new(), None, false),
                Tray => item("•••".into(), Some(Action::Toggle(6)), m.open[6]),
                Power => item("PWR".into(), Some(Action::Power), m.open[3]),
            }
        }
        let br = &b.brackets;
        let font = br.font.as_deref().unwrap_or(&t.font);
        let size = br.size.unwrap_or(t.size + 2) as f32;
        let bold = br.bold.unwrap_or(true);
        let slot = if br.enabled.unwrap_or(true) {
            measure("[", size, font, bold).max(measure("]", size, font, bold))
        } else {
            0.
        };
        let mut media_slot = 0.;
        let mut row = Line::new();
        let mut last_workspace = false;
        for (module, text, action, on) in items {
            let workspace = module == Workspaces;
            let gap = if workspace && last_workspace {
                b.workspace_gap
            } else {
                b.gap
            };
            let pad = if workspace {
                b.workspace_padding
            } else {
                b.module_padding
            };
            let highlighted = on || (action.is_some() && action == pointer.hover);
            let slot = if highlighted || br.reserve_space.unwrap_or(true) {
                slot
            } else {
                0.
            };
            if module == Media {
                media_slot = slot;
            }
            let emphasis =
                highlighted && matches!(module, Workspaces | Network | Bluetooth | Volume);
            let label_size = if module == Media {
                Some(media_size as u32)
            } else if emphasis {
                if workspace {
                    b.hover.workspace_size
                } else {
                    b.hover.utility_size
                }
            } else {
                None
            }
            .unwrap_or(t.size) as f32;
            let strong = emphasis && b.hover.bold.unwrap_or(false);
            let icon_font = live && utility_icon(module).is_some();
            let label_font = if icon_font {
                BAR_ICON_FONT
            } else if module == Media {
                media_font
            } else {
                &t.font
            };
            let mut label_width = |text: &str| measure(text, label_size, label_font, strong);
            let content = match module {
                Space => 0.,
                Tray => tile + step * count.saturating_sub(1) as f32,
                Volume if volume_icon.is_some() => label_size.min(h - 8.),
                _ if !b.utility_glyphs && matches!(action, Some(Action::TrayDedicated(_))) => {
                    label_size.min(h - 8.)
                }
                Timer => label_width(if m.timer.duration >= 3600 {
                    "Timer 88:88:88"
                } else {
                    "Timer 88:88"
                })
                .max(label_width(&text)),
                // Round the combined intrinsic width before subtracting the icon
                // slot, so floating-point cancellation cannot elide a fitting title.
                Media if media_status => {
                    (label_width(&media[0]).max(label_width(&media[1])) + status_width).ceil()
                }
                Media => label_width(&media[0]).max(label_width(&media[1])),
                _ => label_width(&text),
            };
            let sizing = match b.widths.get(&module).copied().unwrap_or(0) {
                _ if module == Space => Size::Fill,
                0 => Size::Auto,
                pixels => Size::Fixed(pixels as f32),
            };
            row.bounded(
                gap as f32,
                sizing,
                (content + 2. * (slot + pad as f32)).ceil(),
                b.limits
                    .get(&module)
                    .map_or([0., f32::MAX], |v| v.map(|x| x as f32)),
                (
                    module, text, action, on, content, slot, label_size, strong, icon_font,
                ),
            );
            last_workspace = workspace;
        }
        let mut label_width = |text: &str| measure(text, media_size, media_font, false);
        let edge = b.edge_padding as f32;
        row.shrink_first(
            w - 2. * edge,
            if media_status {
                label_width("Paused").min(label_width(&media[0])) + status_width
            } else {
                label_width(&media[1])
            } + 2. * (media_slot + b.module_padding as f32),
            |v| v.0 == Media,
        );
        if !b.limits.is_empty() {
            s.begin_clip(Rect(edge, 0., (w - 2. * edge).max(0.), h));
        }
        for (r, (module, text, action, on, content, slot, label_size, strong, icon_font)) in
            row.layout(Axis::Row, Rect(edge, 4., (w - 2. * edge).max(0.), h - 8.))
        {
            if module != Space {
                let x = r.0;
                let button = action.map(|action| s.button(r, action, pointer, on));
                let hot = button.as_ref().is_some_and(|button| button.hot);
                let hover = &b.hover;
                if hot {
                    let bg = hover.background.unwrap_or(t.panel);
                    let top = if button.is_some_and(|button| button.pressed) {
                        hover.pressed.unwrap_or(t.secondary)
                    } else {
                        bg
                    };
                    s.paint.push(Paint::Box(
                        r,
                        top,
                        bg,
                        t.radius as f32,
                        if hover.border.is_some() { 1. } else { 0. },
                        hover.border.unwrap_or(bg),
                    ));
                }
                let color = if hot {
                    hover.text.unwrap_or(t.hot())
                } else if on {
                    t.active()
                } else {
                    t.foreground
                };
                // Keep the complete label and both brackets inside even a narrow override.
                let content = if module == Media {
                    content.min((r.2 - 2. * (slot + b.module_padding as f32)).max(0.))
                } else {
                    content
                };
                let fit = (r.2 / (content + 2. * slot).max(1.)).min(1.);
                let side = slot * fit;
                let inner = Rect(r.0 + side, r.1, (r.2 - 2. * side).max(0.), r.3);
                let dedicated = match action {
                    Some(Action::TrayDedicated(id)) => live_tray
                        .and_then(|tray| tray.dedicated(module))
                        .filter(|item| item.id == id),
                    _ => None,
                };
                if !b.utility_glyphs
                    && (dedicated.is_some() || module == Volume && volume_icon.is_some())
                {
                    let d = (content * fit).min(inner.3).max(0.);
                    let bounds = Rect(
                        inner.0 + (inner.2 - d) / 2.,
                        inner.1 + (inner.3 - d) / 2.,
                        d,
                        d,
                    );
                    if let Some(item) = dedicated {
                        s.live_tray_icon(bounds, item, d * 0.2, t, b.tray.as_ref());
                    } else if let Some(path) = volume_icon {
                        s.tray_icon(bounds, path.to_owned(), d * 0.2, t, b.tray.as_ref());
                    }
                } else if module == Tray {
                    let d = icon * fit;
                    let left = inner.0 + (inner.2 - content * fit) / 2.;
                    for i in 0..count {
                        let center = left + (tile / 2. + i as f32 * step) * fit;
                        let bounds = Rect(center - d / 2., inner.1 + (inner.3 - d) / 2., d, d);
                        if let Some(tray) = live_tray {
                            if let Some(item) = tray.remaining(&b.modules).nth(i) {
                                let target = Rect(center - tile * fit / 2., r.1, tile * fit, r.3);
                                let active =
                                    m.open[6] && m.tray_direct.is_some_and(|(id, _)| id == item.id);
                                let button =
                                    s.button(target, Action::TrayBarItem(item.id), pointer, active);
                                if button.hot || active {
                                    let bg = hover.background.unwrap_or(t.panel);
                                    let top = if button.pressed {
                                        hover.pressed.unwrap_or(t.secondary)
                                    } else {
                                        bg
                                    };
                                    s.paint.push(Paint::Box(
                                        target,
                                        top,
                                        bg,
                                        t.radius as f32,
                                        if hover.border.is_some() { 1. } else { 0. },
                                        hover.border.unwrap_or(bg),
                                    ));
                                }
                                s.live_tray_icon(bounds, item, d * 0.2, t, b.tray.as_ref());
                            }
                        } else {
                            s.tray_icon(
                                bounds,
                                format!("assets/icons/{}.svg", m.tray[i].1),
                                d * 0.2,
                                t,
                                b.tray.as_ref(),
                            );
                        }
                    }
                } else if module == Media {
                    let icon_space = status_width.min(content);
                    let shown = crate::layout::ellipsize(
                        &text,
                        (content - icon_space).max(0.),
                        &mut label_width,
                    );
                    let text_bounds = if media_status {
                        let text_width = label_width(&shown).min((content - icon_space).max(0.));
                        let left = inner.0 + (inner.2 - text_width - icon_space).max(0.) * 0.5;
                        if icon_space > 0. {
                            // Preserve the glyph's slot if a narrow fixed width
                            // forces the optional space after the title to shrink.
                            let gap =
                                (icon_space - (status_width - status_gap)).clamp(0., status_gap);
                            s.paint.push(Paint::StyledLabel(
                                Rect(
                                    left + text_width + gap,
                                    // The visible Material glyph sits two logical pixels
                                    // high at an 18 px media font. Scale the optical correction
                                    // with the text size and leave the title offset independent.
                                    inner.1 + media_size / 9.,
                                    (icon_space - gap).max(0.),
                                    inner.3,
                                ),
                                status_icon.into(),
                                status_size,
                                color,
                                BAR_ICON_FONT.into(),
                                false,
                            ));
                        }
                        Rect(left, inner.1, text_width, inner.3)
                    } else {
                        inner
                    };
                    if media_override {
                        s.paint.push(Paint::StyledLabel(
                            text_bounds,
                            shown,
                            media_size,
                            color,
                            media_font.into(),
                            false,
                        ));
                    } else {
                        s.label(text_bounds, &shown, media_size, color);
                    }
                } else if strong || icon_font {
                    s.paint.push(Paint::StyledLabel(
                        inner,
                        text,
                        label_size * fit,
                        color,
                        if icon_font {
                            BAR_ICON_FONT.into()
                        } else {
                            t.font.clone()
                        },
                        strong,
                    ));
                } else {
                    s.label(inner, &text, label_size * fit, color);
                }
                if (hot || on) && side > 0. {
                    let tint = if hot {
                        hover.brackets.unwrap_or(color)
                    } else {
                        br.color.unwrap_or(color)
                    };
                    let offset = (r.2 - (content * fit + 2. * side)) * 0.5;
                    for (mark, left) in [("[", x + offset), ("]", x + r.2 - offset - side)] {
                        s.paint.push(Paint::StyledLabel(
                            Rect(left, r.1, side, r.3),
                            mark.into(),
                            size * fit,
                            tint,
                            font.into(),
                            bold,
                        ));
                    }
                }
            }
        }
        if !b.limits.is_empty() {
            s.end_clip();
        }
        // The font line box can be optically off-center. Translate only
        // text paint bounds, keeping button geometry and image icons centered.
        for paint in &mut s.paint {
            match paint {
                Paint::Label(bounds, ..) | Paint::StyledLabel(bounds, ..) => {
                    bounds.1 += b.text_y_offset as f32;
                }
                _ => (),
            }
        }
        s
    }
}

#[test]
fn live_workspaces_draw_active_labels_with_distinct_hit_targets() {
    use crate::state::WorkspaceKey;
    let config = Config::fixture();
    let model = crate::mock::MockProvider::default();
    let view = View {
        config: &config,
        model: model.snapshot(),
        hover: None,
        pressed: None,
    };
    let measure = |text: &str, size, _: &str, _| text.chars().count() as f32 * size * 0.5;
    let labels = [
        Label::fixture(WorkspaceKey::Id(-1337), "research", true, true),
        Label::fixture(WorkspaceKey::Id(-99), "special:tools", false, false),
    ];
    let live = view.live_bar(1920., 38., Some(&labels), measure);
    assert!(live.paint.iter().any(|paint| match paint {
        Paint::Label(_, label, _, color) | Paint::StyledLabel(_, label, _, color, ..) => {
            label == "research" && *color == config.theme.active()
        }
        _ => false,
    }));
    assert!(
        !live
            .hits
            .iter()
            .any(|(_, action)| matches!(action, Action::Workspace(_)))
    );
    assert!(
        live.hits
            .iter()
            .any(|(_, action)| *action == Action::LiveWorkspace(WorkspaceKey::Id(-1337)))
    );
    assert!(
        !live
            .hits
            .iter()
            .any(|(_, action)| *action == Action::LiveWorkspace(WorkspaceKey::Id(-99)))
    );
    let demo = view.bar(1920., 38., measure);
    assert!(
        demo.hits
            .iter()
            .any(|(_, action)| matches!(action, Action::Workspace(_)))
    );
}

#[test]
fn live_utility_icons_use_font_glyphs_and_keep_actions() {
    let mut config = Config::fixture();
    config.bar.modules = vec![Module::Network, Module::Bluetooth, Module::Volume];
    let model = crate::mock::MockProvider::default();
    let view = View {
        config: &config,
        model: model.snapshot(),
        hover: Some(Action::Bluetooth),
        pressed: None,
    };
    let glyphs = [
        ("\u{f1eb}", Action::Network),
        ("\u{f00af}", Action::Bluetooth),
        ("\u{f028}", Action::Volume),
    ];
    let measure = |text: &str, size, font: &str, _| {
        if glyphs.iter().any(|(glyph, _)| text == *glyph) {
            assert_eq!(font, BAR_ICON_FONT);
        }
        text.chars().count() as f32 * size * 0.5
    };
    let scene = view.live_bar(400., 38., Some(&[]), measure);
    for (glyph, action) in glyphs {
        assert!(scene.paint.iter().any(|paint| matches!(
            paint, Paint::StyledLabel(_, text, _, _, font, _)
                if text == glyph && font == BAR_ICON_FONT
        )));
        let bounds = scene.hits.iter().find(|(_, a)| *a == action).unwrap().0;
        assert_eq!(
            scene.hit(bounds.0 + bounds.2 / 2., bounds.1 + bounds.3 / 2.),
            Some(action)
        );
    }
    let demo = view.bar(400., 38., measure);
    assert!(demo.paint.iter().any(|paint| matches!(
        paint, Paint::Label(_, text, ..) if text == "WiFi"
    )));
}

#[test]
fn live_utility_minimum_width_preserves_full_hover_growth() {
    let mut config = Config::fixture();
    config.theme.size = 20;
    config.bar.modules = vec![
        Module::Space,
        Module::Network,
        Module::Bluetooth,
        Module::Volume,
        Module::Clock,
    ];
    config.bar.module_padding = 3;
    config.bar.brackets.reserve_space = Some(false);
    config.bar.brackets.size = Some(24);
    config.bar.hover.utility_size = Some(24);
    config.bar.hover.bold = Some(true);
    for module in [Module::Network, Module::Bluetooth, Module::Volume] {
        config.bar.widths.insert(module, 0);
        config.bar.limits.insert(module, [30, 3840]);
    }
    let model = crate::mock::MockProvider::default();
    let measure = |text: &str, size, _: &str, _| text.chars().count() as f32 * size * 0.5;
    let draw = |hover| {
        View {
            config: &config,
            model: model.snapshot(),
            hover,
            pressed: None,
        }
        .live_bar(1920., 38., Some(&[]), measure)
    };
    let idle = draw(None);
    for (module, action) in [
        (Module::Network, Action::Network),
        (Module::Bluetooth, Action::Bluetooth),
        (Module::Volume, Action::Volume),
    ] {
        let glyph = utility_icon(module).unwrap();
        let before = idle.hits.iter().find(|(_, a)| *a == action).unwrap().0;
        assert_eq!(before.2, 30.);
        let hover = draw(Some(action));
        let after = hover.hits.iter().find(|(_, a)| *a == action).unwrap().0;
        assert!(after.2 > before.2);
        assert_eq!(
            hover.hit(before.0 + before.2 / 2., before.1 + before.3 / 2.),
            Some(action)
        );
        assert!(hover.paint.iter().any(|paint| matches!(
            paint, Paint::StyledLabel(_, text, 24., _, font, true)
                if text == glyph && font == BAR_ICON_FONT
        )));
        assert_eq!(
            hover
                .paint
                .iter()
                .filter(|paint| matches!(
                    paint, Paint::StyledLabel(_, text, 24., _, _, _)
                        if text == "[" || text == "]"
                ))
                .count(),
            2
        );
    }
}

#[test]
fn text_y_offset_moves_all_bar_labels_without_moving_buttons_or_images() {
    let mut config = Config::fixture();
    config.bar.modules = vec![
        Module::Workspaces,
        Module::Tray,
        Module::Network,
        Module::Bluetooth,
        Module::Volume,
        Module::Media,
        Module::Clock,
    ];
    let model = crate::mock::MockProvider::default();
    let measure = |text: &str, size, _: &str, _| text.chars().count() as f32 * size * 0.5;
    let draw = |config: &Config, live| {
        let view = View {
            config,
            model: model.snapshot(),
            hover: Some(Action::Volume),
            pressed: None,
        };
        if live {
            view.live_bar(1100., 38., None, measure)
        } else {
            view.bar(1100., 38., measure)
        }
    };
    for live in [false, true] {
        config.bar.text_y_offset = 0;
        let baseline = draw(&config, live);
        for offset in [-2, 3] {
            config.bar.text_y_offset = offset;
            let shifted = draw(&config, live);
            assert_eq!(baseline.hits, shifted.hits);
            assert_eq!(baseline.paint.len(), shifted.paint.len());
            let mut labels = 0;
            for (before, after) in baseline.paint.iter().zip(&shifted.paint) {
                match (before, after) {
                    (Paint::Label(a, ..), Paint::Label(b, ..))
                    | (Paint::StyledLabel(a, ..), Paint::StyledLabel(b, ..)) => {
                        assert_eq!(*b, Rect(a.0, a.1 + offset as f32, a.2, a.3));
                        labels += 1;
                    }
                    _ => assert_eq!(before, after),
                }
            }
            assert!(labels > 3);
        }
    }
}
