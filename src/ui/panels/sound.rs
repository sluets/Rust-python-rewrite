use super::*;

impl Panel<'_> {
    pub(super) fn sound(&mut self, model: &Snapshot) {
        let Some(audio) = &model.live_audio else {
            return;
        };
        let (w, h) = (self.width, self.height);
        let t = self.theme;
        if let Some(output) = audio.selected() {
            let volume = match self.pointer.pressed {
                Some(Action::SoundVolume(value)) => value,
                _ => output.volume.min(100) as u8,
            };
            self.label(
                self.rect(0., 0., w, 28.),
                &format!(
                    "Volume  {}%",
                    if matches!(self.pointer.pressed, Some(Action::SoundVolume(_))) {
                        u32::from(volume)
                    } else {
                        output.volume
                    }
                ),
                1.,
                t.foreground,
            );
            self.slider(
                self.rect(8., 32., (w - 96.).max(1.), 32.),
                volume,
                100,
                Action::SoundVolume,
            );
            self.button(
                self.rect(w - 80., 30., 80., 34.),
                Action::SoundMute,
                if output.muted { "Unmute" } else { "Mute" },
                output.muted,
            );
        } else {
            self.label(
                self.rect(0., 0., w, 64.),
                if audio.connected {
                    "No default output"
                } else {
                    "Audio unavailable"
                },
                1.,
                t.secondary,
            );
        }
        self.label(
            self.rect(0., 72., w, 28.),
            "Output device",
            0.9,
            t.secondary,
        );
        let capacity = crate::audio::output_capacity(h as u32);
        let offset = model
            .sound_scroll
            .min(audio.outputs.len().saturating_sub(capacity));
        for (row, output) in audio.outputs.iter().skip(offset).take(capacity).enumerate() {
            self.button(
                self.rect(0., 100. + row as f32 * 34., w, 31.),
                Action::SoundSelect(output.index),
                &output.description,
                Some(output.index) == audio.default,
            );
        }
        if audio.outputs.is_empty() {
            self.label(
                self.rect(0., 100., w, 31.),
                "No output devices",
                0.9,
                t.secondary,
            );
        }
        let footer = h - 36.;
        if audio.outputs.len() > capacity {
            if offset > 0 {
                self.button(
                    self.rect(0., footer, 30., 34.),
                    Action::SoundScroll(-1),
                    "↑",
                    false,
                );
            }
            if offset + capacity < audio.outputs.len() {
                self.button(
                    self.rect(34., footer, 30., 34.),
                    Action::SoundScroll(1),
                    "↓",
                    false,
                );
            }
            self.button(
                self.rect(70., footer, (w - 70.).max(1.), 34.),
                Action::SoundMixer,
                "Open pavucontrol",
                false,
            );
        } else {
            self.button(
                self.rect(0., footer, w, 34.),
                Action::SoundMixer,
                "Open pavucontrol",
                false,
            );
        }
    }
}
