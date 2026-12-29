# Rust Shell — Refinement, Theming and Hardening

## Current checklist · 29 December 2026 · Rev 0.2-dev16

**Current scope** — Focus on refining and testing the existing shell. New features are on hold. Use the [file guide](docs/FILE_GUIDE.md) to trace a problem from the affected view to its settings, action handler and service.

### Home single-process handoff

The home PC switched to `--app live-shell` as PID 224469. The bar, notifications and seven desktop utilities share a Wayland event loop and renderer. Music remains independent. Commit `e2affa0` includes the combined host and its test fixture. The paired service build is saved at `target/pre-host-shell-lab`. The earlier binary from before the playback and tray fixes is `target/pre-resident-rebuild-shell-lab`.

The file manager has its own local repository at `~/Rust-file-manager/`. The [home handoff](switch-home.txt) records the verified Git split and remaining checks.

- [x] Rebuild the two services, verify ownership, then build and exercise the combined host privately and switch the home desktop to it. [Results](FEATURES.md#home-resident-shell--27-december-2026)
- [x] Read back the user's home window rules and check Hyprland configuration errors. [Window rules](README.md#hyprland-window-rules)
- [x] Verify floating placement and same-workspace reopening for Theme, Calculator and Timer on an isolated combined host. [Results](FEATURES.md#theme-editor-tabs--27-december-2026)
- [ ] Verify placement and reopening for the other utilities and check cross-workspace focus.
- [x] Complete the [eight-hour home observation](FEATURES.md#home-overnight-run--2728-december-2026) and review ownership, reservations, resource trends and diagnostic counts.
- [x] Restore DP-2 manually from the picker cache and verify separate images after a host restart. Exercise targeted recovery with a fake client. [Results](FEATURES.md#wallpaper-recovery--29-december-2026)
- [ ] Select a different image for each output and verify the displayed image and background layer after a physical DP-2 power cycle.
- [ ] Run the longer home endurance test on the combined host. Exercise overlapping utility windows and ordinary desktop use. Record errors and recovery times. A fresh login, physical hotplug, suspend and resume are separate checks.
- [ ] Verify prolonged tray and audio recovery, concurrent picker interaction and editor changes, including the one outstanding two-output timeout. Repeat the single-process checks on the laptop when available.

For a fresh build use `./restart.sh --stop`, the locked offline build with repository-local Cargo, temporary and cache directories, `./run.sh --check-config` and `./restart.sh host`. Use `./restart.sh separate` for the two-service fallback. The isolated test copy is under `target/local-tmp/host-test`. Run `python3 -IB tests/host_fixture.py --live` from the main checkout to keep Unix socket paths short. It uses a private bus and visible, non-reserving test surfaces. Do not change Hyprland configuration.

- [x] Audit the 13 main TOML files and 37 presets. Verify last-good reload on two simulated bars and a simulated notification under AMD Hyprland. [Audit and evidence](docs/CONFIGURATION_AUDIT.md#evidence-and-remaining-checks)
- [x] Keep Theme colors and Bar effects in fixed tabs. Verify direct selection, preserved drafts, labeled swatches, the two-column Bar effects grid and dropdowns anchored to their own buttons. Verify the pressed color override, fallback and restoration. [Results](FEATURES.md#theme-editor-tabs--27-december-2026)
- [x] Match the preview to the bar glyphs and four button states. Add independent active and hover effects, color source reporting, preset restoration and draft height validation. The user approved compact tray spacing and hover expansion. [Editor and tray checks](FEATURES.md#theme-draft-validation--26-december-2026)
- [x] Apply the shared theme to music before bar overrides. Verify the background change and restoration on an isolated player. [Music checks](FEATURES.md#shared-music-theme-and-bar-color-sources--26-december-2026)
- [x] Verify single-instance reopening across regular workspaces and repeated service starts on AMD. Timer and the live power menu reuse bar-owned windows. Music stays independent. [Window and playback checks](FEATURES.md#single-instance-shell-utilities--26-december-2026)
- [x] Handle Spotify duration, seek IDs, cover art and duplicate notices. Verify the artwork card on AMD and fallback timing in fixtures. [Spotify checks](FEATURES.md#spotify-notification-follow-up--26-december-2026)
- [x] Profile the launcher, parallelize startup and cache icon lookups. AMD warm median presentation fell from 99.52 to 59.60 ms. [Measurements](docs/LAUNCHER.md#desktop-measurements)
- [x] Check nine standalone windows on AMD with valid, invalid and missing files. Verify recovery, Calculator font fallback and editor and music reload diagnostics. [Results](FEATURES.md#standalone-configuration-reload-and-directory-replacement--26-december-2026)
- [x] Fix the stale watch after replacing the config directory. Verify new edits reload and old edits are ignored in Calculator and the watcher fixture.
- [x] Reproduce and correct late external replacement and mixed configuration reads. Check competing editors, preset creation and conflict recovery. [Evidence and limits](FEATURES.md#concurrent-configuration-edits--26-december-2026)
- [x] Verify nested and absent gradients in the editor, including endpoint display, restoration and saving. Document layout exceptions and retain compatibility. [Results](FEATURES.md#gradient-editing-and-layout-review--26-december-2026)
- [x] Verify unsaved editor drafts and active playback during valid, invalid and missing-file reloads on AMD. [Results](FEATURES.md#draft-and-playback-continuity-during-reload--26-december-2026)
- [ ] **Deferred on the work laptop** — Check launcher behavior when the user returns. If the delay recurs, compare login and post-inactivity startup with ten warm starts. [Profiling procedure](docs/LAUNCHER.md#startup-profiling)
- [x] Add launcher copy and paste, including URL entry. Verify keyboard mapping, query editing and transfers on a private Wayland peer. [Results](FEATURES.md#launcher-clipboard--26-december-2026)
- [x] Verify desktop copy and paste with targeted shortcuts on DP-1. The selection cleared on launcher exit. [Desktop results](FEATURES.md#desktop-launcher-clipboard--27-december-2026)
- [x] The user confirmed launcher copy and paste with the physical keyboard on the home desktop. [Launcher guide](docs/LAUNCHER.md#clipboard)
- [x] Review home startup, loaded bindings, service ownership, applet registration and reservations. Verify repeat startup and tiled window bounds on both monitors. [Home results](FEATURES.md#home-startup-and-service-ownership--26-december-2026)
- [x] Accept temporary Dunst activation when the Rust daemon is down. The user plans to remove Dunst later.
- [ ] Verify fresh home login and the remaining interactive bindings.
- [ ] Retest laptop startup after the 21 December output registry failure and verify physical hotplug.
- [x] Verify seek, elapsed time and player loss during a drag in an isolated Spotify panel. Check live audio discovery. [Results](FEATURES.md#media-seeking-and-player-recovery--26-december-2026)
- [x] Hold the requested position through seek release in both timelines. Verify a delayed position update on AMD and a paused timeout in the view tests. [Frame trace](FEATURES.md#seek-slider-after-release--27-december-2026)
- [x] Verify tray menu placement on both AMD outputs, virtual audio controls and alarm delivery with Timer closed. Record the resident resource snapshot. [Results](FEATURES.md#dual-output-tray-audio-and-alarm--27-december-2026)
- [x] Restart private PipeWire and Pulse with a different default sink. Verify audio recovery and controls on AMD. [Results](FEATURES.md#private-pipewire-restart--27-december-2026)
- [x] Exercise a short MPRIS burst and a delayed Position request. Verify both bars reload during the delay and recover afterward. [Results](FEATURES.md#mpris-burst-and-delayed-player--27-december-2026)
- [x] Exercise a stalled tray menu, malformed replies and owner replacement with an open popup. Verify both bars still render and the new item receives clicks. [Results](FEATURES.md#tray-menu-faults-and-owner-replacement--27-december-2026)
- [x] Exercise the installed tray menus on both home displays, the Topping output slider, one-shot alarm delivery and a small live Spotify seek. [Desktop results](FEATURES.md#home-desktop-controls-and-spotify-timing--27-december-2026)
- [x] Check Spotify seeking with the physical mouse and follow up on the timing gap. Align the progress redraw with the playback clock. [Timing results](FEATURES.md#home-playback-and-launcher-follow-up--27-december-2026)
- [ ] Repeat the installed tray, audio and alarm checks on the laptop.
- [x] Run the five-minute AMD notification workload and private bus recovery. Verify close counts, layer cleanup, idle CPU and resource samples. [Results](FEATURES.md#notification-stress-and-service-recovery--27-december-2026)
- [x] Verify private bar and daemon relaunch after forced exits, including layer cleanup, tray watcher ownership and the existing per-output bar toggle. [Recovery results](FEATURES.md#isolated-shell-process-recovery--27-december-2026)
- [x] Exercise media owner loss during a delayed request, oversized notification hints, sender loss and replacements during a theme reload. [Home checks](FEATURES.md#home-playback-and-launcher-follow-up--27-december-2026)
- [x] Run the 30-minute home notification stress test and compare tray retry memory before and after cleanup. [Home results](FEATURES.md#home-playback-and-launcher-follow-up--27-december-2026)
- [ ] Repeat sustained bar tests during longer service outages and compare with an idle run. Investigate the intermittent two-output frame timeout.
- [ ] Establish comparable laptop and desktop baselines. Exercise remaining service faults and endurance. [Earlier reliability evidence](FEATURES.md#reliability-round-3--helper-and-worker-failures--18-december-2026)

## Purpose and scope

The existing shell is functionally sufficient. The bar is reported to run well on both the laptop and desktop. Freeze major feature expansion; prioritize visual consistency, customization, responsiveness, reliability and data integrity. The original goal is a cohesive desktop whose shell applications, including the file manager, can be styled from one theme editor.

Use this checklist for current shell work, the [changelog](CHANGELOG.md) for changes and the [verification ledger](FEATURES.md) for results. The [release plan](RELEASE_1.0_PLAN.md) describes proposed work. The file-manager project moved to `~/Rust-file-manager/`. Its development remains deferred. The home desktop now uses the combined shell. Audit the current Git revision before implementing changes.

## 1. Non-negotiable Hyprland ownership boundary

- Hyprland Lua configuration is user-owned. Do not generate, rewrite, migrate, normalize, reorder or manage it from the shell, theme editor or configuration audit.
- Application-specific window rules are the only exception: isolate them in a dedicated Lua file and obtain explicit authorization before modifying them. Do not automatically edit the main configuration to include that file.
- Reading compositor state through IPC and using normal runtime dispatchers are allowed; these do not grant permission to persist configuration changes.
- Do not turn the theme editor into a Hyprland settings panel.
- Record this boundary in the repository's agent instructions when authorized. Previous configuration-management approaches caused ownership and save-order problems.

## 2. Configuration audit and proposed ownership

The [configuration audit](docs/CONFIGURATION_AUDIT.md) records the current settings, defaults, consumers, writers, reload paths and unresolved risks. The existing schema remains in use.

Proposed ownership model:

| Storage | Responsibility |
| --- | --- |
| Application TOML | Layout, dimensions, behavior |
| Theme TOML | Palette, typography and visual states |
| SQLite | Durable user preferences and history |
| XDG cache | Disposable, regenerable data |
| Hyprland Lua | User-controlled compositor configuration; outside shell ownership |

Document precedence, inheritance and defaults. Preserve existing customizations and support older configurations through a deliberate compatibility or migration plan. Do not silently discard unknown keys. The theme editor must write only the settings it owns; never regenerate unrelated files. Use atomic writes, protect against conflicting edits, and validate before applying. Invalid or temporarily missing configuration should retain the last known good state. Verify live reload on both monitors and all open shell applications. Present audit findings and proposed changes before restructuring.

## 3. Theme editor and shared rendering

Make the theme editor the single place for visual customization of shell-owned applications. Prefer shared rendering components and global defaults with optional per-application overrides, rather than duplicated styling logic.

Suggested sections: global palette and alpha, typography, window borders/gradients/padding/radius, button states, bar styling, lists, inputs, scrollbars, notifications and file manager selection/directory/icon presentation. Audit which settings already exist; these are styling categories, not a mandate to build new applications or unrelated features.

### Proposed bar styling migration

| Existing key | Proposed owner |
| --- | --- |
| brackets.reserve_space | Bar configuration (layout behavior) |
| brackets.enabled, font, size, bold, color | Theme, Bar Styling section |
| hover.workspace_size, utility_size, bold | Theme |
| hover.background, text, brackets, border, pressed | Theme |

Preserve current values and semantics, including inherited fonts, optional alpha, selected-state color fallback and workspace/utility size differences. The existing appearance must remain the default after migration. Resolve precedence explicitly if old and new settings coexist. The reserve_space placement is a proposed design choice, subject to audit.

### Preview corrections

The [bar preview](src/ui/bar.rs#L335) uses the shared utility glyphs and styling for Wi-Fi, Bluetooth and volume. Fixtures compared normal, hovered, selected and pressed states and exercised Escape, Apply, Save As and Reload saved. The AMD editor capture showed all four states. Both demo bars reloaded Gruvbox and returned to their original pixels after restoring Nord. [Preview evidence](FEATURES.md#theme-editor-bar-preview--26-december-2026)

### Additional active and hover effects

The editor stores independent active and hover overrides in `[bar_effects]`. It offers five bracket pairs, no brackets, underline, overline, outline, fill, pill and text only. Hover takes precedence over active styling. Pressed color overrides the gradient top or outline fill through `bar_effects.pressed_color`. **Use default** clears this single override. [Color and style precedence](docs/CONFIGURATION_AUDIT.md#bar-inventory-and-precedence)

Proposals include custom bracket characters, side accents and additional font, size, thickness, offset and radius controls. Preserve workspace and utility behavior and check layout stability and idle rendering.

## 4. Reliability requirements

The 18 December reliability rounds covered session-bus recovery, EGL failures and helper and worker failures. The Intel notification burst test recorded 1,083 calls and 633 matching close signals. The AMD follow-up repeated that workload 27 times with idle intervals. Longer sustained tests remain open. [Intel burst results](FEATURES.md#running-intel-notification-daemon-stress-test--18-december-2026) · [AMD results](FEATURES.md#notification-stress-and-service-recovery--27-december-2026)

A failure in an individual external service or module should degrade only that functionality, not freeze or terminate unrelated shell components. Use bounded queues, request timeouts, event coalescing, validated inputs, stale-response rejection, controlled retries/backoff and rate-limited diagnostics where appropriate. Avoid blocking the rendering thread. Rust memory safety does not by itself prevent deadlocks, panics, resource exhaustion or process-wide failures; assess actual isolation boundaries.

### Bar and external services

| Fault | Expected behavior |
| --- | --- |
| NetworkManager or Bluetooth service disappears | Mark unavailable; recover on return |
| PipeWire restarts | Reconnect audio state and controls |
| Media player crashes or disappears mid-request | Clear or replace stale state; no crash |
| MPRIS event flood or unresponsive player | Bound work and memory; remain responsive |
| Tray app crashes or re-registers | Remove stale icon/menu; recover without duplicates |
| Tray app freezes or sends malformed menu data | Timeout or reject safely; bar stays responsive |
| Monitor disconnect/reconnect cycles | Destroy only affected resources; no duplicate bars or leaks |
| Invalid/missing configuration or theme | Retain last known good state |
| D-Bus disconnect | Recover where possible with bounded retry |
| Suspend/resume | Restore connections and correct state |
| External command hangs | Timeout without blocking UI |

Audit MPRIS against previously discussed Waybar failure modes, particularly event flooding, callbacks after destruction, excessive polling and stale player state. Prefer shared service state independent of individual monitor windows. Verify existing implementation before changing it.

### Notification daemon

Test normal traffic, bursts, sustained floods, malformed or missing fields, oversized images, disappearing senders, replacement IDs, close/expiry races and simultaneous theme/monitor changes. Bound queue sizes and image allocations; define overload behavior. Ensure notification traffic cannot starve rendering or grow memory indefinitely. Verify expiry, dismissal and recovery after bursts. Use synthetic D-Bus traffic for repeatable tests.

### Launcher dependencies

Follow the [launcher guide](docs/LAUNCHER.md) for startup testing.

### Tray audio follow-up (optional)

Evaluate an established SNI/DBusMenu audio applet, such as Pasystray with AppIndicator support, only if needed. Verify actual menu export and Arch build compatibility before adoption. Keep Pavucontrol available for advanced controls. Do not replace mature services or add a custom mixer merely to expand scope.

## 5. Development-only stress testing

Use `python3 -IB tests/notifications_fixture.py --stress 300` for the five-minute notification exercise. It repeats the existing burst and recovery sequence on one isolated daemon. Keep test harnesses repository-local. Prefer existing tools and dependencies. Test isolated services where possible. Destructive restarts and real-session disruption require explicit opt-in. Never operate on real user files for destructive tests. Use deterministic seeds for randomized tests, capture failures and provide reproducible commands.

| Profile | Suggested duration | Purpose |
| --- | --- | --- |
| Smoke | 5 minutes | Basic functionality and rapid state changes |
| Stress | 30 minutes | High event rates, malformed inputs, service failures |
| Endurance | 12–24 hours | Memory/resource growth and idle stability |
| Chaos | Configurable | Randomized fault and recovery sequences |

Record revision, environment, test seed, duration, pass/fail, crash/panic details, recovery times, RSS/PSS, CPU, GPU utilization where measurable, thread count, open file descriptors, queue sizes and error counts. Rate-limit logs and avoid private media metadata, notification contents or other sensitive user data by default. Check that resource usage stabilizes after bursts and that idle rendering does not continue unnecessarily.

## 6. Baseline and regression gates

Before substantial changes, identify/tag the known-good revision with user approval and measure on both laptop and desktop. Record idle RSS/PSS, CPU, GPU utilization, threads, file descriptors, memory after 24 hours, notification burst recovery and launcher cold/warm latency (per companion document). Compare equivalent workloads and configurations. Do not invent measured values or enforce arbitrary thresholds before baselining.

Acceptance criteria: no unexpected crashes or UI hangs during agreed tests; no unbounded resource growth; no duplicate bars; correct service recovery; no loss of existing settings; no unauthorized Hyprland changes; no additional idle processes or continuous rendering introduced for styling; no material performance regressions without explicit approval. Document any remaining limitations and reproduce failures before declaring a test passed.

## 7. Remaining implementation order

1. Exercise the combined home host through normal use and endurance testing. Verify fresh login and remaining interactive bindings. Resume laptop profiling when available.
2. Capture comparable baselines and test bar and notification recovery. Fix measured failures incrementally.
3. Review the audit findings and perform approved cleanup or migration while preserving current appearance.
4. Run regression and endurance tests on both machines and review results before further changes.

Launcher improvements can proceed independently under their own specification. Avoid new applications, unnecessary dependencies, background polling and feature expansion. Keep changes small, reviewable and reversible. The goal is a cohesive desktop that can be extensively restyled from one place and then run reliably for long periods without maintenance.
