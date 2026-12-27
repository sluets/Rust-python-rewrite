# Shell Lab file guide

Rev 0.2-dev16 · 27 December 2026

The home desktop runs **one resident shell**. Its two bars, notifications and utility windows share a Wayland connection, event loop and renderer. Music runs independently and talks to the bar through MPRIS. The demo uses simulated data. The file manager has its own experimental backend.

Use this guide to find the file that owns a behavior. For current work and test results, see the [hardening checklist](../shell_refinement_and_hardening.md) and [verification ledger](../FEATURES.md).

[Startup](#starting-and-building) · [Settings](#configuration) · [Window handling](#application-and-window-lifetime) · [Views](#views) · [Rendering](#rendering-and-themes) · [Services](#desktop-services-and-tools) · [Launcher](#launcher) · [Music](#playback-and-the-independent-music-player) · [Tests](#tests-and-fixtures) · [File manager](#file-manager)

## Follow a change through the shell

| When you… | Follow these files |
| --- | --- |
| Press Super+R | [run.sh](../run.sh) starts a client. [app/runtime.rs](../src/app/runtime.rs) recognizes `applications`. [app/host.rs](../src/app/host.rs) forwards the request to the resident shell, which opens or focuses the launcher. [desktop.rs](../src/desktop.rs) loads the catalog in the background. |
| Click a tray icon | [ui/bar.rs](../src/ui/bar.rs) assigns the clickable area. [app/wayland.rs](../src/app/wayland.rs) receives the click. [app/actions.rs](../src/app/actions.rs) requests the menu through [tray/gio.rs](../src/tray/gio.rs). [bar_menu.rs](../src/bar_menu.rs) positions it and [ui/panels/tray.rs](../src/ui/panels/tray.rs) draws it. |
| Drag the seek slider | [ui/panels/media.rs](../src/ui/panels/media.rs) draws the slider. [app/actions.rs](../src/app/actions.rs) sends the released value to [media.rs](../src/media.rs). [media/position.rs](../src/media/position.rs) converts it to time and schedules progress from the cached playback clock. |
| Apply a theme | [editor/storage.rs](../src/editor/storage.rs) validates and saves the working copy. [events.rs](../src/events.rs) detects the change. [config.rs](../src/config.rs) reads the files again and [app/surface.rs](../src/app/surface.rs) applies the new settings or keeps the last good configuration. |
| Finish a timer | [tools/timer.rs](../src/tools/timer.rs) tracks the deadline. [mock.rs](../src/mock.rs) updates the shared state. [app/timer.rs](../src/app/timer.rs) sends a notification. [notifications.rs](../src/notifications.rs) manages the card and [ui/previews.rs](../src/ui/previews.rs) draws it. |

## Starting and building

| File | Responsibility |
| --- | --- |
| [start-rust-shell.sh](../start-rust-shell.sh) | Starts the resident host by default and checks for a running session. |
| [restart.sh](../restart.sh) | Stops matching services and asks Hyprland to start replacements. Supports `--stop` and `separate`. |
| [run.sh](../run.sh) | Runs a requested mode from the checkout. Builds if the release binary is missing. |
| [build.sh](../build.sh) | Builds the locked release binary under `target/release/`. |
| [test.sh](../test.sh) | Runs formatting, checks, Clippy, tests, build and configuration validation. Flags select additional fixtures. |
| [Cargo.toml](../Cargo.toml) | Defines the shell package, Rust edition and direct dependencies. |
| [Cargo.lock](../Cargo.lock) | Records the exact dependency versions used by locked builds. |
| [rust-toolchain.toml](../rust-toolchain.toml) | Pins Rust 1.90.0, rustfmt and Clippy. |
| [.gitignore](../.gitignore) | Excludes generated output, local state and downloaded research material. |

## Configuration

The shell reads the shared theme, then the bar and individual views. A local style override can win over a shared color. The music player uses the shared theme before bar overrides. See the [configuration audit](CONFIGURATION_AUDIT.md) for defaults and exceptions.

| File | What to change here |
| --- | --- |
| [config/theme.toml](../config/theme.toml) | Active palette, color assignments, fonts, borders, gradients and animation timing. |
| [config/themes/](../config/themes/) | Preset files. The editor loads a preset into a draft and Apply updates the active theme. |
| [config/bar.toml](../config/bar.toml) | Module order, height, reserved space, button widths, click behavior, tray icons and bar-specific styles. |
| [config/launcher.toml](../config/launcher.toml) | Launcher and switcher dimensions, rows, spacing and description visibility. |
| [config/wallpaper.toml](../config/wallpaper.toml) | Gallery grid and the transition arguments sent to awww. |
| [config/notifications.toml](../config/notifications.toml) | Card placement, dimensions, artwork and style. |
| [config/power.toml](../config/power.toml) | Power menu layout and screen-off delay. |
| [config/clock.toml](../config/clock.toml) | Calendar size, placement and styling. |
| [config/media.toml](../config/media.toml) | Playback dropdown geometry and styling. Bar title settings live in `bar.toml`. |
| [config/tray.toml](../config/tray.toml) | Tray and audio dropdown layout, menu placement and tooltip offsets. |
| [config/burst.toml](../config/burst.toml) | Simulated notification stack in the demo. |
| [config/calculator.toml](../config/calculator.toml) | Calculator window, keypad area and style. |
| [config/timer.toml](../config/timer.toml) | Timer window and control layout. Timekeeping lives in `tools/timer.rs`. |
| [config/playground.toml](../config/playground.toml) | Playground layout and separate scale settings for Music and Theme Editor. |

Hyprland owns floating, centering and focus for ordinary windows. Match their app IDs by class in user-owned rules. The [Lua example](hyprshell-example.lua) is optional. The [home rules](../README.md#hyprland-window-rules) list the current focus exceptions. Bars and overlays use layer namespaces.

## Shell source

Paths below are relative to [src/](../src/). For a misplaced button, start with its view. For a button that looks right but does the wrong thing, trace its action through `app/actions.rs` to the relevant worker.

### Application and window lifetime

| File | Responsibility |
| --- | --- |
| [main.rs](../src/main.rs) | Declares modules and calls the application entry point. |
| [app/mod.rs](../src/app/mod.rs) | Holds shared application state, surface IDs and window identity rules. |
| [app/runtime.rs](../src/app/runtime.rs) | Parses modes, starts workers, handles updates and runs the event loop. |
| [app/host.rs](../src/app/host.rs) | Routes local requests and opens, reuses or closes resident utilities. |
| [app/instance.rs](../src/app/instance.rs) | Claims one owner per mode and session. Forwards duplicate opens. |
| [app/surface.rs](../src/app/surface.rs) | Creates windows and layers, draws frames, reloads settings and handles graphics recovery. |
| [app/wayland.rs](../src/app/wayland.rs) | Receives compositor, output, focus, keyboard and pointer events. |
| [app/input.rs](../src/app/input.rs) | Routes keys, scrolling and pointer movement to the appropriate window. |
| [app/actions.rs](../src/app/actions.rs) | Turns clicks and commands into model changes or service requests. |
| [app/clipboard.rs](../src/app/clipboard.rs) | Handles Wayland copy and paste, including transfer limits and cancellation. |
| [app/dismiss.rs](../src/app/dismiss.rs) | Creates temporary input layers for clicks outside bar menus. |
| [app/tooltip.rs](../src/app/tooltip.rs) | Schedules and positions noninteractive tray tooltips. |
| [app/timer.rs](../src/app/timer.rs) | Handles timer and power requests, per-output bar toggling and timer notification delivery. |
| [events.rs](../src/events.rs) | Waits on file descriptors and deadlines. Watches configuration and checks local peer credentials. |
| [startup.rs](../src/startup.rs) | Measures startup stages, catalog readiness and first-frame presentation. |
| [diagnostics.rs](../src/diagnostics.rs) | Adds debug overlays and records process memory samples. |

### State, input and layout

| File | Responsibility |
| --- | --- |
| [state.rs](../src/state.rs) | Defines actions, workspace keys and the snapshot consumed by views. |
| [mock.rs](../src/mock.rs) | Applies actions and service updates to the model used by both live and demo views. |
| [mock/fixture.rs](../src/mock/fixture.rs) | Supplies the initial simulated desktop, sample media and application rows. |
| [mock/scenarios.rs](../src/mock/scenarios.rs) | Sets up demo cases such as crowded bars and long labels. |
| [keyboard.rs](../src/keyboard.rs) | Translates Wayland keys through XKB and handles modifiers and repeat. |
| [input.rs](../src/input.rs) | Edits search text and manages selection, navigation and keyboard shortcuts. |
| [input/fuzzy.rs](../src/input/fuzzy.rs) | Ranks installed application matches by name, description and approximate spelling. |
| [layout.rs](../src/layout.rs) | Calculates rectangles, rows, grids, clipping and text truncation. |
| [widgets.rs](../src/widgets.rs) | Builds scenes with paint commands, clickable regions, sliders and keyboard targets. |
| [motion.rs](../src/motion.rs) | Advances shape transitions and character-by-character text replacement. |
| [pacing.rs](../src/pacing.rs) | Tracks dirty, suspended and pending frames independently for each surface. |
| [bar_menu.rs](../src/bar_menu.rs) | Maps bar clicks to actions and places menus relative to their source buttons. |

### Views

| File | Responsibility |
| --- | --- |
| [ui.rs](../src/ui.rs) | Maps surface kinds to themes and scene builders and identifies affected views. |
| [ui/bar.rs](../src/ui/bar.rs) | Draws bar modules and their hit targets. The theme editor reuses its preview code. |
| [ui/previews.rs](../src/ui/previews.rs) | Builds launcher, switcher, wallpaper, power and notification scenes and delegates other panels. |
| [ui/playground.rs](../src/ui/playground.rs) | Draws the visual samples, switches and animation exercises. |
| [ui/panels.rs](../src/ui/panels.rs) | Provides shared panel controls and dispatches to the individual panel builders. |
| [ui/panels/burst.rs](../src/ui/panels/burst.rs) | Draws simulated stacked notifications and replay controls. |
| [ui/panels/calculator.rs](../src/ui/panels/calculator.rs) | Places the expression display and keypad. |
| [ui/panels/clock.rs](../src/ui/panels/clock.rs) | Draws the calendar and month navigation. |
| [ui/panels/media.rs](../src/ui/panels/media.rs) | Draws artwork, transport, elapsed time, seek and player volume controls. |
| [ui/panels/sound.rs](../src/ui/panels/sound.rs) | Draws system output selection, mute, volume and mixer controls. |
| [ui/panels/timer.rs](../src/ui/panels/timer.rs) | Draws the countdown, stopwatch, laps and alarm pages. |
| [ui/panels/tray.rs](../src/ui/panels/tray.rs) | Draws tray items, native menu rows and navigation controls. |

### Rendering and themes

| File | Responsibility |
| --- | --- |
| [egl.rs](../src/egl.rs) | Owns EGL display, context and window bindings. Classifies graphics errors. |
| [render.rs](../src/render.rs) | Draws scenes with OpenGL ES and caches shaped text, glyphs and image textures. |
| [vertex.glsl](../src/vertex.glsl) | Projects geometry and passes texture and gradient coordinates to the fragment shader. |
| [fragment.glsl](../src/fragment.glsl) | Computes pixel colors, rounded edges, strokes, gradients and texture coverage. |
| [images.rs](../src/images.rs) | Decodes images off the GUI thread and prepares tray and notification pixels. |
| [config.rs](../src/config.rs) | Loads and validates the TOML files and resolves shared and local settings. |
| [config/palette.rs](../src/config/palette.rs) | Resolves palette references and legacy preset colors. |
| [editor.rs](../src/editor.rs) | Owns the draft and handles editing, preview, validation and confirmation. |
| [editor/view.rs](../src/editor/view.rs) | Draws the editor, color controls, source labels and bar preview. |
| [editor/menu.rs](../src/editor/menu.rs) | Handles font and preset menus, navigation and scrolling. |
| [editor/storage.rs](../src/editor/storage.rs) | Loads and saves presets and active settings, preserving comments and checking conflicts. |
| [editor/bundled.txt](../src/editor/bundled.txt) | Lists the protected factory presets. |

### Desktop services and tools

| File | Responsibility |
| --- | --- |
| [hyprland.rs](../src/hyprland.rs) | Reads compositor snapshots and sends bounded requests through Hyprland sockets. |
| [hyprland/workspaces.rs](../src/hyprland/workspaces.rs) | Tracks workspace and output changes and validates workspace clicks. |
| [hyprland/windows.rs](../src/hyprland/windows.rs) | Lists clients, tracks window identities and handles focus, movement and resizing. |
| [hyprland/windows/feed.rs](../src/hyprland/windows/feed.rs) | Subscribes to window events and refreshes the switcher in the background. |
| [clock.rs](../src/clock.rs) | Converts local time into clock and calendar readings. |
| [tools.rs](../src/tools.rs) | Exposes the calculator and timekeeping models. |
| [tools/calculator.rs](../src/tools/calculator.rs) | Evaluates arithmetic and manages the expression and displayed value. |
| [tools/timer.rs](../src/tools/timer.rs) | Tracks countdowns, stopwatch laps, alarms and editing state. |
| [power.rs](../src/power.rs) | Runs power actions on a worker and schedules delayed display blanking through Hyprland. |
| [wallpaper.rs](../src/wallpaper.rs) | Scans the gallery, pairs originals with thumbnails and sends selections to awww. |
| [audio.rs](../src/audio.rs) | Holds output state, volume icons and requests for system and music stream controls. |
| [audio/pulse.rs](../src/audio/pulse.rs) | Subscribes to PulseAudio-compatible events and handles volume, mute and output changes. |
| [tray.rs](../src/tray.rs) | Defines tray items, menus and requests shared between the GUI and worker. |
| [tray/gio.rs](../src/tray/gio.rs) | Runs the StatusNotifier watcher and host, reads item properties and handles DBusMenu. |
| [notifications.rs](../src/notifications.rs) | Tracks the active card, replacements, actions, expiry and animated text. |
| [notifications/gio.rs](../src/notifications/gio.rs) | Owns the notification D-Bus service, parses incoming requests and sends signals. |

### Launcher

| File | Responsibility |
| --- | --- |
| [desktop.rs](../src/desktop.rs) | Builds the catalog, handles built-ins and web queries, and applies selections after closing. |
| [desktop/gio.rs](../src/desktop/gio.rs) | Discovers installed apps, revalidates and launches entries, and opens URLs. |
| [desktop/bookmarks.rs](../src/desktop/bookmarks.rs) | Reads opt-in Firefox web bookmarks from a read-only database connection. |
| [desktop/icons.rs](../src/desktop/icons.rs) | Finds icon themes and resolves candidate image paths. |
| [desktop/icons/cache.rs](../src/desktop/icons/cache.rs) | Caches named icon lookups and validates entries before reuse. |
| [desktop/state.rs](../src/desktop/state.rs) | Stores favorites, hidden apps, usage counts and web history in SQLite. |

### Playback and the independent music player

| File | Responsibility |
| --- | --- |
| [media.rs](../src/media.rs) | Runs the bar's MPRIS worker and passes player readings and control requests between threads. |
| [media/gio.rs](../src/media/gio.rs) | Discovers players, subscribes to changes, selects the active player and sends controls. Also supplies shared GIO connection helpers. |
| [media/position.rs](../src/media/position.rs) | Projects elapsed time, schedules redraws, converts slider values and validates local artwork paths. |
| [media/spotify.rs](../src/media/spotify.rs) | Handles Spotify cover retrieval and decides when to publish a track notice. |
| [media/title.rs](../src/media/title.rs) | Formats the artist and title used on the bar. |
| [music.rs](../src/music.rs) | Coordinates the player window, queue, import, controls and saved playback state. |
| [music/catalog.rs](../src/music/catalog.rs) | Scans the library, identifies supported tracks and sorts album groups. |
| [music/import.rs](../src/music/import.rs) | Builds the metadata index and refreshes changed tracks using ffprobe when available. |
| [music/storage.rs](../src/music/storage.rs) | Saves and restores playback order, selection, resume position and preferences. |
| [music/playback.rs](../src/music/playback.rs) | Runs the playback worker, controls FFmpeg and advances the queue. |
| [music/playback/gio.rs](../src/music/playback/gio.rs) | Exposes the local player to MPRIS clients and handles incoming commands. |
| [music/view.rs](../src/music/view.rs) | Draws the library, transport controls, timeline and volume slider. |

### Source-level tests

| File | Responsibility |
| --- | --- |
| [mock/tests.rs](../src/mock/tests.rs) | Checks closing views and preserving selections. |
| [mock/launcher_tests.rs](../src/mock/launcher_tests.rs) | Checks search, paste, selection, paging and reopening. |
| [mock/panel_tests.rs](../src/mock/panel_tests.rs) | Checks calendar edges, notification expiry and simulated playback timing. |
| [ui/configuration_tests.rs](../src/ui/configuration_tests.rs) | Checks inheritance, validation, layout and scoped overrides. |
| [ui/scenario_tests.rs](../src/ui/scenario_tests.rs) | Exercises simulated views, navigation, animation and hit targets. |
| [ui/tests.rs](../src/ui/tests.rs) | Checks scene geometry, text and interactive controls. |
| [render/tests.rs](../src/render/tests.rs) | Exercises rendered pixels, icon tinting, image worker failures and wallpaper caching. |

## Tests and fixtures

The scripts below exercise different parts of the shell. Start with [test.sh](../test.sh) for ordinary regressions. The live fixtures open real surfaces. The host fixture uses a private bus and non-reserving test bars.

### Shell tests

| File | Responsibility |
| --- | --- |
| [host_fixture.py](../tests/host_fixture.py) | Opens seven utilities together and verifies service ownership, reload and cleanup. |
| [bar_recovery_fixture.py](../tests/bar_recovery_fixture.py) | Restarts a private bar after forced exits and checks both outputs. |
| [audio_recovery_fixture.py](../tests/audio_recovery_fixture.py) | Restarts private PipeWire and Pulse services with two virtual sinks. |
| [tray_fixture.py](../tests/tray_fixture.py) | Emulates tray items, menus and watcher ownership. |
| [mpris_fixture.py](../tests/mpris_fixture.py) | Supplies a private player and checks playback commands and property reads. |
| [mpris_stress.py](../tests/mpris_stress.py) | Sends signal bursts and delays a position reply while checking both bars. |
| [notifications_fixture.py](../tests/notifications_fixture.py) | Checks notification protocol, visible cards, recovery and private stress runs. |
| [notifications_stress.py](../tests/notifications_stress.py) | Verifies replacements, expiry, close signals, layers and resource use. |
| [recovery_fixture.py](../tests/recovery_fixture.py) | Replaces a private session bus and tests reconnection and stale requests. |
| [music_playback_fixture.py](../tests/music_playback_fixture.py) | Exercises local playback with generated silent tracks and a private bus. |
| [launcher_startup.py](../tests/launcher_startup.py) | Measures standalone launcher startup and presentation. |
| [egl_recovery_fixture.py](../tests/egl_recovery_fixture.py) | Runs the graphics recovery scenarios on isolated surfaces. |
| [egl_fault.c](../tests/egl_fault.c) | Injects selected EGL failures for that fixture. |
| [dev4c-targets.txt](../tests/dev4c-targets.txt) | Records visual target sizes for baseline checks. |

The [private bus policies](../tests/) are the `*.conf` files beside their matching fixtures. [tests/pipewire/](../tests/pipewire/) configures the private audio core, Pulse server and client. [tests/defaults/](../tests/defaults/) and [tests/theme/](../tests/theme/) supply repeatable layouts, themes and presets.

## File manager

The [file-manager directory](../file-manager/) contains a separate Rust crate and its validation harness. The copy engine remains experimental. Check the [integration gates](../file-manager/MASTER-VALIDATION.md) and [test ledger](../file-manager/TEST-LEDGER.md) before any qualification work.

### Backend and validation

| File | Responsibility |
| --- | --- |
| [backend/src/main.rs](../file-manager/backend/src/main.rs) | Validates single-file copy requests, journals operations and handles recovery. |
| [backend/src/isolated_worker.rs](../file-manager/backend/src/isolated_worker.rs) | Restricts the rsync worker to private source and destination aliases. |
| [backend/src/tree.rs](../file-manager/backend/src/tree.rs) | Implements experimental directory-tree copies to a new name. |
| [build-backend.sh](../file-manager/build-backend.sh) | Builds the backend with its own manifest and lockfile. |
| [prepare-rsync.sh](../file-manager/prepare-rsync.sh) | Verifies and prepares the pinned repository-local rsync runtime. |
| [fixtures/copy-v1.json](../file-manager/fixtures/copy-v1.json) | Defines registered single-file copy cases. |
| [run-validation.py](../file-manager/run-validation.py) | Runs copy cases, checks operation histories and supports bounded drive testing. |
| [verifier.py](../file-manager/verifier.py) | Independently checks filesystem results against expectations. |
| [fault-inject.c](../file-manager/fault-inject.c) | Injects failures into designated synthetic cases. |
| [run-local-qualification.sh](../file-manager/run-local-qualification.sh) | Runs the local copy qualification batch. |
| [run-mount-recovery.py](../file-manager/run-mount-recovery.py) | Exercises same-path replacement of private test volumes. |
| [run-tree-validation.py](../file-manager/run-tree-validation.py) | Generates, copies and verifies synthetic trees. |
| [run-home-tree-round.sh](../file-manager/run-home-tree-round.sh) | Checks prior read-back before a subsequent home-drive round. |

The [design](../file-manager/DESIGN.md), [backend contract](../file-manager/BACKEND-CONTRACT.md) and [copy milestone](../file-manager/COPY-MILESTONE.md) describe intended behavior. The [risk assessment](../file-manager/RISK-ASSESSMENT.md), [backend validation guide](../file-manager/BACKEND-VALIDATION.md), [home runbook](../file-manager/HOME-TEST-RUNBOOK.md) and [maintenance guide](../file-manager/MAINTENANCE.md) cover safeguards and qualification. The [audit logging proposal](../file-manager/FILE_OPERATION_AUDIT_LOGGING.md) is deferred. [Upstream research](../file-manager/UPSTREAM-RESEARCH.md) and [defect reviews](../file-manager/upstream-defects/) document findings by project.

## Other files worth knowing

- [README.md](../README.md) covers commands and settings. [AGENTS.md](../AGENTS.md) defines local development rules. [DEPENDENCIES.md](../DEPENDENCIES.md) covers build and runtime requirements.
- [LAUNCHER.md](LAUNCHER.md), [MUSIC.md](MUSIC.md) and [PRESETS.md](../PRESETS.md) explain controls, storage and theme choices. [TINTED-LICENSE.txt](../TINTED-LICENSE.txt) covers the supplied palette material.
- [CHANGELOG.md](../CHANGELOG.md) records changes. [RELEASE_1.0_PLAN.md](../RELEASE_1.0_PLAN.md) and the [release audit](RELEASE_1.0_AUDIT.md) describe longer-term work.
- [assets/](../assets/) contains icons, sample wallpapers and `record.svg` for media artwork. [docs/captures/](captures/) and [docs/bar-menus/](bar-menus/) hold visual references.
- [RC2_REVIEW.md](../RC2_REVIEW.md), [docs/rev0b/](rev0b/) and [switch-home.txt](../switch-home.txt) preserve earlier milestones and handoffs. Use the current checklist for the next session.
- `target/` holds binaries, caches, test output and logs. `.local-archive/` holds local launcher and music databases. Both are generated locally.
