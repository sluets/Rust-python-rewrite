//! Song-title formatting for the live media bar.
#![forbid(unsafe_code)]
use super::Reading;

impl Reading {
    pub fn bar_title(&self, max_title_chars: u32) -> String {
        if self.owner.is_empty() || self.stopped {
            return String::new();
        }
        let title = if self.title.is_empty() {
            "Unknown track"
        } else {
            &self.title
        };
        let title = if max_title_chars > 0
            && let Some((index, _)) = title.char_indices().nth(max_title_chars as usize)
        {
            format!("{}…", &title[..index])
        } else {
            title.into()
        };
        if self.artist.is_empty() {
            title
        } else {
            format!("{} - {title}", self.artist)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_format_respects_character_limit() {
        let reading = Reading {
            owner: ":1.42".into(),
            title: "Café 月".into(),
            artist: "Artist".into(),
            ..Default::default()
        };
        assert_eq!(reading.bar_title(4), "Artist - Café…");
        assert_eq!(reading.bar_title(0), "Artist - Café 月");
        assert_eq!(Reading::default().bar_title(0), "");
        assert_eq!(
            Reading {
                stopped: true,
                ..reading
            }
            .bar_title(0),
            ""
        );
    }
}
