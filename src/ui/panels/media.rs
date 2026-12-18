use super::*;

impl Panel<'_> {
    fn live_media(&mut self, reading: &crate::media::Reading) {
        let (w, h) = (self.width, self.height);
        let t = self.theme;
        if reading.owner.is_empty() {
            self.label(self.rect(0., 0., w, h), "No media player", 1., t.secondary);
            return;
        }
        let title = if reading.title.is_empty() {
            "Unknown track"
        } else {
            &reading.title
        };
        let artist = if reading.artist.is_empty() {
            "Unknown artist"
        } else {
            &reading.artist
        };
        let d = h.min(w * 0.42) * 0.50;
        self.label(self.rect(0., 0., d, d), "♪", 1.5, t.secondary);
        self.scene.paint.push(Paint::Flow(
            self.rect(d + 8., 0., w - d - 8., d * 0.56),
            title.into(),
            t.size as f32 * self.canvas.scale * 1.08,
            t.foreground,
            true,
        ));
        self.scene.paint.push(Paint::Flow(
            self.rect(d + 8., d * 0.56, w - d - 8., d * 0.38),
            artist.into(),
            t.size as f32 * self.canvas.scale,
            t.secondary,
            false,
        ));
        self.label(
            self.rect(0., h * 0.51, w, h * 0.20),
            "Position unavailable",
            0.82,
            t.secondary,
        );
        for (j, (text, action, enabled)) in [
            ("Previous", Action::Track(-1), reading.previous),
            (
                if reading.playing { "Pause" } else { "Play" },
                Action::Media,
                reading.toggle,
            ),
            ("Next", Action::Track(1), reading.next),
        ]
        .into_iter()
        .enumerate()
        {
            let cw = (w + 8.) / 3.;
            let rect = self.rect(j as f32 * cw, h * 0.75, cw - 8., h * 0.25);
            if enabled {
                self.button(rect, action, text, j == 1 && reading.playing);
            } else {
                self.label(rect, text, 0.94, t.secondary);
            }
        }
    }
    pub(super) fn media(&mut self, m: &Snapshot) {
        let (w, h) = (self.width, self.height);
        let t = self.theme;
        if let Some(reading) = &m.live_media {
            self.live_media(reading);
            return;
        }
        if m.empty {
            self.label(self.rect(0., 0., w, h), "No media playing", 1., t.secondary);
            return;
        }
        let d = h.min(w * 0.42) * 0.50;
        let (title, artist, path) = m.tracks[m.track];
        let title = if title.is_empty() {
            "Unknown track"
        } else {
            title
        };
        let artist = if artist.is_empty() {
            "Unknown artist"
        } else {
            artist
        };
        self.image(self.rect(0., 0., d, d), path.into());
        let size = t.size as f32 * self.canvas.scale;
        self.scene.paint.push(Paint::Flow(
            self.rect(d + 8., 0., w - d - 8., d * 0.56),
            title.into(),
            size * 1.08,
            t.foreground,
            true,
        ));
        self.scene.paint.push(Paint::Flow(
            self.rect(d + 8., d * 0.56, w - d - 8., d * 0.38),
            artist.into(),
            size * 0.91,
            t.secondary,
            false,
        ));

        let y = h * 0.51;
        self.label(
            self.rect(0., y, 48., h * 0.2),
            &format!("{}:{:02}", m.seconds / 60, m.seconds % 60),
            0.82,
            t.secondary,
        );
        self.slider(
            self.rect(54., y, w - 108., h * 0.20),
            m.seconds,
            180,
            Action::Seek,
        );
        self.label(
            self.rect(w - 48., y, 48., h * 0.2),
            "3:00",
            0.82,
            t.secondary,
        );
        for (j, (text, a)) in [
            ("Previous", Action::Track(-1)),
            (if m.playing { "Pause" } else { "Play" }, Action::Media),
            ("Next", Action::Track(1)),
        ]
        .into_iter()
        .enumerate()
        {
            let cw = (w + 8.) / 3.;
            self.button(
                self.rect(j as f32 * cw, h * 0.75, cw - 8., h * 0.25),
                a,
                text,
                j == 1 && m.playing,
            );
        }
    }
}
