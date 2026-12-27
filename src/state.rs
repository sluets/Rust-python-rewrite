//! Application contract. No windowing, graphics or configuration types.
#![forbid(unsafe_code)]
use crate::motion::Transition;
use std::time::Instant;
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum WorkspaceKey {
    Id(i64),
    Address(u64),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Theme(crate::editor::Control),
    Music(crate::music::Action),
    Calc(char),
    Time(crate::tools::Tool),
    Tick,
    Workspace(u8),
    LiveWorkspace(WorkspaceKey),
    Media,
    Network,
    Bluetooth,
    Volume,
    SoundVolume(u8),
    SoundMute,
    SoundSelect(u32),
    SoundMixer,
    SoundScroll(isize),
    Clock,
    Power,
    LivePower(crate::power::Choice),
    Toggle(usize),
    Close(usize),
    Choose(usize, usize),
    WallpaperOutput(usize),
    WallpaperApply(usize),
    MoveWindow(usize),
    FavoriteApp(usize),
    HideApp(usize),
    ToggleHiddenApps,
    MarkWindow(usize),
    Month(i32),
    Track(i32),
    Seek(u8),
    MediaVolume(u8),
    MediaQuit,
    Level(u8),
    Menu(Option<usize>),
    HighlightCommand(usize),
    Command(usize),
    TrayActivate(u64),
    TrayBarItem(u64),
    TrayDedicated(u64),
    TrayContext(u64),
    TraySecondary(u64),
    TrayScroll(u64, i32),
    TrayMenuRow(u64, i32),
    TrayMenuBack(u64),
    TrayMenuClose,
    TrayPage(isize),
    Dismiss(usize),
    NotificationDismiss(u64),
    NotificationInvoke(u64, usize),
    Replay,
    LabPage(usize),
    ScrollSamples(isize),
    SampleChoice(usize),
    RunMotion,
    Round,
    Fade,
    Reset,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LauncherSource {
    Demo,
    Windows,
    Installed,
}

pub struct Snapshot {
    pub calc: crate::tools::Calculator,
    pub timer: crate::tools::TimeTools,
    pub timer_notice: Option<(&'static str, String)>,
    pub timer_notice_revision: u64,
    pub search: crate::input::Search,
    pub workspaces: Vec<u8>,
    pub wallpapers: Vec<String>,
    pub first_wall_row: usize,
    pub live_wallpaper: Option<crate::wallpaper::ViewState>,
    pub artwork: String,
    pub apps: Vec<(String, String)>,
    pub desktop_icons: Vec<Option<String>>,
    pub website_row: Option<usize>,
    pub launcher_source: LauncherSource,
    pub hidden_apps_only: bool,
    pub window_move_destination: Option<String>,
    pub marked_windows: std::collections::BTreeSet<usize>,
    pub power: Vec<(String, String)>,
    pub live_power: Option<crate::power::ViewState>,
    pub notification: (String, String),
    pub live_notification: Option<crate::notifications::Notice>,
    pub notification_text: crate::notifications::NotificationText,
    pub clock: crate::clock::Reading,
    pub volume: String,
    pub workspace: u8,
    pub playing: bool,
    pub live_media: Option<crate::media::Reading>,
    pub(crate) seek_preview: Option<crate::media::SeekPreview>,
    pub live_title: crate::motion::TextReplacement,
    pub date: bool,
    pub tray: Vec<(&'static str, &'static str)>,
    pub live_audio: Option<crate::audio::Snapshot>,
    pub volume_icons: Option<crate::audio::VolumeIcons>,
    pub sound_open: bool,
    pub sound_scroll: usize,
    pub live_tray: Option<crate::tray::Snapshot>,
    pub tray_page: usize,
    pub tray_menu_scroll: usize,
    pub tray_direct: Option<(u64, u64)>,
    pub tray_request: u64,
    pub tracks: [(&'static str, &'static str, &'static str); 3],
    pub notifications: [(&'static str, &'static str, &'static str); 3],
    pub month: i32,
    pub track: usize,
    pub seconds: u8,
    pub level: u8,
    pub menu: Option<usize>,
    pub highlighted: Option<usize>,
    pub status: String,
    pub cards: [bool; 3],
    pub expires: Option<Instant>,
    pub beat: Option<Instant>,
    pub open: [bool; 10],
    pub selected: [usize; 4],
    pub round: bool,
    pub fade: bool,
    pub rounding: Transition,
    pub alpha: Transition,
    pub switches: [Transition; 8],
    pub card_motion: [Transition; 3],
    pub page: usize,
    pub scroll: usize,
    pub sample_on: bool,
    pub motion_start: Option<Instant>,
    pub empty: bool,
}
impl Snapshot {
    pub fn samples(&self) -> String {
        format!("circle={} faded={}", self.round, self.fade)
    }
    pub fn media_position(&self, now: Instant) -> Option<u64> {
        self.seek_preview
            .map(|preview| preview.target)
            .or_else(|| self.live_media.as_ref()?.position_at(now))
    }
    pub fn deadline(&self) -> Option<Instant> {
        self.beat
            .into_iter()
            .chain(self.expires)
            .chain(self.timer.tick)
            .chain(self.live_title.deadline())
            .chain(self.seek_preview.map(|preview| preview.deadline))
            .chain(self.notification_text.deadline())
            .min()
    }
}
