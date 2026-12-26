#![forbid(unsafe_code)]
#[cfg(test)]
use crate::mock::MockProvider;
use crate::{
    config::*,
    layout::*,
    state::{Action, Snapshot},
    widgets::*,
};
#[cfg(test)]
use std::fs;
/// Platform IDs are translated once, at the Wayland boundary.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SurfaceKind {
    Lab,
    Bar,
    Tooltip,
    Preview(usize),
}
impl SurfaceKind {
    pub fn theme(self, c: &Config) -> &Theme {
        match self {
            Self::Bar => &c.theme,
            Self::Tooltip => &c.views[6].1,
            Self::Lab => &c.views[10].1,
            Self::Preview(i) => &c.views[i].1,
        }
    }
    pub fn build(
        self,
        view: &View<'_>,
        (w, h): (f32, f32),
        measure: impl FnMut(&str, f32, &str, bool) -> f32,
    ) -> Scene {
        match self {
            Self::Bar => view.bar(w, h, measure),
            Self::Tooltip => Scene::frame(w, h, self.theme(view.config)),
            Self::Lab => view.lab(w, h),
            Self::Preview(i) => view.preview(i, w, h),
        }
    }
    /// Press and hover already dirty the originating surface. Only schedule
    /// additional work for views that display the changed snapshot fields.
    pub fn affected_by(self, action: Action) -> bool {
        use Action::*;
        match action {
            Calc(_) => self == Self::Preview(8),
            Time(_) | Tick => self == Self::Preview(9),
            Music(_) | Theme(_) | LabPage(_) | ScrollSamples(_) | SampleChoice(_) | RunMotion
            | Round | Fade | Reset => self == Self::Lab,
            Choose(0, _) => self == Self::Lab,
            MoveWindow(_) | FavoriteApp(_) | HideApp(_) | ToggleHiddenApps => false,
            MarkWindow(_) => self == Self::Preview(0),
            LivePower(_) => self == Self::Preview(3),
            WallpaperOutput(_) | WallpaperApply(_) => self == Self::Preview(1),
            Choose(i, _) => self == Self::Preview(i),
            Toggle(3) | Close(3) | Power => matches!(self, Self::Lab | Self::Bar),

            Seek(_) | MediaVolume(_) | MediaQuit => self == Self::Preview(5),
            Media | Track(_) => matches!(self, Self::Bar | Self::Preview(5)),
            Level(_) => matches!(self, Self::Bar | Self::Preview(6)),
            Month(_) => self == Self::Preview(4),
            Menu(_) | HighlightCommand(_) | Command(_) => self == Self::Preview(6),
            TrayActivate(_)
            | TrayBarItem(_)
            | TrayDedicated(_)
            | TrayContext(_)
            | TraySecondary(_)
            | TrayScroll(_, _)
            | TrayMenuRow(_, _)
            | TrayMenuBack(_)
            | TrayMenuClose => matches!(self, Self::Bar | Self::Preview(6)),
            TrayPage(_) | SoundVolume(_) | SoundMute | SoundSelect(_) | SoundMixer
            | SoundScroll(_) => self == Self::Preview(6),
            Dismiss(_) | Replay => self == Self::Preview(7),
            NotificationDismiss(_) | NotificationInvoke(_, _) => self == Self::Preview(2),
            Toggle(6) | Close(6) => matches!(self, Self::Bar | Self::Lab),
            Toggle(_) | Close(_) => self == Self::Lab,
            Workspace(_) | LiveWorkspace(_) | Clock => self == Self::Bar,
            Network | Bluetooth | Volume => false,
        }
    }
}
#[derive(Clone, Copy)]
pub struct View<'a> {
    pub config: &'a Config,
    pub model: &'a Snapshot,
    pub hover: Option<Action>,
    pub pressed: Option<Action>,
}
impl View<'_> {
    fn pointer(&self) -> Pointer {
        Pointer {
            hover: self.hover,
            pressed: self.pressed,
        }
    }
}
mod bar;
pub(crate) use bar::{BAR_ICON_FONT, utility_icon};
mod panels;
mod playground;
mod previews;
pub const NAMES: [&str; 10] = [
    "Launcher",
    "Wallpaper picker",
    "Notifications",
    "Power menu",
    "Clock",
    "Media",
    "Tray",
    "Notification burst",
    "Calculator",
    "Timer",
];
#[cfg(test)]
mod tests;

#[cfg(test)]
mod configuration_tests;
#[cfg(test)]
#[test]
fn baseline_targets() {
    let mut report = String::new();
    let mut c = Config::fixture();
    let model = MockProvider::default();
    for close in [false, true] {
        for (l, _) in &mut c.views {
            l.show_close = close;
            l.title = close;
        }
        let v = View {
            config: &c,
            model: model.snapshot(),
            hover: None,
            pressed: None,
        };
        for (w, h) in [(320., 180.), (780., 560.), (1366., 768.), (2560., 1440.)] {
            let mut scenes = vec![
                v.lab(w, h),
                v.bar(w, 38., |text, size, _, _| {
                    text.chars().count() as f32 * size * 0.5
                }),
            ];
            for i in 0..4 {
                scenes.push(v.preview(i, w, h));
            }
            for (idx, scene) in scenes.into_iter().enumerate() {
                if matches!(idx, 0 | 4 | 5) {
                    continue;
                }
                report.push_str(&format!("{:?}\n", scene.hits));
            }
        }
    }
    // Playground, notification dismissal and power now have new targets.
    let old = include_str!("../tests/dev4c-targets.txt")
        .lines()
        .enumerate()
        .filter(|(i, _)| matches!(i % 6, 1..=3))
        .map(|(_, s)| format!("{s}\n"))
        .collect::<String>();
    assert_eq!(report, old);
}

#[cfg(test)]
mod scenario_tests;
