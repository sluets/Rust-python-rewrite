use super::*;
impl View<'_> {
    pub fn bar(
        &self,
        w: f32,
        h: f32,
        mut measure: impl FnMut(&str, f32, &str, bool) -> f32,
    ) -> Scene {
        let t = &self.config.theme;
        let b = &self.config.bar;
        let m = self.model;
        let mut s = Scene::frame(w, h, t);
        let (title, artist, _) = m.tracks[m.track];
        let media = if m.empty {
            ["No media".into(), "No media".into()]
        } else {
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
                format!("II  {title}")
            } else {
                format!("II  {artist} - {title}")
            };
            [label, ">  Paused".into()]
        };
        let count = m.tray.len().min(2);
        let auto = (h - 12.).max(0.);
        let (tile, step, icon) = b
            .tray
            .as_ref()
            .map_or((auto, auto, auto), |v| v.metrics(count, w, h - 8.));
        let mut items = vec![];
        use Module::*;
        for module in &b.modules {
            match module {
                Workspaces => {
                    for &n in &m.workspaces {
                        items.push((n.to_string(), Some(Action::Workspace(n)), m.workspace == n))
                    }
                }
                Media => items.push((
                    media[usize::from(!m.playing)].clone(),
                    Some(Action::Media),
                    false,
                )),
                Space => items.push((String::new(), None, false)),
                Network => items.push(("WiFi".into(), Some(Action::Network), false)),
                Bluetooth => items.push(("BT".into(), Some(Action::Bluetooth), false)),
                Volume => items.push((m.volume.clone(), Some(Action::Volume), false)),
                Clock => items.push((
                    m.clock[usize::from(!m.date)].clone(),
                    Some(Action::Clock),
                    false,
                )),
                Timer => {
                    if let Some(text) = m.timer.status() {
                        items.push((text, Some(Action::Toggle(9)), m.timer.paused))
                    }
                }
                Tray if count == 0 => (),
                Tray => items.push(("•••".into(), Some(Action::Toggle(6)), m.open[6])),
                Power => items.push(("PWR".into(), Some(Action::Power), m.open[3])),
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
        for (text, action, on) in items {
            let module = match action {
                Some(Action::Workspace(_)) => Workspaces,
                Some(Action::Media) => Media,
                Some(Action::Network) => Network,
                Some(Action::Bluetooth) => Bluetooth,
                Some(Action::Volume) => Volume,
                Some(Action::Clock) => Clock,
                Some(Action::Toggle(6)) => Tray,
                Some(Action::Toggle(9)) => Timer,
                Some(Action::Power) => Power,
                None => Space,
                _ => unreachable!(),
            };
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
            let highlighted = on || (action.is_some() && action == self.hover);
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
            let label_size = if emphasis {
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
            let mut label_width = |text: &str| measure(text, label_size, &t.font, strong);
            let content = match module {
                Space => 0.,
                Tray => tile + step * count.saturating_sub(1) as f32,
                Timer => label_width(if m.timer.duration >= 3600 {
                    "Timer 88:88:88"
                } else {
                    "Timer 88:88"
                })
                .max(label_width(&text)),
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
                (text, action, on, content, slot, label_size, strong),
            );
            last_workspace = workspace;
        }
        let mut label_width = |text: &str| measure(text, t.size as f32, &t.font, false);
        let edge = b.edge_padding as f32;
        row.shrink_first(
            w - 2. * edge,
            label_width(&media[1]) + 2. * (media_slot + b.module_padding as f32),
            |v| v.1 == Some(Action::Media),
        );
        if !b.limits.is_empty() {
            s.begin_clip(Rect(edge, 0., (w - 2. * edge).max(0.), h));
        }
        for (r, (text, action, on, content, slot, label_size, strong)) in
            row.layout(Axis::Row, Rect(edge, 4., (w - 2. * edge).max(0.), h - 8.))
        {
            if let Some(a) = action {
                let x = r.0;
                let button = s.button(r, a, self.pointer(), on);
                let hot = button.hot;
                let hover = &b.hover;
                if hot {
                    let bg = hover.background.unwrap_or(t.panel);
                    let top = if button.pressed {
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
                let content = if a == Action::Media {
                    content.min((r.2 - 2. * (slot + b.module_padding as f32)).max(0.))
                } else {
                    content
                };
                let fit = (r.2 / (content + 2. * slot).max(1.)).min(1.);
                let side = slot * fit;
                let inner = Rect(r.0 + side, r.1, (r.2 - 2. * side).max(0.), r.3);
                if a == Action::Toggle(6) {
                    let d = icon * fit;
                    for (i, name) in m.tray.iter().take(2).map(|entry| entry.1).enumerate() {
                        let tile = Rect(
                            inner.0
                                + (inner.2 - content * fit) / 2.
                                + ((tile - icon) / 2. + i as f32 * step) * fit,
                            inner.1 + (inner.3 - d) / 2.,
                            d,
                            d,
                        );
                        s.paint.push(Paint::Image(
                            tile,
                            format!("assets/icons/{name}.svg"),
                            d * 0.2,
                            None,
                        ));
                    }
                } else if a == Action::Media {
                    let shown = crate::layout::ellipsize(&text, content, &mut label_width);
                    s.label(inner, &shown, t.size as f32, color);
                } else if strong {
                    s.paint.push(Paint::StyledLabel(
                        inner,
                        text,
                        label_size * fit,
                        color,
                        t.font.clone(),
                        true,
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
        s
    }
}
