//! Application contract. No windowing, graphics or configuration types.
#![forbid(unsafe_code)]
use std::time::Instant;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Workspace(u8),
    Media,
    Network,
    Bluetooth,
    Volume,
    Clock,
    Power,
    Toggle(usize),
    Close(usize),
    Choose(usize, usize),
    Round,
    Fade,
    Reset,
}
pub struct Snapshot {
    pub search: crate::input::Search,
    pub workspaces: Vec<u8>,
    pub wallpapers: Vec<String>,
    pub first_wall_row: usize,
    pub artwork: String,
    pub apps: Vec<(String, String)>,
    pub power: Vec<(String, String)>,
    pub notification: (String, String),
    pub media: [String; 2],
    pub clock: [String; 2],
    pub volume: String,
    pub workspace: u8,
    pub playing: bool,
    pub date: bool,
    pub open: [bool; 4],
    pub selected: [usize; 4],
    pub round: bool,
    pub fade: bool,
    pub(crate) start: Instant,
    pub from: f32,
}
impl Snapshot {
    pub fn samples(&self) -> String {
        format!("circle={} faded={}", self.round, self.fade)
    }
    pub fn progress(&self, animation_ms: u32) -> f32 {
        if animation_ms == 0 {
            return self.round as u8 as f32;
        }
        let u = (self.start.elapsed().as_secs_f32() * 1000. / animation_ms.max(1) as f32).min(1.);
        let target = self.round as u8 as f32;
        target + (self.from - target) * (1. - u).powi(3)
    }
}
