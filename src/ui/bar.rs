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

#[derive(Clone, Copy)]
enum State {
    Normal,
    Hovered,
    Selected,
    Pressed,
}

impl State {
    fn for_action(pointer: Pointer, action: Option<Action>, selected: bool) -> Self {
        if action.is_some() && action == pointer.hover {
            if action == pointer.pressed {
                Self::Pressed
            } else {
                Self::Hovered
            }
        } else if selected {
            Self::Selected
        } else {
            Self::Normal
        }
    }

    fn hot(self) -> bool {
        matches!(self, Self::Hovered | Self::Pressed)
    }
}

struct BarStyle<'a> {
    theme: &'a Theme,
    bar: &'a Bar,
    scale: f32,
    font: &'a str,
    size: f32,
    bold: bool,
    default: Indicator,
    active: Indicator,
    hover: Indicator,
}

#[derive(Clone, Copy)]
struct Indicator {
    effect: Effect,
    marks: Option<(&'static str, &'static str)>,
    slot: f32,
}

struct TrayTile<'a> {
    item: &'a crate::tray::Item,
    label: BarLabel,
    icon: f32,
    width: f32,
    active: bool,
}

struct BarLabel {
    state: State,
    indicator: Indicator,
    text: Color,
    accent: Color,
    size: f32,
    strong: bool,
    icon_font: bool,
    slot: f32,
}

impl BarLabel {
    fn icon_tint(&self, tray: Option<&TrayStyle>) -> Option<Color> {
        let original = tray.is_none_or(|style| style.icon_color == TrayIconColor::Original);
        (self.state.hot() && (!original || self.indicator.effect == Effect::TextOnly))
            .then_some(self.text)
    }

    fn fit(&self, r: Rect, content: f32) -> (Rect, f32) {
        let fit = (r.2 / (content + 2. * self.slot).max(1.)).min(1.);
        let side = self.slot * fit;
        (Rect(r.0 + side, r.1, (r.2 - 2. * side).max(0.), r.3), fit)
    }

    fn draw(
        &self,
        s: &mut Scene,
        font: Option<&str>,
        inner: Rect,
        text: String,
        fit: f32,
        color: Color,
    ) {
        if let Some(font) = font {
            s.paint.push(Paint::StyledLabel(
                inner,
                text,
                self.size * fit,
                color,
                font.into(),
                self.strong,
            ));
        } else {
            s.label(inner, &text, self.size * fit, color);
        }
    }
}

impl<'a> BarStyle<'a> {
    fn new(
        theme: &'a Theme,
        bar: &'a Bar,
        scale: f32,
        measure: &mut impl FnMut(&str, f32, &str, bool) -> f32,
    ) -> Self {
        let br = &bar.brackets;
        let font = br.font.as_deref().unwrap_or(&theme.font);
        let size = br.size.unwrap_or(theme.size + 2) as f32 * scale;
        let bold = br.bold.unwrap_or(true);
        let mut indicator = |effect| {
            let marks = match effect {
                Effect::Inherit if br.enabled.unwrap_or(true) => Some(("[", "]")),
                Effect::Square => Some(("[", "]")),
                Effect::Round => Some(("(", ")")),
                Effect::Curly => Some(("{", "}")),
                Effect::Angle => Some(("<", ">")),
                Effect::Bars => Some(("|", "|")),
                _ => None,
            };
            let slot = marks.map_or(0., |(left, right)| {
                measure(left, size, font, bold).max(measure(right, size, font, bold))
            });
            Indicator {
                effect,
                marks,
                slot,
            }
        };
        let default = indicator(Effect::Inherit);
        let active = if bar.effects.active == Effect::Inherit {
            default
        } else {
            indicator(bar.effects.active)
        };
        let hover = if bar.effects.hover == Effect::Inherit {
            default
        } else {
            indicator(bar.effects.hover)
        };
        Self {
            theme,
            bar,
            scale,
            font,
            size,
            bold,
            default,
            active,
            hover,
        }
    }

    fn label(&self, module: Module, state: State, live: bool) -> BarLabel {
        let highlighted = !matches!(state, State::Normal);
        let workspace = module == Module::Workspaces;
        let (indicator, text, accent) = if state.hot() {
            let (text, accent) = self.bar.resolved_colors(self.theme, true);
            (self.hover, text.value, accent.value)
        } else if highlighted && workspace {
            let (text, accent) = self.bar.resolved_colors(self.theme, false);
            (self.active, text.value, accent.value)
        } else if highlighted {
            let text = self.theme.active();
            (self.default, text, self.bar.brackets.color.unwrap_or(text))
        } else {
            (self.default, self.theme.foreground, self.theme.foreground)
        };
        let hover = &self.bar.hover;
        let emphasis = highlighted
            && matches!(
                module,
                Module::Workspaces | Module::Network | Module::Bluetooth | Module::Volume
            );
        let size = if emphasis {
            if module == Module::Workspaces {
                hover.workspace_size
            } else {
                hover.utility_size
            }
        } else {
            None
        };
        let slot = if self.bar.brackets.reserve_space.unwrap_or(true) {
            let selected = if workspace { self.active } else { self.default };
            selected.slot.max(self.hover.slot)
        } else if highlighted {
            indicator.slot
        } else {
            0.
        };
        BarLabel {
            state,
            indicator,
            text,
            accent,
            size: size.unwrap_or(self.theme.size) as f32 * self.scale,
            strong: emphasis && hover.bold.unwrap_or(false),
            icon_font: live && utility_icon(module).is_some(),
            slot,
        }
    }

    fn background(&self, s: &mut Scene, bounds: Rect, pressed: bool) {
        let hover = &self.bar.hover;
        let bg = self.bar.resolved_background(self.theme).value;
        // Let the original frame show through, including its opacity and blur.
        if !pressed && bg[3] == 0. && hover.border.is_none() {
            return;
        }
        let top = if pressed {
            self.bar.resolved_pressed(self.theme).value
        } else {
            bg
        };
        s.paint.push(Paint::Box(
            bounds,
            top,
            bg,
            self.theme.radius as f32 * self.scale,
            if hover.border.is_some() {
                self.scale
            } else {
                0.
            },
            hover.border.unwrap_or(bg),
        ));
    }

    fn decorate(&self, s: &mut Scene, r: Rect, label: &BarLabel) {
        if matches!(label.state, State::Normal) {
            return;
        }
        let hot = label.state.hot();
        let pressed = matches!(label.state, State::Pressed);
        let accent = label.accent;
        let radius = self.theme.radius as f32 * self.scale;
        let stroke = 2. * self.scale;
        match label.indicator.effect {
            Effect::TextOnly => (),
            Effect::Fill | Effect::Pill => {
                let radius = if label.indicator.effect == Effect::Pill {
                    r.3 / 2.
                } else {
                    0.
                };
                let top = if pressed {
                    self.bar.resolved_pressed(self.theme).value
                } else {
                    accent
                };
                s.shape(r, top, accent, radius);
            }
            Effect::Outline => {
                let bg = if pressed {
                    self.bar.resolved_pressed(self.theme).value
                } else if hot {
                    self.bar.effects.hover_background.unwrap_or([0.; 4])
                } else {
                    [0.; 4]
                };
                s.paint.push(Paint::Box(r, bg, bg, radius, stroke, accent));
            }
            Effect::Underline | Effect::Overline => {
                if pressed || (hot && self.bar.effects.hover_background.is_some()) {
                    self.background(s, r, pressed);
                }
                let y = if label.indicator.effect == Effect::Underline {
                    r.1 + r.3 - stroke
                } else {
                    r.1
                };
                s.shape(Rect(r.0, y, r.2, stroke), accent, accent, 0.);
            }
            _ => {
                if hot {
                    self.background(s, r, pressed);
                }
            }
        }
    }

    fn marks(&self, s: &mut Scene, r: Rect, label: &BarLabel, content: f32, fit: f32) {
        if matches!(label.state, State::Normal) {
            return;
        }
        if let Some((left, right)) = label.indicator.marks {
            let side = label.indicator.slot * fit;
            let offset = (r.2 - (content * fit + 2. * side)) * 0.5;
            for (mark, x) in [(left, r.0 + offset), (right, r.0 + r.2 - offset - side)] {
                s.paint.push(Paint::StyledLabel(
                    Rect(x, r.1, side, r.3),
                    mark.into(),
                    self.size * fit,
                    label.accent,
                    self.font.into(),
                    self.bold,
                ));
            }
        }
    }

    fn offset_text(&self, s: &mut Scene) {
        // Move only text, keeping button geometry and image icons centered.
        for paint in &mut s.paint {
            if let Paint::Label(bounds, ..) | Paint::StyledLabel(bounds, ..) = paint {
                bounds.1 += self.bar.text_y_offset as f32 * self.scale;
            }
        }
    }
}

pub(crate) fn bar_preview(
    bounds: Rect,
    scale: f32,
    theme: &Theme,
    bar: &Bar,
    mut measure: impl FnMut(&str, f32, &str, bool) -> f32,
) -> Scene {
    use Module::*;
    use State::*;

    let mut scene = Scene::default();
    let style = BarStyle::new(theme, bar, scale, &mut measure);
    // Each column shows the same state for a workspace and a utility.
    // Samples have no input targets and use no live service data.
    for (i, (state, module)) in [
        (Normal, Network),
        (Hovered, Bluetooth),
        (Selected, Volume),
        (Pressed, Network),
    ]
    .into_iter()
    .enumerate()
    {
        let center = bounds.0 + (50.5 + 101. * i as f32) * scale;
        for (row, module, text) in [
            (0., Workspaces, (i + 1).to_string()),
            (1., module, utility_icon(module).unwrap().to_owned()),
        ] {
            let label = style.label(module, state, true);
            let font = if label.icon_font {
                BAR_ICON_FONT
            } else {
                &theme.font
            };
            let content = measure(&text, label.size, font, label.strong);
            let padding = if module == Workspaces {
                bar.workspace_padding
            } else {
                bar.module_padding
            };
            let width = (content + 2. * (label.slot + padding as f32 * scale)).ceil();
            let width = bar
                .widths
                .get(&module)
                .filter(|&&width| width > 0)
                .map_or(width, |&width| width as f32 * scale);
            let width = if let Some(&[min, max]) = bar.limits.get(&module) {
                width.clamp(min as f32 * scale, max as f32 * scale)
            } else {
                width
            };
            let width = width.min(92. * scale);
            let r = Rect(
                center - width / 2.,
                bounds.1 + (6. + row * 40.) * scale,
                width,
                38. * scale,
            );
            scene.begin_clip(r);

            let (inner, fit) = label.fit(r, content);
            // The editor window may use a different font from the draft.
            style.decorate(&mut scene, r, &label);
            label.draw(&mut scene, Some(font), inner, text, fit, label.text);
            style.marks(&mut scene, r, &label, content, fit);
            scene.end_clip();
        }
    }
    style.offset_text(&mut scene);
    scene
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
        let style = BarStyle::new(t, b, 1., &mut measure);
        let auto = (h - 12.).max(0.);
        let (tile, step, icon) = b
            .tray
            .as_ref()
            .map_or((auto, auto, auto), |v| v.metrics(count, w, h - 8.));
        let tray_tiles = live_tray.map(|tray| {
            tray.remaining(&b.modules)
                .map(|item| {
                    let active = m.open[6] && m.tray_direct.is_some_and(|(id, _)| id == item.id);
                    let action = Action::TrayBarItem(item.id);
                    let state = State::for_action(pointer, Some(action), active);
                    let label = style.label(Module::Tray, state, true);
                    let size = if state.hot() {
                        b.hover
                            .utility_size
                            .map_or(icon, |size| (size as f32).min(h - 8.).max(0.))
                    } else {
                        icon
                    };
                    // Keep the configured padding and gap, expanding only the hovered tile.
                    let slot = if state.hot() || b.brackets.reserve_space.unwrap_or(true) {
                        style.hover.slot
                    } else {
                        0.
                    };
                    let width = tile - icon + size + 2. * slot;
                    TrayTile {
                        item,
                        label,
                        icon: size,
                        width,
                        active,
                    }
                })
                .collect::<Vec<_>>()
        });
        let tray_width =
            tray_tiles
                .as_ref()
                .map_or(tile + step * count.saturating_sub(1) as f32, |tiles| {
                    tiles.iter().map(|tile| tile.width).sum::<f32>()
                        + (step - tile) * count.saturating_sub(1) as f32
                });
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
            let state = State::for_action(pointer, action, on);
            let mut label = style.label(module, state, live);
            if module == Tray && tray_tiles.is_some() {
                // Individual items own the hover slots, not the group.
                label.slot = 0.;
            }
            let slot = label.slot;
            if module == Media {
                media_slot = slot;
            }
            let label_size = if module == Media {
                media_size
            } else {
                label.size
            };
            let strong = label.strong;
            let icon_font = label.icon_font;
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
                Tray => tray_width,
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
                (module, text, action, on, content, label),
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
        for (r, (module, text, action, on, content, label)) in
            row.layout(Axis::Row, Rect(edge, 4., (w - 2. * edge).max(0.), h - 8.))
        {
            if module != Space {
                if let Some(action) = action {
                    s.button(r, action, pointer, on);
                }
                let color = label.text;
                let slot = label.slot;
                // Keep the complete label and both brackets inside even a narrow override.
                let content = if module == Media {
                    content.min((r.2 - 2. * (slot + b.module_padding as f32)).max(0.))
                } else {
                    content
                };
                let (inner, fit) = label.fit(r, content);
                style.decorate(&mut s, r, &label);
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
                        s.live_tray_icon(
                            bounds,
                            item,
                            d * 0.2,
                            t,
                            b.tray.as_ref(),
                            label.icon_tint(b.tray.as_ref()),
                        );
                    } else if let Some(path) = volume_icon {
                        s.tray_icon(bounds, path.to_owned(), d * 0.2, t, b.tray.as_ref());
                    }
                } else if module == Tray {
                    let left = inner.0 + (inner.2 - content * fit) / 2.;
                    if let Some(tiles) = &tray_tiles {
                        let mut x = left;
                        for tile_item in tiles {
                            let width = tile_item.width * fit;
                            let target = Rect(x, r.1, width, r.3);
                            let d = tile_item.icon * fit;
                            let bounds =
                                Rect(x + (width - d) / 2., inner.1 + (inner.3 - d) / 2., d, d);
                            let action = Action::TrayBarItem(tile_item.item.id);
                            s.button(target, action, pointer, tile_item.active);
                            let label = &tile_item.label;
                            if label.state.hot() {
                                style.decorate(&mut s, target, label);
                            } else if tile_item.active {
                                style.background(&mut s, target, false);
                            }
                            s.live_tray_icon(
                                bounds,
                                tile_item.item,
                                d * 0.2,
                                t,
                                b.tray.as_ref(),
                                label.icon_tint(b.tray.as_ref()),
                            );
                            if label.state.hot() {
                                style.marks(&mut s, target, label, tile_item.icon, fit);
                            }
                            x += width + (step - tile) * fit;
                        }
                    } else {
                        let d = icon * fit;
                        for i in 0..count {
                            let center = left + (tile / 2. + i as f32 * step) * fit;
                            let bounds = Rect(center - d / 2., inner.1 + (inner.3 - d) / 2., d, d);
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
                } else {
                    let font = if label.icon_font {
                        Some(BAR_ICON_FONT)
                    } else {
                        label.strong.then_some(t.font.as_str())
                    };
                    label.draw(&mut s, font, inner, text, fit, color);
                }
                style.marks(&mut s, r, &label, content, fit);
            }
        }
        if !b.limits.is_empty() {
            s.end_clip();
        }
        style.offset_text(&mut s);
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
fn active_and_hover_effects_use_separate_colors_and_shapes() {
    let mut config = Config::fixture();
    config.bar.modules = vec![Module::Workspaces];
    config.bar.effects.active = Effect::Underline;
    config.bar.effects.hover = Effect::Round;
    let active = [1., 0., 0., 1.];
    let hover = [0., 1., 0., 1.];
    config.bar.effects.active_color = Some(active);
    config.bar.effects.hover_color = Some(hover);
    let model = MockProvider::default();
    let action = Action::Workspace(model.snapshot().workspace);
    let scene = |hover, config: &Config| {
        View {
            config,
            model: model.snapshot(),
            hover,
            pressed: None,
        }
        .bar(500., 38., |_, size, _, _| size / 2.)
    };
    let selected = scene(None, &config);
    assert!(selected.paint.iter().any(|paint| matches!(paint,
        Paint::Box(Rect(_, 32., _, 2.), color, ..) if *color == active)));
    let hovered = scene(Some(action), &config);
    assert!(!hovered.paint.iter().any(|paint| matches!(paint,
        Paint::Box(_, color, ..) if *color == active)));
    for mark in ["(", ")"] {
        assert!(hovered.paint.iter().any(|paint| matches!(paint,
            Paint::StyledLabel(_, text, _, color, ..) if text == mark && *color == hover)));
    }
    config.bar.effects.hover = Effect::TextOnly;
    let text = scene(Some(action), &config);
    assert!(!text.paint.iter().any(|paint| matches!(
        paint,
        Paint::Box(Rect(_, 4., _, _), ..) | Paint::StyledLabel(_, _, _, _, _, false)
    )));
    config.bar.effects.hover = Effect::NoBrackets;
    let plain = scene(Some(action), &config);
    assert!(
        plain
            .paint
            .iter()
            .any(|paint| matches!(paint, Paint::Box(Rect(_, 4., _, _), ..)))
    );
    assert!(!plain.paint.iter().any(
        |paint| matches!(paint, Paint::StyledLabel(_, text, ..) if text == "[" || text == "]")
    ));
}

#[test]
fn transparent_hover_keeps_brackets_in_preview_and_live_bar() {
    let mut config = Config::fixture();
    config.bar.modules = vec![Module::Bluetooth];
    config.bar.effects.hover_background = Some([0.; 4]);
    config.bar.effects.hover_color = Some([1., 0., 0., 1.]);
    let model = MockProvider::default();
    let measure = |_: &str, size: f32, _: &str, _: bool| size / 2.;
    let live = View {
        config: &config,
        model: model.snapshot(),
        hover: Some(Action::Bluetooth),
        pressed: None,
    }
    .live_bar(400., 38., Some(&[]), measure);
    let preview = bar_preview(
        Rect(0., 0., 404., 111.),
        1.,
        &config.theme,
        &config.bar,
        measure,
    );
    for scene in [&live, &preview] {
        let bounds = scene
            .paint
            .iter()
            .find_map(|p| match p {
                Paint::StyledLabel(r, text, ..)
                    if text == utility_icon(Module::Bluetooth).unwrap() =>
                {
                    Some(*r)
                }
                _ => None,
            })
            .unwrap();
        assert!(!scene.paint.iter().any(|p| matches!(p, Paint::Box(r, ..) if r.contains(bounds.0 + bounds.2 / 2., bounds.1 + bounds.3 / 2.))));
        assert!(
            scene
                .paint
                .iter()
                .any(|p| matches!(p, Paint::StyledLabel(r, text, _, color, ..)
            if text == "[" && r.1 == bounds.1 && r.0 < bounds.0 && *color == [1., 0., 0., 1.]))
        );
    }
}

#[test]
fn preview_matches_live_utility_paint_in_all_four_states() {
    let mut config = Config::fixture();
    config.bar.modules = vec![Module::Network, Module::Bluetooth, Module::Volume];
    config.bar.hover.utility_size = Some(23);
    config.bar.hover.bold = Some(true);
    config.bar.hover.pressed = Some([1., 0., 0., 1.]);
    let pressed_color = [0.2, 0.3, 0.4, 0.5];
    config.bar.effects.pressed_color = Some(pressed_color);
    config.bar.hover.border = Some([0., 1., 0., 1.]);
    let measure =
        |text: &str, size: f32, _: &str, _: bool| text.chars().count() as f32 * size * 0.5;
    let preview = bar_preview(
        Rect(0., 0., 404., 111.),
        1.,
        &config.theme,
        &config.bar,
        measure,
    );
    assert!(preview.hits.is_empty());
    let mut model = crate::mock::MockProvider::default();
    model.activate(Action::Toggle(6), 0);
    model.open_sound();
    for (i, action) in [
        Action::Network,
        Action::Bluetooth,
        Action::Volume,
        Action::Network,
    ]
    .into_iter()
    .enumerate()
    {
        let live = View {
            config: &config,
            model: model.snapshot(),
            hover: matches!(i, 1 | 3).then_some(action),
            pressed: (i == 3).then_some(action),
        }
        .live_bar(404., 46., Some(&[]), measure);
        let target = live.hits.iter().find(|(_, a)| *a == action).unwrap().0;
        let sample = preview
            .paint
            .iter()
            .filter_map(|paint| match paint {
                Paint::PushClip(r) if r.1 == 46. => Some(*r),
                _ => None,
            })
            .nth(i)
            .unwrap();
        assert_eq!((target.2, target.3), (sample.2, sample.3));
        let commands = |scene: &Scene, bounds: Rect| {
            scene
                .paint
                .iter()
                .filter_map(|p| match p {
                    Paint::StyledLabel(r, text, size, color, font, bold)
                        if r.0 >= bounds.0
                            && r.0 < bounds.0 + bounds.2
                            && r.1 < bounds.1 + bounds.3
                            && r.1 > bounds.1 - 5. =>
                    {
                        Some((text.clone(), *size, *color, font.clone(), *bold))
                    }
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(commands(&preview, sample), commands(&live, target));
        let fill = |scene: &Scene, bounds: Rect| {
            scene.paint.iter().find_map(|p| match p {
                Paint::Box(r, top, bottom, radius, stroke, border) if *r == bounds => {
                    Some((*top, *bottom, *radius, *stroke, *border))
                }
                _ => None,
            })
        };
        assert_eq!(fill(&preview, sample), fill(&live, target));
        assert_eq!(
            fill(&live, target).is_some_and(|(top, ..)| top == pressed_color),
            i == 3
        );
    }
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
