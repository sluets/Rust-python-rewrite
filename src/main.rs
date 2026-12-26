mod app;
mod audio;
mod bar_menu;
mod clock;
mod config;
mod desktop;
mod diagnostics;
mod editor;
mod egl;
mod events;
mod hyprland;
mod images;
mod input;
mod keyboard;
mod layout;
mod media;
mod mock;
mod motion;
mod music;
mod notifications;
mod pacing;
mod power;
mod render;
mod startup;
mod state;
mod tools;
mod tray;
mod ui;
mod wallpaper;
mod widgets;

type Id = u32; // Registry global name for each output. Zero is the playground.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    app::run()
}
