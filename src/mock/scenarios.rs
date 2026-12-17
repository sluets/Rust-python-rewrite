use super::*;

impl MockProvider {
    // Returns the demo previews to show. Explicit --app choices take precedence.
    pub fn scenario(&mut self, name: &str) -> Result<&'static [usize], String> {
        let s = &mut self.0;
        match name {
            "normal" => Ok(&[]),
            "empty" => {
                s.empty = true;
                s.playing = false;
                s.cards = [false; 3];
                s.card_motion = [Transition::fixed(0.); 3];
                s.apps.clear();
                Ok(&[0, 5, 7])
            }
            "crowded" => {
                s.workspaces = (1..=20).collect();
                s.tray.extend([
                    ("Audio", "Audio"),
                    ("Web", "Browser"),
                    ("Archive", "Archive"),
                    ("Video", "Video"),
                    ("Games", "Games"),
                    ("System", "System"),
                ]);
                Ok(&[6])
            }
            "long-text" => {
                s.apps[0].0 = "A launcher entry with a very long display name — 日本語 • Åß".into();
                s.notification = (
                    "A notification with a much longer title than the available width".into(),
                    "Art, metadata and overflow • long text test".into(),
                );
                self.activate(Action::Track(1), 0);
                Ok(&[0, 2, 5])
            }
            "burst" => Ok(&[7]),
            "wallpaper" => Ok(&[1]),
            "animation" => {
                s.page = 2;
                s.motion_start = Some(Instant::now());
                Ok(&[7])
            }
            _ => Err(format!("Unknown scenario {name}. See --help")),
        }
    }
}
