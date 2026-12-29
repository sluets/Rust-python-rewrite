# Shell Lab · Rev 0.2-dev16

[File guide](docs/FILE_GUIDE.md) · [Current checklist](shell_refinement_and_hardening.md) · [Verification results](FEATURES.md)

Native Rust desktop shell for Arch Linux and Hyprland. The laptop is running the live shell, and the user approved its current appearance and operation. The opt-in live bar uses live workspaces, local time, MPRIS playback, native StatusNotifier menus and audio controls. The resident shell hosts notifications and the live desktop utilities in one process. The standalone modes remain available for isolated testing. The graphical demo can run alongside the Python shell. Two reserving bars can stack.

The live bar draws Wi-Fi and Bluetooth as JetBrainsMono Nerd Font Propo glyphs. When `nm-applet` or `blueman` registers a StatusNotifier item, left- or right-click opens its native menu directly beneath the glyph. When either item is unavailable, the same button opens Kitty/nmtui or `blueman-manager`. Set `utility_glyphs = false` in bar.toml to show the service-provided status artwork instead. Left-click Volume opens a native dropdown with the current output volume, mute and default output device selection. Right-click Volume or use the mixer button to open `pavucontrol`. The audio dropdown follows PulseAudio-compatible server events. The optional installed utilities run independently of the bar, with launch failures reported in the terminal and through the active notification service. Demo buttons remain simulated.

## Reopening shell utilities

Each shell launch mode has one owner per Wayland session. Reopen a utility from a keybinding, the launcher or its command to bring the existing window to the focused monitor’s active regular workspace. Its state stays with the window. Reopening on the same workspace focuses it. The demo and simulated modes have their own identities.

With a resident host, the existing commands for Applications, Windows, Calculator, Wallpapers, Theme, Timer and Power send local requests to the host. Launcher and window switcher can remain open together. The control socket is scoped to the Wayland session, checks peer credentials and accepts bounded requests. An acknowledgment confirms queue admission. Music, the playground and the demo have independent lifetimes. Explicit launcher profiling, bookmark and cache-rebuild options use a fresh process. The standalone bar still owns Timer and the live power menu.

## Read-only Hyprland snapshots

Run either command inside your Hyprland session after building.

```sh
./run.sh --hyprland-monitors
./run.sh --hyprland-workspaces
```

Each command prints the compositor's JSON response and exits without opening a window. These snapshots may include monitor identifiers and window titles.

```sh
./run.sh --app live-bar
```

Every live bar lists all regular workspaces across all outputs in the same order. All bars highlight the workspace on the globally focused monitor, matching the Python bar. Left-click a regular workspace label to focus it through Hyprland's Lua dispatcher. The highlight updates from Hyprland events, whether you switch by clicking or using a shortcut. Special workspaces appear as indicators and still use your Hyprland shortcuts.

The live clock shows local time and updates at each minute boundary. Left-click it to open the calendar with today's date highlighted. Right-click toggles the date beside the time. The existing month arrows let you browse other months. Use `./run.sh --app bar` or `./run.sh --demo` for the fixed demo date and simulated workspaces. Set `reserve_space = false` in an isolated test config if you do not want the test bar to reserve space alongside an existing bar.

## Toggle the focused monitor's bar

For a windowed game or other full-output layout, run `./run.sh --toggle-bar`. The resident bar removes its layer surface on the focused Hyprland output, releasing the reserved space and closing menus anchored to that bar. Press the shortcut again on the same output to create the bar with the current configuration. Other outputs, live service caches and resident time tools keep running. Visibility resets when the bar restarts or an output is disconnected.

Home PC Hyprland Lua binding:

```lua
hl.bind(mainMod .. " + B", hl.dsp.exec_cmd(
    "~/Rust-python-rewrite/run.sh --toggle-bar"
))
```

## Per-application interface scaling

Each application's TOML file has a top-level `scale` value. The default is `1.0`; `1.25` increases the entire interface by 25%, and `0.9` reduces it by 10%. The supported range is 0.5–2.0. Window dimensions, typography, icons, spacing, borders, margins and input targets scale together. The original measurements in the file stay in base logical pixels. This setting is independent of the compositor's monitor scale.

For example, set `scale = 1.25` in `config/launcher.toml`, `config/wallpaper.toml`, `config/power.toml` or any of the other view files. `config/bar.toml` has its own scale, including the bar height and reserved space. Clock, media and tray dropdowns use their own settings. The existing `config/playground.toml` also exposes `music_scale` and `editor_scale` for the music player and theme editor. If omitted, they inherit the playground scale.

Settings reload live. Floating Hyprland windows receive their scaled preferred size on a scale change; tiled and fullscreen windows use the compositor's available dimensions. Existing TOML files without the option continue to use 1.0. The shell follows replacement config directories. A failed reload reports the error in the terminal and keeps the last valid settings.

## Restarting the running shell

The repository startup helper launches `--app live-shell` by default. The host owns both bars, the tray watcher and the notification service. The home PC uses this mode. The laptop startup callback defers launch by 1500 ms to allow the monitor policy to settle. Fresh login still needs verification on both machines.

```lua
hl.exec_cmd(os.getenv("HOME") .. "/Rust-python-rewrite/start-rust-shell.sh")
```

The laptop startup callback uses:

```lua
hl.timer(function()
    hl.exec_cmd(os.getenv("HOME") .. "/Rust_rewrite/start-rust-shell.sh")
end, { timeout = 1500, type = "oneshot" })
```

Use `./restart.sh --stop` before rebuilding. After validation, `./restart.sh` or `./restart.sh host` launches the combined shell through Hyprland. The `bar` and `notifications` arguments restart the whole host when it is active. Use `./restart.sh separate` to switch to the two-service setup. Restarting the host closes its windows and clears session-local time tools. Logs stay in `target/`, including `target/live-shell.log` for the combined host. The helper does not build the binary.

## Live media

Start a music player that exports MPRIS on the session bus, then run `./run.sh --app live-bar`. The bar updates playback status and track metadata on MPRIS PropertiesChanged signals and discovers players on NameOwnerChanged. Left-click the media module to open its panel and right-click for play/pause with the default button configuration. The panel offers Previous, Play/Pause, Next and individual player volume when the selected player supports them. Moving the volume slider changes the player volume during the drag. Shell Lab Music also offers Quit, which closes its resident process. Playing Spotify takes preference when available. Otherwise a currently selected playing player stays selected. If it stops and another player is playing, the first alphabetically named playing player takes precedence. If all eligible players are paused, keep the selected player when available. Discovery excludes Firefox and other recognized browser names before applying the eight-player limit. The live media module disappears when no eligible player is playing or paused, freeing its width and click area. Paused music remains available to resume. MPRIS does not reliably identify the type of media, so filtering uses the application portion of the service name.

The Rust worker uses persistent native GIO D-Bus proxies and their cached properties. There is no periodic service polling. The shipped master themes use a base font size of 20 logical pixels. The live bar retains the artist and track title while paused and displays a Material play or pause glyph to its right using JetBrainsMono Nerd Font Propo, separated from the label by the width of two spaces in the media font. The glyphs have an independent vertical adjustment of two logical pixels at the 18-pixel media font size to align their visible centers with the title. The status glyphs reserve a common width so switching playback state keeps the title and click target steady. Playing track changes use the Python bar's title animation: every 10 ms the next Unicode character of the new artist/title replaces the old text at that position, until the old suffix is gone. Both bars share one sampled title. An interrupted change starts from the text currently shown. Set theme animation_ms to 0 to disable it. The media panel continues to display the latest metadata immediately. It targets the unique D-Bus owner displayed by the bar and never requests service activation. The dropdown shows album artwork, the elapsed time and track duration when available. Drag or click the seek slider to request a position on release if the player advertises seeking. Playback position advances from a monotonic timestamp while playing. Position is sampled once on discovery, track/playback/rate changes, panel opening and a successful seek, then corrected by Seeked events. While open and playing, the panel schedules progress frames at whole-second playback boundaries using the cached position and rate. It makes no periodic D-Bus queries. Missing data shows a placeholder and unsupported seeking is disabled. Local file artwork is decoded read-only using the existing bounded image worker. `--app bar`, `--app media` and `--demo` retain the simulated GUI. The private Python fixture is optional and used only for testing. AMD dual-output live checks and the user's screenshots confirmed bar visual parity, MPRIS title timing and responsive track changes against the Python bar. The media dropdown has been rendered with actual Tauon artwork and position. The isolated Spotify fixture verified seek release and recovery after player loss. A small live Spotify seek and short timing samples were verified on AMD. The user confirmed the seek slider on the home desktop. The timing follow-up used an isolated build. [Desktop results](FEATURES.md#home-desktop-controls-and-spotify-timing--27-december-2026) The native Music Player now exports the same MPRIS interface; external players remain available.

### Spotify artwork and track notifications

The live bar accepts Spotify’s unsigned microsecond duration and validates string track IDs as D-Bus object paths before enabling seeking. For the selected Spotify player, the bar requests the cover from `https://i.scdn.co/image/` using the existing system curl. This sends the image ID to Spotify’s CDN even with the dropdown closed. Set `SHELL_LAB_NO_SPOTIFY_ART=1` in the bar environment to disable these requests. Other remote URLs are ignored.

The bar sends a track notification with the artist, title and available cover through the active desktop notification service. A missing cover falls back to a themed icon. The Rust daemon removes Spotify’s Skip action and waits up to one second for the bar’s artwork card before showing the native text fallback. The notification daemon’s `show_art` setting controls display of the image.

## Live system tray

`./run.sh --app live-bar` starts the native StatusNotifier host. It acquires `org.kde.StatusNotifierWatcher` when available, or registers the host with the existing watcher and discovers its registered items. Registration, owner changes, icon/status signals and menu layout signals drive refreshes. There is no periodic query loop. All remaining visible items appear individually in the tray group, which grows with the number of items. The NetworkManager and Blueman items use their dedicated modules when configured and are excluded from the tray group. Removing a dedicated module returns its item to the tray. Passive items are hidden and attention icons take precedence when supplied. The existing `original`, `monochrome` and `accent` color modes work with named icons and network-order ARGB pixmaps.

Each tray item uses **Bar effects → Hover**. Tray icons use [tray] icon_size at rest and [hover] utility_size on hover, capped by the available bar height. With [brackets] reserve_space = false, only the hovered item adds bracket space. Neighboring items shift to accommodate the expanded target. Set reserve_space = true to keep bracket space at rest. Monochrome and accent icons use the hover text color. Original artwork keeps its colors except with Text only, which uses the hover text color as its feedback.

Left-click or right-click any tray icon directly in the bar to open its native DBusMenu, with fallback to the item's ContextMenu method when it has no readable menu. Click the same icon again to close its menu, or click another icon to switch menus. Middle-click sends SecondaryActivate and scrolling over an icon sends Scroll. Menu rows respect enabled, visible, separator, submenu and toggle properties. Native menus expand to show all rows and scroll only when they exceed the available display height. They stay open when keyboard or pointer focus leaves. Click outside an anchored menu, click its module again, use the close button or press Escape while focused to dismiss. Clicking another module can switch menus. The first desktop click outside an anchored menu is consumed by its temporary dismissal surface. Submenus retain their application-defined navigation. Tab, arrow keys, Enter and Escape work in the menu. All live tray menus and the sound dropdown use the width and Y offset from `config/tray.toml` with a content-driven height, centered under the actual icon and clamped to its output. StatusNotifier overlay artwork appears as a small badge at the lower-right of the item icon and follows the tray color mode. Hover over a general or dedicated tray item for 600 ms to see its native tooltip, including supplied text and icon artwork. A title fallback is used for items without tooltip text. Tooltips follow the hovered output geometry, refresh on item signals, dismiss when the pointer leaves or a tray menu opens, and accept no input. Legacy XEmbed clients and menu item artwork remain additional compatibility areas.

`./test.sh --tray` exercises both private-bus watcher ownership and attachment to an existing watcher. `python3 -IB tests/tray_fixture.py --live` renders a short-lived isolated non-reserving tray bar after building. Use `--live-tooltip` to additionally check hover delay, in-place updates and dismissal; that fixture briefly moves and restores the pointer. The permanent demo and `--app tray` continue to display the simulated icons and volume slider.

## Live wallpaper picker

`./run.sh --app wallpapers` opens the native wallpaper gallery for `~/Pictures/Wallpapers`. The picker lists PNG, JPEG and WebP originals in filename order. If `Thumbs` exists, a same-name thumbnail or an unambiguous matching filename stem is used for preview. Missing thumbnails fall back individually to the originals. The picker requests visible images first and then loads the whole preview catalog in the background through the bounded image worker. All catalog previews remain cached in the picker’s GPU textures until it closes, so scrolling back reuses them. The gallery reads the folders and creates no thumbnail files. The footer appears only for an error or an empty collection. Applying a wallpaper leaves the preview grid in place without status text.

Click an image to apply its original at full resolution and keep the picker open. Use arrow keys, Page Up, Page Down, Home and End to navigate. Enter applies the selected image and closes only after the command succeeds. Escape dismisses the picker. On a multi-display setup, choose **All displays** (the default) or the desired output above the grid. The output names follow Wayland output events. An unavailable image or output leaves the picker open with a status message.

The selected image is sent to the existing awww daemon with the selected output when applicable. The optional [awww] table in config/wallpaper.toml controls its transition and scaling options. The default is a random two-second transition at 60 fps. The worker serializes requests and signals completion to the GUI. The client has a 30-second submission timeout, and closing the picker cancels and reaps a pending client. Existing transitions already accepted by the daemon continue. awww retains responsibility for full-resolution background surfaces, transitions and its existing per-output restoration cache. Keep your existing awww startup. The picker uses `hyprshell.wallpapers` as its window class and reuses its existing window on the focused regular workspace.

The resident and standalone pickers use the awww cache under `target/runtime-cache`. At startup and when Wayland announces an output, the resident shell checks awww's current display state if that cache exists. If awww reports black, the shell requests a restore for that output alone. Existing images and other colors stay in place. To restore DP-2 manually from the checkout, run `XDG_CACHE_HOME="$PWD/target/runtime-cache" awww restore --outputs DP-2`.

The `[awww]` settings reload while the gallery is open and are used by the next wallpaper request. For example, set `transition_type = "wipe"`, `transition_angle = 90.0` and `transition_duration = 1.0` for a one-second vertical wipe. The table also exposes transition step, FPS, position, Bézier and wave parameters, Y inversion, resize mode, crop gravity, fill color and filter. Omit the table or individual options to retain the documented defaults. Invalid configuration candidates leave the previous settings active.

Example Hyprland Lua keybind with [window rules](#hyprland-window-rules) applied separately.

```lua
hl.bind(mainMod .. " + W", hl.dsp.exec_cmd(
    "~/Rust_rewrite/run.sh --app wallpapers"
))
```

Use the corresponding repository path at home. `./run.sh --app wallpaper` and the playground retain the original simulated gallery.

## Live power menu

Run `./run.sh --app power-menu` for the four real power controls. The optional `"power"` module in config/bar.toml opens the same controls from the live bar. The existing `--app power` command and demo retain the simulated six-button grid.

- **Shutdown** starts `hyprshutdown --post-cmd "systemctl poweroff"` with a shutdown label.
- **Reboot** starts `hyprshutdown --post-cmd "systemctl reboot"` with a restart label.
- **Exit Hyprland** starts `hyprshutdown` with an exit label. TTY and display-manager sessions use the same command.
- **Screen Off** schedules DPMS off after `screen_off_delay_ms = 3000` in config/power.toml. The menu closes immediately after the timer is accepted. Move the pointer away during the delay; mouse motion or keyboard input can wake the displays afterward. The compositor's runtime wake options are enabled for this session when the action runs. No Hyprland configuration files are changed, and hypridle remains independent.

Use the already installed hyprshutdown on both machines. If starting it fails, the menu displays the error. Power actions run on a request worker and the GUI waits for completion via a wake socket. The Screen Off delay is a compositor-owned one-shot timer. Saving an updated delay in the range 1–60000 milliseconds applies to the next request.

Example laptop keybind:

```lua
hl.bind(mainMod .. " + Escape", hl.dsp.exec_cmd(
    "~/Rust_rewrite/run.sh --app power-menu"
))
```

See [hyprshutdown](https://wiki.hypr.land/hypr-ecosystem/user/hyprshutdown/) and [Hyprland dispatchers](https://wiki.hypr.land/configuring/core/dispatchers/) for the underlying commands.

## Native notification daemon

Run `./run.sh --app notification-daemon` when you are ready to use Shell Lab as the desktop notification service. It listens on the standard session-bus name `org.freedesktop.Notifications` and exits with an error if another daemon owns it. The notification daemon is a separate resident process from the live bar. It opens the native GLES notification overlay only when needed; expiration uses one-shot monotonic deadlines, and the service blocks waiting for D-Bus traffic when idle. Both machines use the repository startup helper. On the home PC, Dunst can handle notifications while the Rust daemon is stopped. The user accepted this fallback pending later removal. [Home service checks](FEATURES.md#home-startup-and-service-ownership--26-december-2026)

The notification card follows `config/notifications.toml` for placement, typography, colors and artwork. It displays one current notification, replacing the previous card immediately while preserving an explicitly replaced notification's ID. Clicking a card dismisses it or invokes its default action; action buttons and an explicit close control are available as applicable. The service supports the standard Notify, CloseNotification, GetCapabilities and GetServerInformation methods, with NotificationClosed and ActionInvoked signals. Timeouts are interpreted in milliseconds. Zero and critical notifications remain until dismissed, explicitly closed or superseded. The default timeout is five seconds. Image hints support RGB/RGBA pixel data, local artwork paths and themed icons. Optional body markup, sound, activation tokens and persistent notification history are outside the current implementation. The demo and `--app notifications` still use simulated data.

When a notification replaces a visible card, the two text lines use the same 10 ms Unicode-character replacement as the live music title. A further notification interrupts the transition from the text already visible. The initial card appears immediately, and the new notification's ID, artwork, action targets and expiration take effect as soon as it arrives. The animation deadline clears when the text settles or the card closes. Set `animation_ms = 0` in the existing `[style]` section of `config/notifications.toml` to disable the transition.

The private protocol test is `./test.sh --notifications`. After building, `python3 -IB tests/notifications_fixture.py --live` displays an isolated, short-lived test notification on Hyprland using a private D-Bus session. It requires local socket access and does not acquire the production notification name.

Run `python3 -IB tests/notifications_fixture.py --stress` for one visible workload on a private daemon. Add `300` to repeat the workload for at least five minutes on the same process. The optional duration accepts 0–1800 seconds and the final workload runs to completion. Each run sends 1,083 requests, verifies 633 close signals and checks compositor layers, RSS, PSS, CPU ticks, threads and file descriptors. The fixture uses a private bus and a dedicated namespace on the active display.

Run `python3 -IB tests/bar_recovery_fixture.py --live` to test a non-reserving bar on each active output. Run `python3 -IB tests/notifications_fixture.py --live-recovery` to test a daemon with an active notification. Both commands use the existing release build, display temporary layers and force only their own test processes to exit before relaunching them. They use private D-Bus sessions and separate instance identities.

Run `python3 -IB tests/audio_recovery_fixture.py --live` after building to check audio loss and recovery on a temporary bar. The test uses the installed PipeWire, pipewire-pulse, pactl and pw-metadata tools with private sockets and two virtual sinks. It checks the original reservations and removes the test layers when finished.

Run `python3 -IB tests/host_fixture.py --live` from a built checkout for an isolated combined-host check. It opens seven visible utilities on the current compositor, exercises a private player, configuration reload and notification, and checks layer and service cleanup. It uses a private session bus and non-reserving test bars.

Run `python3 -IB tests/mpris_stress.py --live` after building to test a private MPRIS player with 5,000 seek signals, 1,000 metadata signals and a delayed position reply. Use `--bursts 5` to repeat the signal burst every five seconds on the same bar. Choose an odd count from 1 through 359 so the final state is playing. The fixture checks both outputs, reports memory, descriptors and media update counts, and tests rendering during a private configuration reload while the player is stalled.

To test the resident daemon directly, run `python3 -IB tests/notifications_stress.py PID` with its actual process ID when the overlay is clear.

## Installed applications

`./run.sh --app applications` searches installed applications and Shell Lab's Calculator, Timer, Music Player, Theme Editor and Playground. Search for `stopwatch` or `alarm` to find Timer. Fuzzy search accepts abbreviations such as `ffx` and a single typo in a sufficiently long word. Exact and prefix matches rank first. Click a row or press Enter to open it. On Hyprland a matching installed app focuses its most recently used window. Escape closes the launcher.

The launcher uses the same row dimensions as the sample launcher. Application names and descriptions occupy one line each, with measured ellipses for long text. The full description remains searchable. See [launcher keyboard shortcuts](docs/LAUNCHER.md) for navigation, favorites, hidden applications, moving existing windows and website shortcuts.

After favorites, the unfiltered list sorts by how often each app was opened from this launcher, then when it was last opened, then by name. Both accepted launches and focus actions count. Search relevance takes priority while typing.

Preferences, app usage and website history save to `.local-archive/launcher/state.sqlite3` using the existing `sqlite3` command and GNU `timeout`. Website history records complete addresses opened from the launcher, including paths and query strings. The launcher still works when SQLite is unavailable. Entries that declare `Terminal=true` open through Kitty. Desktop icons use the `hicolor` theme by default and fall back to letter tiles. Set `SHELL_LAB_ICON_THEME` to choose a different installed theme.

Add `--firefox-bookmarks /absolute/path/to/places.sqlite` to include up to 2,000 of the most recently modified Firefox web bookmarks. The launcher opens the supplied database read-only and sees bookmark changes once Firefox checkpoints them and the launcher is reopened. Search by bookmark title or host and select a result to open it in the default browser.

Use `./run.sh --app windows` to move existing windows or `./run.sh --app launcher` for the simulated launcher. The live application launcher and window switcher have window classes `hyprshell.applications` and `hyprshell.windows`.

For Hyprland Lua keybinds, use the absolute repository path or the shell-expanded home-relative path. The launch script sets its own working directory. The following example uses the laptop repository.

```lua
hl.bind(mainMod .. " + R", hl.dsp.exec_cmd(
    "~/Rust_rewrite/run.sh --app applications"
))
```

On the home PC use the corresponding repository path.

### Hyprland window rules

The keybind starts a short-lived client. The resident process creates the window, so match its Wayland app ID through Hyprland's `class` in a dedicated user-owned Lua file. The home configuration floats and centers all seven utilities. Applications, Windows, Wallpapers and Power retain focus while visible. Calculator, Timer and Theme allow focus changes.

```lua
local allow_focus_change = {
    calculator = true,
    timer = true,
    theme = true,
}

for _, view in ipairs({
    "applications", "windows", "wallpapers", "power",
    "theme", "timer", "calculator",
}) do
    hl.window_rule({
        name = "rust-shell-" .. view,
        match = { class = "^hyprshell[.]" .. view .. "$" },
        float = true,
        center = true,
        stay_focused = not allow_focus_change[view],
    })
end
```

Add one key per focus exception. The simulated launcher and wallpaper picker use the singular classes `hyprshell.launcher` and `hyprshell.wallpaper`. Layer surfaces such as the bar and default notification overlay use layer rules.

For startup diagnostics, add `--profile-startup` to applications, launcher or windows. See the [measurement procedure](docs/LAUNCHER.md#startup-profiling) and [desktop baseline](docs/LAUNCHER.md#desktop-measurements).

## Live timer, stopwatch and alarm

Search for Timer, stopwatch or alarm in the application launcher, or run `./run.sh --app live-timer` from the checkout. The command opens or focuses the existing Timer window owned by the resident live bar. If the live bar is unavailable, it opens the standalone utility. The `--app timer` command is an alias.

Start a countdown, stopwatch or one-shot alarm and close the window. All active statuses appear in the bar's `timer` module (included by default). Click the status to reopen the same controls with their state intact. The bar hides the module when all three tools are idle. Completion and alarm notices go to the session notification daemon, with a local visual card if the delivery fails. The clocks use existing deadlines and do not query desktop services periodically.

The time tools are session-local. Restarting the live bar clears their state. Alarm audio, system wake and persistence across restarts are outside the current implementation.

## Music player

Open `./run.sh --app music` or search for Music Player in the application launcher. The standalone native window imports `~/Music` read-only into a persistent SQLite metadata index, groups tracks by artist/album directory and provides instant cached search and browsing. Refresh checks the collection for changes; unchanged tracks reuse their metadata. The shared theme applies to the single compact library view. Double-click a track, press Enter or right-click and choose Play from here to play the full library or all current search results, optionally shuffled. The active collection is captured when playback starts, and later searches can browse independently. Shuffle can be toggled during playback, preserving the current song and position. When enabled, Next, Previous and automatic advancement follow the randomized order. Disabling shuffle restores library order from the current song. The selection follows the active track whenever it is visible. The two-row footer groups icon-only transport, repeat-current-track, shuffle and live music volume on the left, with artist/title, a wide seekable timeline and elapsed time on the right. The active title uses the same 10 ms character replacement as the media bar and notifications. Starting or changing songs sends artist, title and the available embedded album artwork to the active desktop notification service with its default timeout, even when the player window is closed. Music notifications and the live media dropdown use matching foreground text size and color for the two metadata lines. The transport Play/Pause controls resume the active playback order. The player state persists in `.local-archive/music/library.sqlite3`. Drag the scrollbar to jump through large collections. Playback uses the available FFmpeg PulseAudio output and exposes track metadata, embedded artwork and controls through the bar’s MPRIS dropdown. Close the player window while playing or paused to keep playback active, then reopen from the launcher. The queue cursor and resume position persist. See [the music player guide](docs/MUSIC.md) for controls, scope and remaining work.

## Window switcher

`./run.sh --app windows` opens a searchable list of focusable windows from Hyprland. Each row shows its workspace and application class beside the title. Type part of a title, class, or workspace label, then select a row with the mouse or arrow keys and Enter. Escape dismisses the list. Open rows keep their order, and search and marks follow the same windows as the list changes. The switcher checks that a selected window still exists before requesting focus or moving it.

Enter and a row click focus the existing window on its workspace. **Shift+click** marks or unmarks a row. **Ctrl+click**, **Ctrl+Enter**, and **Move to workspace** move the marked group. If nothing is marked, Ctrl+click moves the clicked row and the other two actions move the highlighted row. Marks survive search changes until you close the picker.

Moves target the regular workspace the picker is currently on. If you send the picker to another workspace, the Move button updates to that destination. The switcher rechecks its location before closing and focuses the last confirmed window after the move.

## Rev 0.1 baseline

The user approved the RC2 GUI as the Rev 0.1 baseline. See the [RC2 review](RC2_REVIEW.md) for the sign-off and archived checklist location. Keep RC2 available for rollback.

## Dev18 visual regression

Run `./run.sh --demo --scenario long-text`. Check the first launcher row, notification and player against [these offscreen examples](docs/dev18-text.png). Resize and restore the launcher. Rows should remain clickable through both lines. On the bar, right-click near the end of a changing track and toggle the clock. Make sure open panels stay fixed. Repeat with `--scenario crowded` for tray and workspace edges.

## First run

Use a writable extracted directory. Keep build and test output inside it. On the home PC the cached Rust 1.90.0 sources are in target/local-cargo. Set a project-local Cargo cache and temporary directory for a manual build. The test script sets these automatically. Do not install or update system packages. Use the pinned toolchain and locked dependency versions. From a terminal in that directory run

```sh
mkdir -p target/local-cargo target/local-tmp
export CARGO_HOME="$PWD/target/local-cargo" TMPDIR="$PWD/target/local-tmp"
./build.sh
./run.sh --demo
```

The playground is a normal xdg toplevel. Hyprland may tile it. Close it with your usual window-close binding to end the entire demo. For bar-only testing, stop the terminal process with Ctrl+C. To roll back, exit and discard the extracted directory. Keep any palette or shared edits you want before discarding this directory.

| Command | Purpose |
|---|---|
| ./run.sh --app theme | Open the native theme editor |
| ./run.sh --app wallpaper | Open only the sample gallery |
| ./run.sh --app wallpapers | Open the live wallpaper picker |
| ./run.sh --app launcher | Open only the mock launcher and exit on dismissal |
| ./run.sh --app playground | Just the playground |
| ./run.sh --app bar | Simulated bars |
| ./run.sh --app live-bar | Live desktop bars |
| ./run.sh --app applications | Installed application launcher |
| ./run.sh --app music | Native music library and playback |
| ./run.sh --app windows | Live window switcher |
| ./run.sh --app notification-daemon | Native notification service |
| ./run.sh --app power-menu | Live power menu |
| ./run.sh --app power | Simulated power grid |
| ./test.sh | Formatting, check, strict Clippy, release tests and release build |
| ./test.sh --offscreen | Also exercise the GUI and tray tint on a Mesa surfaceless EGL pbuffer |
| ./test.sh --mpris | Also run the three isolated private-player control tests |
| ./test.sh --notifications | Also exercise the private notification D-Bus protocol |
| ./test.sh --tray | Also exercise the private StatusNotifier watcher, host and DBusMenu protocol |
| ./test.sh --music-playback | Verify native MPRIS playback, artwork, Spotify selection and silent PulseAudio output |
| ./test.sh --recovery | Also interrupt and restore a private session bus to verify all three native D-Bus workers |
| ./test.sh --egl-recovery | Exercise injected EGL and GL failures with isolated visible Wayland mock surfaces |
| ./run.sh --demo --allow-software | Explicit software diagnostic, unsuitable for performance measurements |

Run `./test.sh --offscreen --mpris --notifications --tray --recovery` for the combined regression suite. The offscreen checks also exercise image-worker initialization failure and disconnection, with placeholders and continued rendering. The MPRIS control tests must run through tests/mpris_fixture.py, which creates a private D-Bus session and sets the required test marker. The recovery fixture replaces only its own private bus and verifies state removal, restored services, stale action rejection and idle behavior. The ignored current-player media panel render and `audio::live_audio_snapshot` are separate read-only tests against the running desktop services. Avoid running all ignored tests together on the desktop session.

Add `--egl-recovery` inside a working Wayland session to run the visible graphics failure fixture. It uses a repository-local test interposer, copied defaults and a non-reserving mock bar with its own namespace. It exercises startup failures, single-surface recovery, shared-context reconstruction and orderly exit during persistent failures.

## Bar menus

In the simulated modes, use `./run.sh --app bar` or `./run.sh --demo`. Left-click the clock, media label or tray to open the matching layer-shell panel on the clicked display. Repeat to close it. Clicking the same module on the other display moves the panel there. Right-click the clock for date/time or media for play/pause. To swap the two clock and media buttons back, set `left_click_menus = false` at the top of config/bar.toml. The tray stays on left-click.

Each menu has independent settings in config/clock.toml, config/media.toml and config/tray.toml. Change the existing top-level entries and save while a panel is open.

```toml
position = "bar"
x_offset = 0
y_offset = 6
```

Media starts at the left bar edge. Clock and the simulated tray start at the right edge. The supplied tray config shifts the simulated tray 150 px left (x_offset = -150). Live tray and sound menus center below their actual clicked icon, use the configured width and Y offset, and size their height to the available content. Tray tooltips have separate `tooltip_x_offset = 0` and `tooltip_y_offset = 6` entries in `config/tray.toml`, relative to the hovered icon. Older configs retain those defaults. Save the file and hover the icon again to see the new placement. Offsets use signed logical pixels. Positive X moves right and positive Y moves down. Negative X moves left and negative Y moves up. X is clamped to the bar bounds. Y is the gap below the bar, so negative values can overlap the bar. Large Y values can put a menu off screen. In bar menu mode the view margin is ignored. In config/bar.toml, the bar margin applies to the top, left and right edges. The bar height is the surface height and the exclusive zone when reserve_space is enabled. The bottom margin is zero and the compositor controls the space between the bar and tiled windows. Test the gap if other reserving panels are running.

When migrating an existing installation, keep the dev16b theme and presets. Add the new keys to the three menu files and change each existing position to "bar". An old position of "window" still requests a normal window. The playground switches and standalone previews retain normal windows when there is no source button. Fixed corner positions use margin plus signed offsets. The notification defaults are unchanged.

For placement diagnostics, `./run.sh --app bar --debug-input` prints the output and layer margins for each opened panel. A reserved bar’s height is already excluded by the compositor. The example images in docs/bar-menus model the default spacing without other reserved surfaces. Generate fresh examples with `mkdir -p target/menus` and `env CAPTURE_MENUS=target/menus ./test.sh --offscreen` using the shipped config.

## Theme editor

Run `./run.sh --app theme` in a separate terminal alongside `./run.sh --demo` from the same build. The native Wayland window uses app ID `hyprshell.theme`. Its default size is 880 × 668 logical pixels. Keep the editor and demo in the same extracted folder to see the demo reload on save.

The shell preview shows workspace numbers and Wi-Fi, Bluetooth and volume glyphs in normal, hovered, selected and pressed states. The samples use the draft palette and current bar overrides, including bracket fonts, hover colors and the pressed gradient. The editor fits the samples into four fixed columns.

The two tabs below the preview stay in place. **Theme colors** opens by default. Choose **Bar effects** to set **Active workspace** and **Hover** independently. Each list opens below its own button. Scroll or use the arrow keys to browse the 13 effects. Enter selects and Escape closes the list. Hover wins while the pointer is over the active workspace. The active style applies to workspace numbers. Hover also applies to the bar's other labeled buttons.

- **Bar default** inherits the existing bracket setting. Choose square, round, curly, angle or vertical bars for a specific pair.
- **No brackets** keeps the usual hover background. **Text only** uses the text color and emphasis alone.
- **Underline**, **Overline**, **Outline**, **Filled background** and **Pill** use the accent color for the line, border or fill.

Each color button shows a swatch and the name of the setting. Select a button to see the hex value beside the RGBA sliders. For a bar color, the status line identifies its source when you select it. Choose a palette swatch to link the color or edit the value directly. For brackets with the bar showing through, choose a bracket style under **Hover** and click **No fill**. This sets the hover background alpha to zero. Filled background and Pill use Accent for the fill. Text only has no background.

**Pressed color** sets the top of the gradient while a bar button is held down. Outline uses it for the pressed fill. Text only hides the press background. Choose **Use default** beside the swatch to clear just the pressed override. The editor then uses `[hover].pressed` in bar.toml when set, otherwise Secondary.

The **Hover** assignment in **Theme colors** is the shared hover text color. The bar uses **Bar effects → Hover text** first, then the `[hover]` text in bar.toml, then the shared hover text. The shipped bar sets its own hover text. **Use bar defaults** clears the draft overrides. The preview updates immediately. Apply writes the working theme and Save as… stores the choices in a preset.

The active configuration is a full working copy in `config/theme.toml`. Each file under `config/themes/` contains its own colors, assignments, gradient, master font, size, opacity, geometry and timing. The theme name records the source. Editing the name alone does not load another preset.

1. Open the name menu and type to search among 36 bundled presets and your own files. Click a row or press Enter to preview it. Use the arrows to browse. The editor reads the active copy and scans `config/themes/` on every launch. Newly added custom TOML presets appear automatically, including Charcoal. Reopen the editor if a file was added while it was open. Nothing is saved by browsing or closing.
2. Select a color assignment on the right. Click a swatch to link it to a named color, or use RGBA and hex to change that assignment alone. To reuse a color, select its assignment, choose **Copy**, select the destination and choose **Paste**. For example, select Background → Copy → Hover → Paste. The editor keeps one RGBA value in memory until you copy another color or close the editor. You can paste it into assignments, bar effects or palette swatches. Border 1 and 2 control the gradient endpoints. Restore undoes the selected change back to the loaded or last saved state.
3. Choose **Edit palette** to edit the actual named swatches. All linked roles in this draft follow the changed color. Press Enter for RRGGBB or RRGGBBAA. Click away to cancel text input.
4. Search installed fonts by typing in the font menu. Choose size (10–32) and opacity (0–100%). The editor checks the resolved bar size when you select a font size. If the bar is too short, the status line shows the required height and the preview retains its last valid appearance. For example, a 38 px bar fits up to 30 px text. A local bar size override can allow a larger master size. Apply validates the entire configuration.
5. Apply as often as you like. Save a reusable preset when ready.

| Action | Result |
|---|---|
| Apply | Atomically replaces only config/theme.toml with a complete validated copy. The shell reloads it. |
| Save as… | Writes a complete preset under config/themes/ without activating it. Enter a name without .toml, using letters, digits, hyphen or underscore. |
| Reload saved | Reads config/theme.toml again, including edits already applied. |
| Reset to preset | Loads the named preset from config/themes into the preview. Choose Apply to restore it to the running shell. |

Repeat either action to confirm discarding unsaved edits.

The editor blocks all bundled names. To overwrite your own preset, type its existing name, press Enter, read the confirmation and press Enter again. Escape cancels. If a target changed on disk, reload or save under a new name. The editor locks the configuration directory during saves and checks the displaced file after an atomic exchange. If it reports a recovery path, inspect that file before retrying. External programs can still write independently. [Conflict handling and limits](docs/CONFIGURATION_AUDIT.md#ownership-and-resolution)

## Presets and manual activation

See [all 36 presets and credits](PRESETS.md) and the [visual index](docs/dev16b-presets.png). The gradients belong to the shell’s own frames. Compositor decorations and per-app overrides are independent.

From the source directory, the following replaces the working copy with Nord. Save wanted edits first.

```sh
cp config/themes/nord.toml config/theme.toml
```

Use the shipped dev16b folder for the complete preset library. Keep your original folder. To import a legacy dev16a customization, copy its theme.toml and referenced palette into a separate scratch copy of the old configuration and run the dev16b binary from that directory with `--app theme`. Save As produces a complete file to copy into the new themes folder under a custom name. The legacy selector remains supported for reading configurations without embedded colors. A complete working copy always uses its embedded colors.

## Dev12 utilities

Use the Launcher switch in the demo. Type `calc` or `timer` and press Enter. Searching for `alarm` or `stopwatch` also finds Timer. Both utilities use the existing process, theme, rendering resources and input handling. There are no extra playground switches. All other applications still log simulated choices.

- **Calculator** supports keyboard input and a clickable keypad. Try `128*4` and Enter. C clears, Backspace removes an input digit, ± changes sign and % divides by 100. Operations run left to right. The upper display retains the complete expression as you enter it, and the result aligns to the right below. Parentheses show accumulated sums or differences before multiplication or division when needed to reflect that evaluation order. It uses floating point and limited display precision. Addition and subtraction normalize residuals within floating-point precision at the operand magnitude, so `0.1 + 0.2 − 0.3` displays zero while genuinely small results remain available in scientific notation.
- **Timer** starts at five minutes. Select 10s for a quick check. Presets and ±1m replace the duration and stop the current countdown. Start, pause, resume or reset it. Close the Timer window with Super+C while the demo stays open. The countdown continues. Click the active bar status to toggle the window. Completion hides the status and displays a click-to-dismiss card in the single notification slot, replacing any current sample there.
- **Stopwatch** counts whole seconds. Lap shows the last three elapsed readings. Stop and restart to resume. Reset clears the readings.
- **Alarm** uses the computer's local clock. Click the time, type `3:30am`, press Enter and click Enable alarm. The next occurrence is used, including tomorrow if that minute has started. You can also type `15:30` or `3:30 PM`. Existing adjustment buttons remain and AM/PM switches half-days. Editing an armed time reschedules it on commit. Disable alarm cancels it.
- **Direct entry** works on all three large displays. Type over the selected value. Enter saves, Escape cancels. Timer and Stopwatch accept seconds, `mm:ss` or `h:mm:ss` up to 23:59:59. A new timer duration stops the countdown. A new stopwatch value stops it and clears laps. Use Start to run from that value.
- **Bar** shows Timer, SW and Alarm together while active, even after closing the utility in demo mode. Paused countdowns stay visible. Stopping the stopwatch or disarming the alarm removes its text. The separate demo clock still shows simulated data.
- **Limits** are one local alarm at a time and a visual notification in the existing shared slot. No audio, system wake or persistence. Leave the demo running. If the system sleeps through an alarm, the event can be processed on resume. Re-arm after changing time zones. The session-only preview is unsuitable for critical reminders.

![Time entry](docs/captures/editing.png)
![Alarm armed](docs/captures/alarm.png)
![All statuses](docs/captures/timer-bar.png)

Run `./run.sh --app calculator` or `./run.sh --app timer`. Standalone mode exits on closing the utility. Use `./run.sh --demo` to test background countdowns with simulated data.

Keep calculator.toml and timer.toml in config. Their app IDs are hyprshell.calculator and hyprshell.timer. If bringing forward a bar.toml, include `"timer"` in modules to expose all three time tools. The shipped bar places it before clock. A timer key in [widths] or [limits] adjusts its width. No configuration changes are required for the defaults.

![Calculator](docs/captures/calculator.png)
![Timer](docs/captures/timer.png)
![Timer completion](docs/captures/timer-done.png)

## Dev10 checks

Start with the shipped settings. For keyboard testing, focus the playground or an ordinary preview window. The bar and noninteractive layer overlays do not request keyboard focus.

- Press Tab or Shift+Tab. The foreground outline marks keyboard focus. The accent outline still marks selection. Enter or Space activates the focused button. Arrow navigation and text input continue to work in the launcher. Tab visits visible controls. Scroll or use the normal navigation keys to reach other results.
- Open Samples. The disabled button is skipped. Try the power grid and the tray. Escape dismisses a tray menu and returns focus to its icon. Tab to the volume or seek slider and use Left or Right to adjust by five units.
- Try the following in the existing [style] section of config/power.toml. To apply globally, use config/theme.toml above [border_gradient]. Each override accepts 0–64 logical pixels. Omitted keys inherit global settings or the existing uniform radius. The shader caps each corner at half the shorter side. Overrides affect outer frames and image quads. Internal controls keep their own radii.

```toml
radius_top_left = 0
radius_top_right = 36
radius_bottom_left = 36
radius_bottom_right = 0
```

![Offscreen focus on Reboot with asymmetric frame](docs/captures/focus.png)

Uncomment the example [limits] section in config/bar.toml or add this table once.

```toml
[limits]
network = [48, 72]
media = [100, 850]
```

The pair is a minimum and maximum in logical pixels, applied after [widths] or auto measurement. The range is 0–3840 with a positive maximum. The flexible space module takes remaining room. Workspace limits apply to each button. On narrow outputs the solver compresses gaps and widths down to the configured minima, then clips excess at the content edge. Choose small minima if the bar needs to fit narrow displays.

Run `./run.sh --demo --debug-input --debug-layout` to check clipped targets, then repeat without overlays. Switch workspaces during playback and burst animation. Pause playback before measuring idle. Whole-window zoom remains optional future work.

## Song titles and tray icons

Run `./run.sh --demo --scenario long-text`. In config/bar.toml, keep `max_title_chars = 0` above all tables to show as much as fits. Set it to 50 to cap just the title at 50 Unicode scalar values, excluding artist and playback marker. The accepted range is 0–4096. For the live media label, `media_font = "Noto Sans Mono"` and `media_font_size = 18` above the tables reproduce the monospaced spacing of the Python bar on the home PC. Omit either setting to inherit the theme. Media font size may be 10–32 within the bar height limit. The popup uses its own available space and can wrap to two lines.

With `media = 0` in [widths], the button follows the wider playback state. To leave more room in the middle, uncomment [limits] and set `media = [100, 850]` for an 850 logical pixel ceiling. For an exact preferred width across tracks, set media in [widths] instead. A narrow row can still reduce it. Media text ends with an ellipsis when constrained.

Edit the existing [tray] in config/bar.toml for the icons on the bar, or config/tray.toml for the simulated tray popup. All values use logical pixels. icon_size (1–128) controls the artwork. icon_padding (0–64) adds space on every side of each icon. gap (0–128) adds space between padded slots. The group scales down together to fit. At bar height 38, keep icon_size plus twice icon_padding at or below 30 for exact sizing. Without [tray], older configs use automatic sizing. Set `icon_color = "original"` within [tray] to preserve app colors, `icon_color = "monochrome"` to use the theme foreground, or `icon_color = "accent"` to use the theme accent. For multitone icons the renderer retains light/dark details using the theme background and chosen color, while single-tone icons use the chosen color directly. The setting reloads live and defaults to original. The live tray uses the same renderer for registered application icons. The independent popup icon style applies to the simulated tray.

![Long title in the bar](docs/captures/gruvbox-long-bar.png)

![Wrapped title in the player](docs/captures/gruvbox-long.png)

## Playground

No Hyprland rules are required. Keep the previous folder for rollback. Your eleven dev8a TOML files remain compatible. All desktop actions and stress data stay simulated.

- **Playground** retains the eight preview switches. Click Square and Alpha, reverse them mid-transition and reset. Each toggle should animate without leaving an idle animation running.
- **Samples** compares regular and bold at three sizes. Check Unicode and emoji fallback, click between the first two state samples and try the disabled third one. Scroll the wheel over the page to move through 72 images, three visible at once. The yellow indicator tracks the viewport.
- **Motion** runs 96 shapes concurrently for 12 times animation_ms. The default is 2.16 seconds. Restart during playback, then leave the pointer still. The page returns to Idle. Pause Media for idle testing and wait for burst expiry.
- In the existing [style] table in config/playground.toml or config/burst.toml set animation_ms from 0 to 2000. Zero disables motion. Omit the key to inherit theme.toml. Burst cards animate when a stack opens, replays, expires or is dismissed. The single notification remains independent.
- In a focused Tray panel, Left and Right cycle icons, Up and Down navigate commands, Enter chooses and Escape dismisses the menu before closing the panel. Commands remain simulated.

### Optional diagnostics

For overnight monitoring run `./run.sh --demo --debug-memory 2>&1 | tee demo-memory.log`. Add `env SHELL_LAB_TRACE=1` before `./run.sh` for frame and ping details. Memory lines include Unix seconds, monotonic elapsed seconds and resident KiB from `/proc/self/status` at startup, roughly every minute and on normal window close. The timer wakes the event loop without scheduling a redraw. A stalled or suspended loop can leave gaps. Ctrl+C can skip the final sample.

```sh
./run.sh --demo --scenario animation --debug-render
./run.sh --app wallpaper --debug-layout --debug-input
./run.sh --demo --scenario crowded
```

Combine the flags or omit them all. Layout outlines paint bounds in cyan. Input marks hit regions in pink, highlights a hovered button in yellow and logs pointer targets and actions. The overlays have no hit regions of their own. Render prints per-surface client time, swap duration, GL draw calls, cached glyphs and loaded images to stderr. The overlay shows the previous frame to avoid forcing a refresh. Its first line starts at zero. The counters include diagnostics. These timings do not measure GPU completion or monitor latency. Turn diagnostics off for normal performance comparisons.

| --scenario | Demo behavior |
|---|---|
| normal | Default playground and bars |
| empty | Launcher, media and burst with empty initial data. Replay can repopulate burst |
| crowded | 20 workspaces and a tray panel with 10 icons |
| long-text | Long launcher entry, notification and track title for clipping checks |
| burst | Start the replayable three-card test. One card expires after six seconds |
| wallpaper | Open the 72-image gallery. Page through it to exceed the 64-slot cache |
| animation | Start Motion and open Burst. The motion run stops automatically |

An explicit `--app` restricts which view opens. Scenarios select simulated startup data. Gallery scrolling, dismissal and workspace changes are manual tests. The demo leaves compositor workspaces and outputs alone.

### Regression checks

The dev8a laptop retest did not repeat the unresponsive warning. The desktop handled disabling one of two displays without duplicate bars. Repeat both checks on the current build. If a stall returns, run `env SHELL_LAB_TRACE=1 ./run.sh --demo` and capture the relevant lines around the warning. Try Media playing and paused, with and without Burst. Return to the workspace and verify repaint. See [the RC2 review](RC2_REVIEW.md) and [verification ledger](FEATURES.md) for evidence and outstanding checks.

## Dependencies

Use rustup with 1.90.0, rustfmt and Clippy, a linker (Arch base-devel), pkgconf, wayland with wayland-client and wayland-egl, libffi, libglvnd with EGL, Mesa and a working GLES 3 driver. Install fonts separately if needed. JetBrains Mono matches the Python CSS. Cosmic Text uses system fallback. The protocol crates supply XML bindings. No GTK, Qt, Vulkan, Quickshell or COSMIC session needed. The shell links the system libxkbcommon.so.0 (Arch package libxkbcommon). The keyboard test reads the US layout from xkeyboard-config. Image decoding uses image 0.25.8 and resvg 0.45.1. No additional system image libraries are required.

Cargo.lock is authoritative. The system backend of wayland-client 0.31.15 supplies the native handles to EGL. wayland-protocols 0.32.13 includes staging fractional scaling and cursor shape with its tablet protocol dependency. wayland-protocols-wlr 0.3.12 supplies layer-shell. Direct EGL and wayland-egl bindings cover a small API. glow 0.16.0 loads GLES entry points, cosmic-text 0.14.2 shapes and rasterizes, serde and toml 0.8 handle configuration. Linux poll and inotify use libc. The optional monitor and workspace queries use native Hyprland IPC.

## Try the GUI

The eight switches open previews. You can also use PWR on the bar. The demo launcher opens either internal utility or logs a simulated external choice. Wallpaper thumbnails come from bundled samples and power actions are simulated. Use the playground switch to dismiss any preview. For normal windows you can also use your compositor close binding. Click the single notification to dismiss it. The current build prints `Shell Lab 0.2.0-dev16`.

### Preview checks

Run `./run.sh --app NAME` with any name below. The matching TOML file lives under config. Everything can also be tested from the demo without changing compositor settings.

| Name | What to try |
|---|---|
| clock | Browse the calendar using the arrows or Left and Right. The simulated date stays at December 16, 2026. Left-click bar time to toggle this view. Right-click toggles the bar date. |
| media | Try Previous, Pause, Next and drag the progress slider. Try the long title and missing metadata. Left-click the bar track to toggle the panel. Right-click toggles playback. The simulated track advances only while this panel is open and playing. |
| tray | Click the pair of icons on the bar to open this panel. Click or right-click one of its four icons. Choose a simulated command, click away inside the panel or press Escape. Focus loss dismisses the menu. Drag the volume slider and check the bar value. |
| notifications | Click the persistent sample to close it. |
| burst | The second of three cards expires after six seconds. Click any card to dismiss it. Replay replaces the stack and resets the timer. Escape when focused or use the playground switch to close. |
| power | Six choices highlight and log a mock action. They never execute a command. |
| wallpaper | Alternate hovering, pressing arrow keys and moving the pointer. Expect exactly one highlighted tile. Enter should match that tile even after paging. |

The four new panels use item_width and item_height for their entire content area. Minimum values are 280×330 for clock, 300×150 for media, 300×222 for tray and 300×270 for burst. The gap setting separates burst cards. Use the supplied dimensions for initial testing.

### Gallery and image checks

Run `./run.sh --app wallpaper`. Scroll through the 72 samples. Click to select and log a path while keeping the grid open. Use arrows, Page Up, Page Down, Home and End to navigate. Enter logs the selection and closes the picker. Escape dismisses it. The desktop wallpaper stays unchanged. Try changing the grid dimensions in config/wallpaper.toml while the last item is selected.

In config/launcher.toml set `enabled = false` under `[icons]` to restore letter tiles. Set it back to true and edit `size = 36` to compare sizes. The 17 demo designs represent categories. Toggle show_art in config/notifications.toml to compare notification layouts.

Only bundled paths are read. Missing images use the fallback until cache eviction or restart. Restart after replacing an asset. TOML reload remains live.

### Launcher check

Run `./run.sh --app launcher` for a single test, or use the Launcher switch in the demo to reopen repeatedly. The mock catalog contains 51 entries. It never scans the desktop or runs a command. The first six entries match dev5.

- Type once the window has keyboard focus. Try `fire`, Down, Enter. Expect `mock launch: Firefox Nightly` in the terminal. A click on the same result uses the same ID. Escape cancels. Reopening starts with an empty query.
- Use Left, Right, Home, End, Backspace and Delete for editing. Ctrl+A selects the full field. Ctrl+U clears it. Ctrl+C copies the query and Ctrl+V pastes single-line text. Search is a case-insensitive name substring. With no matches, Enter leaves the launcher open.
- Hold Up or Down to repeat at the compositor rate. Page Up and Page Down move by the configured number of rows. Scroll the wheel and verify that selection stays visible. With the pointer parked over a result, type or move by keyboard. Mouse selection resumes on motion. Change launcher.toml rows from 6 to 3 and back during a search.
- Move focus away while holding a key. Repeat must stop. Return and verify that the query survives. The normal window relies on compositor focus. In layer mode the launcher requests on-demand keyboard focus with layer-shell v4 and may require a click. Use position = "window" for older layer-shell implementations. Other keyboard-focused previews accept Escape.
- The field uses a steady caret and a 512-byte limit. Editing moves by Unicode scalar, with basic left-to-right caret positioning. Full bidirectional caret layout, mouse caret placement, partial selection, compose sequences, IME and accessibility remain open. Wheel input accumulates vertical axis units into row steps. Check sensitivity with your mouse or touchpad.


## Live configuration

Start with this revision’s config folder. Keep your original copies. Keep the new clock, media, tray and burst files. When carrying forward bar.toml add "tray" to modules if desired. Use the new power and playground heights to fit the extra rows. Run `./run.sh --check-config` to validate the 13 main files and active palette without a Wayland connection. During use, saving a file or renaming one into config triggers a 120 ms debounce. The entire candidate must validate. Errors go to stderr, leaving the previous active configuration and UI intact. Reload only reads TOML files; older running binaries may reject newly introduced options until restarted, and the edited files remain on disk. Keep the directory itself in place.

Edit layout keys above [style] in per-app files. Every [style] section can override individual theme.toml keys. Remove or comment out an override to restore inheritance. Colors use quoted RRGGBB or RRGGBBAA, alpha last. For example, try these lines in the existing launcher [style] section.

```toml
background = "#282828e0"
size = 16
radius = 8
hover = "#8ec07c"
selected = "#fe8019"
```

The hover and selected colors default to secondary and accent. Global keys include font, size (10–32), border (0–6), radius (0–64), animation_ms (0–2000), background, foreground, accent, secondary and panel. Animation timing applies to the playground shape. The live media title retains the Python 10 ms character step when animation is enabled. The bar height must exceed the resolved bar font size by at least 8 pixels.

| File in config/ | Main controls |
|---|---|
| theme.toml | Active working copy including colors, typography, animation and frame defaults |
| themes/*.toml | Complete reusable presets |
| bar.toml | Reorder or remove unique modules. Space absorbs slack. Height up to 100, margin 0–100. gap, workspace_gap, workspace_padding, module_padding and edge_padding accept 0–60. reserve_space defaults to true in the shipped file. Two reserving bars can stack. |
| launcher.toml | Rows 1–6, search_height 24–120, item dimensions for rows, minimum 240×32. show_descriptions toggles app descriptions and expands names when false. icon_text_padding sets the spacing between icons and left-aligned app names (0–96, default 12). [icons] enabled and size 12–96, capped to fit |
| wallpaper.toml | Columns 1–8 and rows 1–6, item dimensions for thumbnails, minimum 80×48 |
| notifications.toml | show_art, text block dimensions minimum 120×40, artwork side follows item_height |
| power.toml | Six demo buttons or four live actions in two rows; screen_off_delay_ms controls the live display-off delay |
| clock.toml | Calendar, minimum content size 280×330 |
| media.toml | Playback controls, minimum content size 300×150 |
| tray.toml | Tray menus, sound panel and tooltip placement, minimum content size 300×222 |
| burst.toml | Simulated notification burst, minimum content size 300×270 |
| calculator.toml | Minimum content size 280×360 |
| timer.toml | Minimum content size 320×260 |
| playground.toml | Cards at least 140×140, switch_height 32–130. Use position = "window". |

See the [configuration audit](docs/CONFIGURATION_AUDIT.md) for parser defaults, per-view consumers, override precedence and reload behavior.

### Shared borders

Either `[border_gradient]` or `[style.border_gradient]` in config/theme.toml sets the outer frame for the bar, launcher, wallpaper picker, notifications, power menu and playground. Use one location per file. The editor keeps the original location. Without a shared table it displays No border gradient and hides both endpoint controls. Save edits for live reload. Each component file can include its own [border_gradient] table with only the fields you want to override. For example, append this to notifications.toml to keep both theme colors and rotate the gradient.

```toml
[border_gradient]
angle = 90
```

Use enabled = false in the local gradient table for a solid accent frame. To let Hyprland supply the entire border, set border = 0 inside the component’s existing [style] table. This leaves the shared theme unchanged. No compositor rules are installed.

When upgrading from dev4b, move your [border_gradient] table from bar.toml to the end of theme.toml to share it. Keeping it in bar.toml preserves the bar override. Without a global table, supply enabled, start and end together for a local gradient.

### Bar sizing and hover

The shipped config/bar.toml sets [hover] workspace_size to 22 and utility_size to 24 logical pixels (range 6–96), with bold enabled. The three live utility buttons use auto width with a 30-pixel minimum under [limits], matching the Python bar's minimum width. This keeps the icons spaced while letting the full-size brackets fit on hover. Workspace emphasis applies on hover or selection. Utility emphasis applies to WiFi, Bluetooth and volume on hover or while their menus are open. General tray icons share the utility hover size and retain their configured icon padding and gap. The theme sets idle text size. The tray uses its own icon_size at rest. The three dedicated utility buttons default to JetBrainsMono Nerd Font Propo glyphs, with Font Awesome Wi-Fi and volume and the Material Bluetooth symbol. The proportional font gives wide icons their full measured width during bracketed hover. Volume retains muted, low, medium and high states from the audio event cache. Wi-Fi and Bluetooth use fixed symbols, with connection details available through native menus and tooltips. Set `utility_glyphs = false` in bar.toml to switch back to service artwork and its tray color mode. This setting reloads live. Other tray icons continue to use their registered artwork. Auto widths follow the rendered content immediately. Fixed widths and limits still constrain growth. To restore dev14 spacing, omit all three emphasis options and set [brackets] reserve_space to true. Older configurations without utility_glyphs use the new glyph default.

Edit config/bar.toml and save to reload. Set top-level `text_y_offset` to a signed logical-pixel adjustment for every bar label, including bracket marks and font-based utility icons. Negative moves text up, positive moves it down. The current config uses -1 for optical centering; zero restores the original position. Button geometry, backgrounds and image-based tray icons retain their positions. Keep gap and padding above all tables. Existing dev3a files work. Copy the desired tables from the shipped file to expose the controls.

- **[border_gradient]** controls the outer frame. Set enabled = true with start and end colors in #RRGGBB or #RRGGBBAA form. The optional angle is an integer in degrees clockwise from left to right. Use 0 for horizontal, 90 for top to bottom and 180 to reverse horizontal. The gradient follows the physical angle, so on a wide thin bar use angles close to 90 for a strong vertical change. Set enabled = false for a solid accent border. The existing border thickness and radius still apply. A thickness of zero hides the frame.
- **[widths]** accepts workspaces (each number), media, tray, network, bluetooth, volume, clock and power. Zero or omitted uses Cosmic Text advances plus bracket slots and twice the relevant padding. A value from 1 to 3840 sets the complete button and pointer width in logical pixels. It overrides padding. Narrow non-media targets shrink type to fit, so start near the natural width. If the row exceeds the output, buttons and gaps compress together. The space module takes any slack.
- **[bar_effects]** in theme.toml or a preset accepts optional `active` and `hover` values of `inherit`, `square`, `round`, `curly`, `angle`, `bars`, `no_brackets`, `underline`, `overline`, `outline`, `fill`, `pill` or `text_only`. The optional `active_text`, `active_color`, `hover_text`, `hover_color`, `hover_background` and `pressed_color` accept palette references or hex colors. A transparent hover background lets the bar frame show through the brackets. Explicit choices override the corresponding bar defaults. Omitted entries inherit the existing bar and theme settings.
- **[brackets]** accepts enabled, font, size (6–96), bold and active color. Omit font to follow the bar font and size to follow its size plus two. Keep the height large enough for the font. The shipped reserve_space = false measures brackets only when visible. Set it to true to keep their slots at rest. This setting is independent of top-level reserve_space, which controls desktop work area.
- **[hover]** applies to every bar button. background falls back to panel, text to the style hover color and brackets to hover text. Optional border draws a one-pixel outline. pressed sets the top of the pressed gradient. Use six or eight hex digits. Explicit hover settings override inherited colors.
- To check media, right-click near the right edge of the playing title twice without moving. The live title and playback status share the same button width while playing and paused. The simulated bar retains its original paused label. Setting media to a positive width locks both to that width.

All eleven view files use logical pixels. width (200–3840) and height (80–2160) set the preferred size. item_width and item_height are capped at 1600 and 800. padding (0–96) is the minimum inset in the design before scaling. gap (0–64) separates items where supported. Clock and media require the field but use their own internal spacing. Content is centered and shrinks proportionally to fit. Extra space stays around the content. Choose a larger surface or smaller items if text is too small. title controls the in-view heading. Previews accept `show_close = true` above [style] to restore × independently of title. Playground has no close button. The option defaults to false when omitted and reloads live. Very large fonts can clip.

### Placement

- `position = "bar"` anchors menus on the clicked display, at a fixed bar edge for clock/media or under the clicked icon for live tray and sound menus. See [Bar menus](#bar-menus).

- `position = "window"` gives Hyprland an ordinary xdg toplevel. The compositor controls its actual dimensions and location. The requested size is used at creation when the compositor leaves it unspecified. Live width and height changes request a new buffer size for floating windows. When the compositor reports tiled, maximized, fullscreen or resizing states, its dimensions win. In tiled mode content still scales to fit. The playground always uses this mode.
- Previews can also use `"center"`, `"top-left"`, `"top-right"`, `"bottom-left"` or `"bottom-right"` for a layer-shell overlay. The compositor chooses the output. Corner placements use margin (0–300). Changing placement between window and overlay recreates the surface while retaining selection. If an overlay covers its switch, enable show_close live to dismiss it. The notification starts at top-right. Without layer-shell, previews fall back to normal windows in playground-only mode.
- The bar namespace is `hyprshell-bar`. Each preview uses `hyprshell.NAME` as the ordinary window app ID and `hyprshell-NAME` as its overlay namespace. NAME matches the TOML filename without its extension. The playground uses `hyprshell.playground`. Notifications and burst start as overlays. Only ordinary windows match the optional rules in docs/hyprshell-example.lua. No rules are loaded automatically.
- Override `app_id`, `window_title` or `namespace` at the top of the view file. The bar accepts only namespace among these keys. IDs and namespaces use ASCII letters, digits, dot, dash and underscore. For example, `app_id = "hyprshell.wallpaper"`. The installed launcher, window switcher and live wallpaper picker use fixed app IDs and titles. The simulated launcher and picker use the configured values. Reopen after changing the ID to reapply initial rules. Layer namespace changes recreate the layer.

### Playground diagnostic

Click anywhere on Square and Alpha. Look for selected borders, a circle, reversed gradient and 15% opacity. Reset restores both samples. If the visible frame stays unchanged, run `env SHELL_LAB_TRACE=1 ./run.sh --app playground` and compare the circle, faded and animating flags with docs/captures/lab.png and after.png. Set animation_ms = 0 in the playground [style] section to skip interpolation. The trace reports client-side state before presentation. It does not prove the compositor displayed a frame.

## Implementation and safety

src/app/wayland.rs handles registry and protocol dispatch; src/app/surface.rs owns surface lifecycle, drawing and reload; src/app/input.rs handles input; src/app/runtime.rs runs the event loop. Each output global gets its own bar. Removed outputs drop their native window before the role and wl_surface. A closed bar stays retired until that output global is replaced. Fractional scale plus viewporter take precedence over integer buffer scaling. src/events.rs waits on Wayland, inotify, image completion, service wake sockets and scheduled utility deadlines with no periodic service polling.

src/ui.rs routes read-only snapshots to the views in src/ui/. The application model retains demo data and live snapshots. Typed live control requests return to the service workers. Shared widgets produce paint commands and hit regions. A flexible row arranges bar modules. The playground scales a three-card layout to the window. src/render.rs batches triangles and clips glyph quads to widget boundaries. A 128-entry shaping cache and one 1024×1024 RGBA8 glyph atlas serve all windows. On atlas exhaustion, pending geometry is submitted before reuse. Coverage and color glyphs share storage with separate shader paths. GLSL uses premultiplied alpha, distance-based edges and vertical gradients.

Production unsafe code is confined to the graphics and platform boundaries in `src/egl.rs`, `src/render.rs`, `src/events.rs`, `src/keyboard.rs`, `src/images.rs` and the native service boundaries in `src/desktop/gio.rs`, `src/media/gio.rs`, `src/tray/gio.rs`, `src/notifications/gio.rs` and `src/audio/pulse.rs`. All EGL/GL operations are single-threaded. The connection outlives the display, each native window retains its display, and the shared context is current before drawing. Eviction deletes image textures while the context is current. EGL failures return diagnostic errors. Recoverable surface failures recreate the affected Wayland role with bounded retry delays. Shared-context failures rebuild EGL and GL resources while preserving the compositor roles and application state. Fatal startup errors, failed rebuilds and rapid repeated context loss exit through normal resource cleanup. Known software renderers are rejected by name unless explicitly allowed. Check the reported driver yourself.

## Validation and limitations

Rev 0.2-dev16 is the accepted live-bar visual baseline. The 26 December launcher clipboard checkpoint passed 208 ordinary tests and four surfaceless GLES tests on Rust 1.90.0. See the [verification ledger](FEATURES.md) for results by build and the [shell checklist](shell_refinement_and_hardening.md) for outstanding checks. The [RC2 review](RC2_REVIEW.md) covers the earlier GUI baseline.

1. Start on the Intel laptop first. Confirm Intel graphics in stderr, crisp small text, aligned clicks, idle CPU and smooth radius transitions. Check the display at native scale and your usual fractional setting.
2. Repeat on the Radeon desktop. Inspect `hyprctl layers` for exactly one hyprshell-bar per enabled monitor. Confirm tiled windows stop below the bar. Toggle reserve_space to compare the work area. Change the module order and height live.
3. Disconnect and reconnect each display. Check both-off recovery separately. Compare idle CPU, RSS and PSS under matched conditions. No performance targets have been certified.

Rev 0.2 adds opt-in desktop features while keeping the demo available. Single-seat mouse and keyboard. Launcher and gallery navigation is implemented. Visible controls support keyboard traversal in focused windows. Fresh-login verification and matched hardware checks remain open. Narrow layouts clip labels. Extreme font sizes can clip samples. Cursor shape depends on compositor support. Older compositors without preferred scale or fractional protocols have limited scaling support. EGL surface and context failure recovery is tested through injected failures; physical GPU reset and overnight validation remain open.

The original active planning documents are preserved under docs/rev0b for context. Historical links there refer to the separate baseline archive. Python code and private assets are intentionally excluded.
