# Rev 0.1 | Living GUI checklist

**Updated 2026-12-17 · Approved build 0.1-rc2 · Visual baseline dev4c · GUI signed off**

## Rev 0.1 sign-off · 17 December 2026

The user approved the GUI and asked to begin functional integration. RC2 is the approved GUI baseline. AMD verification was deferred by the user. Remaining hardware and regression coverage stays open in this record. Rev 0.2 begins with read-only Hyprland queries.

## RC2 standalone playground compositor capture · 17 December 2026

Restarted the traced standalone playground and captured the same focused 731×685 window region in Hyprland at baseline, after Square, and after Alpha. The compositor captures show the left sample changing from a square labeled Square to a circle labeled Circle. The middle sample visibly dimmed and changed from Alpha 90% to Alpha 15%. The settled state passed on this standalone run. The user clarified that they expected the controls to change the whole playground. The controls intentionally change only their own sample cards. No full-demo failure is confirmed. Captures are retained locally outside the source archive.

## RC2 playground frame trace · 17 December 2026

Ran the standalone playground with SHELL_LAB_TRACE=1 under live Intel Hyprland. Round and Fade toggled the internal circle and faded flags and produced completed frame submissions through the end of each animation. Traced buffer sizes included 466×483 and 1019×778. The user still reported no visible change. The trace confirms input handling and client frame submission. It does not verify the pixels presented on screen. Compare before and after pixels from the live window to narrow down the rendering or presentation issue.

## RC2 Intel text and configuration reload · 17 December 2026

The user confirmed the long launcher and notification text looked fine on Intel. RC2 logged selection of the long multilingual launcher entry. Keyboard scrolling and focus alignment were not confirmed.

The demo used a separate config with bar reservation enabled at the user's request. Changing the open clock menu from offsets (0, 6) to (-120, 46) reloaded successfully and visibly moved the menu. A string in the integer offset was rejected and the user confirmed the menu held its position. Restoring the original offsets reloaded successfully. This covers the clock on one output.

RC2 logged Square, Alpha and Reset actions. A separate theme editor instance used the same isolated config. The isolated working theme changed and the demo reloaded it. Main configuration and bundled preset files matched their original contents. The user reported that the theme editor worked well. Revert and preset isolation were not individually confirmed. The user saw no visual change from Square or Alpha despite logged actions. Live playground feedback remains unresolved.

## RC2 continuation decision · 17 December 2026

The user approved moving forward with RC2 based on the Intel live results. AMD verification is deferred and does not block further development. AMD behavior remains unverified.

## RC2 Intel bar and idle test · 17 December 2026

Ran the full `long-text` demo on Intel UHD under Hyprland at 1920×1080, 120 Hz, scale 1. Used an isolated copy of the configuration with bar reservation disabled. The user confirmed the clock, media and tray menus stayed anchored and both clock and media right-click actions worked. The user also reported opening and closing the standalone playground previews successfully.

With media paused, process CPU counters did not advance and RSS held at 62,340 KiB (60.9 MiB) throughout the 120-second sample from /proc. This measures RC2 process CPU and RSS. GPU usage, compositor CPU, redraws, and wakeups were outside the measurement. Closing the playground ended the demo with status 0 after 399 seconds, and the user confirmed the RC2 bar disappeared.

The next live checks are launcher and notification text fit and hit targets, live offsets, output switching, and the matched AMD run when available.

## RC2 Intel smoke test · 17 December 2026

RC2 launched from the working tree with `./run.sh --app playground --debug-memory`. On the live Hyprland session, RC2 reported its first playground frame using Mesa Intel UHD Graphics (ICL GT1), OpenGL ES 3.2, and Mesa 26.3.2-arch1.1. The active output was 1920×1080 at 120 Hz and scale 1. This verifies standalone startup and hardware rendering. Input, bar and menu behavior, multi-output handling, steady-state performance, and AMD coverage remain open.

## RC2 promotion · 17 December 2026

RC2 is the working source as of 17 December 2026, following the user's initial pass and approval to promote it. The root RC2 binary passed configuration validation. Matched Intel and AMD live checks and profiling remain open.

## RC2 user feedback · 17 December 2026

The user reported that RC2 appears to be working fine. The report did not specify the machine, scenarios, or duration. Matched Intel and AMD checks and profiling remain open.

## RC2 verification · 17 December 2026

RC1 failed the all-target check with E0432 in src/bar_menu.rs. The module split moved Id out of the crate root. RC2 restores the shared u32 alias there and imports it in app. Rustfmt removed one extra blank line in calculator tests. The package and playground labels now identify RC2. Dependencies and shipped settings match dev18.

**Build** — Arch Linux, Rust 1.90.0, offline Cargo. Formatting, locked all-target check, strict Clippy, locked release build and config validation passed.

**Simulated tests** — All 93 ordinary release tests passed. The separate surfaceless GLES test passed. Forced Mesa llvmpipe comparisons against local dev18 matched byte for byte across 216 theme captures, three menu composites and 33 of 37 scenes. Only the playground title region differed in lab, after, samples and motion (raw RGBA x 312–467, y 648–658), consistent with the build label.

**Live review** — No matched Hyprland, physical GPU or profiling results were recorded during automated verification. Run the demo on Intel and AMD with matched settings for milestone acceptance.

## RC1 preparation · 17 December 2026

RC1 preparation reorganizes dev18 without changing the mock actions, layouts, widget calculations, configuration schema or renderer. The build label changes to 0.1-rc1. The entry point shrinks from 1,553 to 23 lines; the native application now has separate runtime, Wayland dispatch, surface, input and action modules. Calendar, media, tray, burst, calculator and timer panel methods move into individual modules. Calculator and timer models have distinct modules behind the same tools API. Mock fixtures and scenarios move out of the reducer; the demo is permanent. Large UI, mock and GLES test modules are separated from implementations.

Static checks compared 382 function blocks after normalizing only visibility, indentation, moved include paths and the build label; all 94 test definitions remain, including the ignored GLES test. 176 assets, config, fixtures, shaders, scripts, pinned toolchain and bundled theme index files are byte-identical to dev18. All literal Rust include paths resolve. Cargo.toml and Cargo.lock differ only in the shell package version. This is a source comparison, not compilation or behavioral proof.

The preparation environment lacked Cargo. RC1 subsequently failed compilation on Arch. See the RC2 results above.

- [x] Complete mechanical source separation and static equivalence checks.
- [x] Repair RC1 import failure and repeat `./test.sh --offscreen` on RC2.
- [ ] Follow RC2_REVIEW.md on Intel and AMD. Record hardware results before sign-off.

## Dev18 · 17 December 2026

Launcher results, notification cards and media titles share measured wrapping. Artist and bar labels stay on one line. Truncation preserves whole graphemes. The bar and tray check the current pointer position on right-click. Left release checks the current scene against the original press. Fixed menu edges and all shipped settings are unchanged.

Rust 1.90.0 formatting, all-target check, strict Clippy, 93 unit tests, locked release build, config validation and the Mesa offscreen test passed. Added line-break, narrow-width and Unicode tests and rendered long launcher and notification examples. No live Hyprland or hardware result is implied.

## Dev17a · 17 December 2026

Long titles shifted the media menu in dev17. All three menus now use fixed bar edges on the clicked output. Media starts on the left, clock and tray on the right. The supplied tray offset is -150. Existing dev17 offsets still apply from the new edges. Change x_offset and y_offset in each menu TOML while open. Verify with a long title, workspace hover and date changes on both displays.

## Dev17 · 17 December 2026

The user approved dev16b as the theme editor baseline. The clock, media and tray now open as layer-shell overlays on the clicked bar’s output. Each has independent live X and Y offsets. Left-click toggles menus. Right-click switches date/time or playback. Notification defaults and all themes are unchanged.

The pinned Rust release build, formatting, strict Clippy, all-target checks, 90 tests, config validation and Mesa GLES offscreen test passed. Five menu tests cover button mapping, signed offsets, reservation, edge clamping, narrow outputs, reordered modules and config validation. Three offscreen composites model placement. The environment denied Unix socket creation, so no live compositor run was completed.

- [x] User accepted dev16b editor behavior. Preserve its working copy and preset design.
- [ ] Test all three menus on each display. Move a menu between monitors, change offsets live and remove a display with a menu open.
- [ ] Check the gap with reserve_space true and false, with and without a second bar, plus fractional scaling and right-click actions.

## Dev16b · 17 December 2026

Dev16a settings carried into other palettes. Dev16b makes theme.toml a complete active working copy. Browse and search 36 presets, edit in memory and Apply or Revert independently of Save As. Bundled names are protected and custom replacement requires explicit confirmation. Each preset includes its own border gradient, font, size and opacity. Per-app overrides remain separate.

The Rust 1.90.0 locked release build, formatting, all-target checks, strict Clippy, 85 tests, config validation and Mesa GLES offscreen test passed. The capture run checked both border endpoints across 216 renders (six scenes per preset). Tests cover search, isolation, working-copy activation, reopening without a source preset, file conflicts and overwrite confirmation. Live Hyprland checks remain open.

- [ ] On both machines preview a light and dark theme. Verify the live bar, editor and popup borders after Apply.
- [ ] Edit the working copy, save a custom preset, switch away and back, then confirm original presets and manual TOML edits remain intact.

## Dev16a · 17 December 2026

The user reported unexpected color cycling and controls trapping focus in dev16. Color assignments now stay selected. Swatches link palette entries, while RGBA and hex edits affect the selected assignment alone. Edit palette returns to named colors. Installed font search, size and opacity menus replace text entry. Clicking away cancels unfinished input.

Rust 1.90.0 locked release build, formatting, all-target checks, strict Clippy, 82 tests, config validation and separate Mesa GLES rendering passed. Tests cover repeated selection, isolated colors, restore, palette mode, switching controls, canceling edits and selecting menu values. Live Hyprland verification remains open.

- [ ] On both systems click accent twice, assign a swatch and change RGBA. Verify other roles keep their colors. Check Restore, Edit palette, Save settings and reopening.
- [ ] Verify font search, scrolling, size, opacity and clicking away from both menus and text input on Hyprland.

## Dev16 · 17 December 2026

The standalone Rust theme editor reads local TOML on launch. It previews palette colors, shared roles and master typography. Palette save, new file creation, shared settings and activation are separate operations. Changes to per-app files remain outside the editor. The user confirmed dev15 spacing and hover movement at the shipped defaults.

Rust 1.90.0 locked release build, formatting, all-target checks, strict Clippy, 80 tests, config validation and separate offscreen Mesa GLES rendering passed. Six editor tests cover stale files, invalid configurations, duplicate names, read-only targets, draft confirmation, comment preservation, independent saves and reopen behavior. Live Hyprland testing remains open.

- [x] Dev15 default bar movement accepted by user. Retain the delivered spacing.
- [ ] Test `./run.sh --app theme` on both machines. Browse, edit and save a copy, then set it with the demo visible.
- [ ] Verify external edits before launch and during a draft, including reopening after closing without save. Check font fallback, alpha, keyboard focus and dragging at fractional scale.

## Dev15 · 17 December 2026

Auto-width buttons now expand for visible brackets. Hovered and selected workspaces share one 22 px bold state. WiFi, BT and volume use the same emphasis on hover. The shipped bar.toml enables this behavior. Older configs retain their settings. Optional `--debug-memory` logs Unix time, elapsed seconds and RSS at one-minute intervals while the loop runs.

Rust 1.90.0 locked release build, formatting, all-target checks, strict Clippy, 74 tests, config validation and a separate offscreen GLES test passed. A standalone Linux probe read RSS and suppressed an early repeat. Live Hyprland pointer behavior and a timed overnight dev15 run remain open.

- [ ] Sweep workspace and utility edges slowly. Check click alignment, flicker, switching, 2-digit labels and media pause on each display.
- [ ] Capture idle memory with `./run.sh --demo --debug-memory 2>&1 | tee dev15.log` and review sample gaps and RSS trend.

## Dev14 · 16 December 2026

The bar now uses the current mock artist and title. Automatic sizing uses available space and preserves the click target across pause. The media popup wraps measured titles to a second line when possible. The bar and tray popup each have independent icon size, padding and gap controls. Dev13 themes were reported working.

Locked release tests, formatting, strict Clippy, all-target checks, config validation and the offscreen Mesa GLES render passed. Live Intel and AMD testing remains open.

- [ ] Run ./run.sh --demo --scenario long-text on both systems. Check the complete title, pause twice near its right edge and try a running timer.
- [ ] Edit max_title_chars and the media width limit while playing. Check both outputs.
- [ ] Change each tray independently and verify the menu stays at its configured edge in the crowded scenario.

## Dev13 · 16 December 2026

Added named shared color palettes, per-app overrides, separate background opacity, gradient and bar interaction colors, and file watching for config/themes. Existing literal colors remain supported. The default remains Gruvbox.

The locked release build, formatting, strict Clippy, all-target checks, 71 unit tests and separate offscreen Mesa GLES test passed. The test run captured Power, Media and the hovered bar in all four palettes. Default renders for those three views matched dev12 pixel for pixel. A temporary config passed with each shipped selector, a new custom file, a local override and the complete dev12 config. Missing files, malformed colors and missing references were rejected. Direct writes and atomic rename events passed inotify tests. Live Hyprland testing is pending.

- [x] User reported positive dev12 feedback. No separate matched performance results were provided.
- [ ] On both systems switch all four themes with multiple views open. Check both bars, gradients, brackets, hover colors, opacity, launcher text and a running timer.
- [ ] While running, edit the selected palette, try an unknown color, repair it and confirm the last good appearance survives without losing state.

## Dev12 · 16 December 2026

The timer module displays the active countdown, running stopwatch and armed local alarm together. Click the large display on any tab for direct entry. Countdown presets and adjustment buttons remain. The one-shot alarm uses a real local deadline and a shell notification. It is visual only, cannot wake a machine and ends with the session. Calculator behavior is unchanged.

Rust 1.90.0 locked release, formatting, all-target checks, strict Clippy, 67 unit tests, 13 TOML files and a separate Mesa software GLES test passed. Tests cover local time resolution, Linux timerfd expiry, input validation, all three statuses with the utility closed and alarm dismissal. Live Hyprland verification remains open.

- [x] Dev11 feedback positive. Preserve the calculator.
- [ ] On each Arch machine, enter a local alarm one or two minutes ahead, start a countdown and stopwatch and close Timer while leaving the demo running. Verify all active bar entries update and the alarm appears once. Check dismissal and cancellation.
- [ ] Check 12-hour and 24-hour input, AM/PM, invalid values, Escape, scaling and the existing buttons.

## Dev11 · 16 December 2026

Added launcher-only Calculator and a Timer window with countdown, stopwatch, laps and alarm controls. Active and paused countdowns appear in the configurable timer module. Completion uses the shell's mock notification surface. Alarm scheduling, audible alerts, persistence, suspend guarantees and external services are deferred.

Rust 1.90.0 locked release, formatting, all-target checks, strict Clippy, 62 unit tests, all 13 configuration files and the separate software GLES readback test passed. Coverage includes calculator recovery, delayed countdown wakeups, hidden stopwatch behavior, launcher aliases, timer expiry and dismissal. See docs/captures in the Rust archive. Hyprland and physical GPU testing remain pending.

- [x] Dev10 user feedback was positive. Approximately 88 MB reported with everything open. Host and counter were not specified. Keep this as a rough snapshot, pending longer everyday use.
- [ ] Open both utilities via Launcher. Check calculator keyboard and pointer input and rescaling.
- [ ] Start the 10-second preset, close Timer while keeping the demo open and verify one completion card. Check both bars, pause/resume and dismissal.
- [ ] Confirm the stopwatch resumes after hiding it. Verify the live session alarm as described above.
- [ ] Check sustained idle and memory after repeated open/close cycles on both machines.

## Dev10 · 16 December 2026

The native renderer now supports independent corners on frames and images. Nested rectangular viewports crop geometry, UVs and pointer targets together. The shared row and column solver handles min/max sizes, capped fill redistribution and overconstraint. The bar exposes per-module limits. Keyboard traversal uses action identities, supports reverse navigation, and confines focus to an open tray menu. Disabled controls omit hit and traversal targets. Existing TOML files still work.

The locked Rust 1.90.0 release build, formatting, all-target check, strict Clippy, 58 unit tests, all eleven TOML files and one separate offscreen GLES test passed. Mesa llvmpipe rendered the samples. Pixel assertions cover asymmetric corners, gradient framing and intersecting viewports at 1.5×. The original dev4c target fixture remains unchanged. Software rendering does not establish GPU performance. This host denied Unix domain socket creation, so Wayland and Hyprland checks remain open.

**Historical next step at dev10** — test the then-current build. RC2 now requires the new matched checks above.

- [ ] Check Tab and Shift+Tab in Playground, Samples and Power. Confirm the disabled sample is skipped, Enter or Space activates a mock button and moving the pointer returns control.
- [ ] Open a tray menu by keyboard. Tab through commands, Escape to the icon, then test Left and Right on volume and seek sliders.
- [ ] Edit the four corner keys, try bar limits, shrink and restore tiled windows. Compare paint and input overlays at native and fractional scales. Check valid, invalid, repaired and atomically replaced files.
- [ ] Repeat section 6, including workspace switching, reconnect and an idle measurement with playback paused. Capture driver names and compare the same workload.

### Historical dev9 pre-RC audit · 16 December 2026

The original Rev 0b and current REV_0.1.md agree on the ten views and required foundation. All ten have demo paths. The tray hosts the menu and volume popup. Burst is a notification stress case. History, real application discovery, system actions and service ownership are outside this gate.

| Area | Evidence in dev9 | Remaining acceptance check |
|---|---|---|
| Rendering | Native Wayland, EGL, GLES, custom shaders, Cosmic Text, shared glyph and image caches. src/fragment.glsl uses one radius. | Set four different radii in TOML and check that fill, image and gradient border agree, including at fractional scale. |
| Clipping | src/render.rs limits each glyph to its label. Lists and grids choose visible entries. | Clip nested content and hit targets to the same viewport. Test partially visible rows and long labels in a narrow window. |
| Layout | src/layout.rs supports rows, columns, grids, overlays and fixed/auto/fill sizes. Line scales even fixed children during overflow. | Add child min/max constraints and define overflow behavior. Test shrinking a window and restoring it without overlap or hit drift. |
| Input | src/main.rs routes keys by view. Launcher, gallery, calendar and tray have navigation. src/ui/playground.rs shows a disabled sample. | Demonstrate focus moving between controls, visible keyboard focus, activation, skipping disabled controls and restoring focus after dismissal. Check both pointer and keyboard. |
| Configuration | Eleven files validate. config/bar.toml reserves space by default following user feedback. | Keep reservation enabled unless changed by agreement. Verify both settings. Exercise live valid, invalid, repaired and atomically replaced files while interacting. |
| Live acceptance | Earlier Intel retest and Radeon output removal are useful evidence. Dev9 statistics and cyan bounds confirmed by user. | Run section 6 on the same candidate on both machines. Check pink input bounds, Square/Alpha, workspace switches during media and burst, reconnect, zero outputs, sleep/wake and clean exit. |

**Audit rerun.** All archived dev9 files matched the working source before documentation updates. The existing release test binary passed 51 tests and the separately invoked offscreen GLES pixel test. In a temporary config copy, an unknown bar module returned exit status 1 and restoring it passed. This exercised startup validation only. No fresh compilation, live compositor test or hardware measurement was performed in this audit.

**Scope.** The behaviors above are the proposed sign-off checks. A retained widget tree, a particular traversal algorithm and a general theme inheritance system are implementation options. The section 6 hardware matrix and final GUI approval remain open.

### Desktop report · 2026-12-16

- [x] Ryzen 7 7800X3D, RX 9070 XT, 32 GB. All demo windows open. User screenshot image(10).webp shows one shell-lab --demo process, 10 threads, 82M memory and 0.0% CPU in btop. Reported during dev9 testing. Exact build, driver, active outputs, scale and duration are unconfirmed. Earlier Intel readings used different builds. No cause assigned to the difference.
- **Optional later preference** — a single per-window TOML scale for size, text, artwork, spacing and pointer targets. Canvas currently scales down to fit. Keep separate from compositor DPI and the Rev 0.1 acceptance criteria.

### Evidence at dev9

- [x] User screenshot confirms --debug-render statistics in the playground and media panel. Cyan paint bounds require --debug-layout. User confirmed the cyan layout boundaries work. Input hitboxes were not reported separately.

- [x] Three playground tabs, shared transitions, animated burst cards, keyboard tray navigation, seven mock scenarios and optional layout, input and render diagnostics. Preserved dev8a per-surface pacing and the locked dependency versions.
- [x] 51 unit tests, one Mesa llvmpipe GLES readback test, formatting, strict Clippy, locked release build and validation of all eleven TOML files passed. Live dev9 behavior on both Arch systems is pending.
- [ ] Run Motion on Intel and AMD. Check idle return with Media paused, switch workspaces during playback, then disable and restore one output. Repeat with debug overlays off for measurements.

### Desktop report at dev8a

- [x] Dev8a desktop report on the Ryzen 7800X3D and Radeon RX 9070 XT. Both displays worked. Disabling one display left the other usable with no duplicate bar observed. Reconnect, suspend, zero outputs and exact scaling still need separate checks.

### Evidence at dev8a

- [x] Intel laptop retest, dev8a.log. No warning reported. All 1,142 frame starts matched completions. Media suspended nine times and resumed eight times. 29 burst replays, 81 dismissals and 274 logged ping replies. Initial playground frame took 533.92 ms. Subsequent median 0.47 ms, maximum 14.60 ms. Maximum EGL swap 3.71 ms. These are client timings. Keep startup performance separate.

- [ ] **Monitor for recurrence** — Dev8 on the Intel laptop produced about four intermittent unresponsive warnings. One dialog named hyprshell.media. Wait restored responsiveness. Dismissing a burst card coincided with one incident. Repeated burst clicks alone did not reproduce it. Workspace switching is a possible trigger.
- [x] Dev8a limits each surface to one outstanding frame callback. Hidden surfaces can accumulate a single redraw request while other surfaces continue. The client requests EGL swap interval zero on Wayland, honors suspension when advertised and dispatches queued events after rendering. Media progress ticks no longer redraw bars. No TOML or dependency changes. 43 unit tests and the separate Mesa offscreen GLES test passed. The scheduling tests simulated a withheld media callback for 100 bar and burst updates, suspension and resumption, and stale callbacks after reopening. Live Hyprland reproduction is still pending.
- [ ] Switch workspaces with media playing, then paused, both with and without burst. Confirm the bar remains responsive elsewhere and previews repaint on return. Repeat with the media preview closed.

### Evidence at dev8

- [x] Intel i5-1035G1 laptop, all eight switches on and playback paused. btop showed 58M and 0.0% CPU in one snapshot. Sustained idle and matched memory tests remain open.

- [x] 40 unit tests, one separate offscreen GLES test, strict Clippy, rustfmt, locked release build and eleven TOML files passed. The Lua example produced nine entries against a stub. No live compositor or target GPU was available.
- [ ] Verify dev8 on both machines. Test single-selection handoff, right-click actions, tray focus loss, slider dragging, burst expiry and idle CPU after closing all panels.

### Evidence at dev7

- [x] User screenshot with all windows open. One shell-lab process reported 63,184 KiB RSS (61.7 MiB) and 1.2% lifetime average CPU in ps. Intel laptop. With all windows open, the user observed up to 1.1% CPU while scrolling the wallpaper picker and launcher. Idle CPU, GPU memory and RSS after repeated passes remain unmeasured.

- [x] 32 unit tests and one separate Mesa llvmpipe GLES test passed. Formatting, strict Clippy, locked release build and all seven config checks passed. Dev6 TOML also passed unchanged. Tests exercised grid resizing, partial rows, rapid page requests, cache reuse, eviction, reloading and missing files.
- [ ] Check scrolling, keyboard focus, dismissal, scaling and memory after repeated gallery passes on Intel and Radeon under Hyprland. No live compositor was available here.

### Evidence at dev6
- [x] User reported the launcher looked good and considered the latest delivered build a success. Individual input cases and hardware measurements were not reported separately.
- [x] User reported dev5 looked identical to the prior revision. Accepted for continuing GUI work.
- [x] Locked build, formatting, strict Clippy, seven TOML files, 29 unit tests and one separate offscreen GLES test passed. Tested the native XKB path with a US keymap, editing, empty results, paging, focus loss, row resizing and matching pointer and Enter IDs.
- [ ] **Verify** live focus on open, held keys and cancellation, wheel and touchpad sensitivity, stationary pointer suppression, compositor close and reopening under Hyprland. The test host denies Unix socket creation.

### Evidence at dev5
- [x] Formatting, locked check, strict Clippy, release build, 22 unit tests, seven configuration files and one separate offscreen GLES test passed.
- [x] All 48 dev4c hit-region lists matched with deterministic text measurements. Seven of nine Mesa captures were byte-identical. Only the version label changed in both playground states.
- [ ] **Verify** live Wayland input, compositor close, monitor changes and hardware performance. The build host denied Unix socket creation, preventing a headless compositor run.

## How to maintain this file

Use this checklist for current status, REV_0.1.md for scope, FEATURES.md for evidence and regression cases, and CHANGELOG.md for the sequence of changes. Keep this filename through Rev 0.1. Update the revision, date, affected rows, evidence and next step with each build or test report. Return the revised standalone file and include an identical copy in each release. Preserve completed items and record regressions. At GUI approval archive the final copy.

- [x] Implemented in source or completed work. Hardware checks are tracked separately.
- [ ] **Partial** means the stated portion exists and the remaining work follows.
- [ ] **Verify** means evidence is still needed. Record the machine, revision, steps and result.
- [ ] Unmarked open tasks remain to be implemented. Proposed tools and later work are labeled separately.

### Evidence at dev4c

- [x] Locked release, formatting, strict Clippy, 16 unit tests, validation of seven TOML files and a separate Mesa llvmpipe offscreen test passed in the dev4c build. The offscreen test covered all six surfaces, gradient endpoints and playground changes.
- [x] User feedback supports retaining the look and feel. Live TOML edits worked in earlier testing. About 50 MB reported during dev2 testing, with no measurement method or matched workload recorded.
- [ ] **Verify** current build on both Arch systems. Software rendering cannot establish hardware performance. Final GUI sign-off remains open.

## 1. Native platform and renderer

- [x] Native Wayland xdg windows and layer-shell surfaces, distinct app IDs and namespaces.
- [x] Dev8 — give each window a stable, version-independent app ID and title. Use stable layer namespaces. Allow per-view TOML overrides and document the mapping.
- [ ] Dev8 — test initial and live TOML sizing for floating windows while respecting compositor-assigned tiled sizes. Keep tiled testing usable without rules.
- [x] Dev8 — supply an optional standalone Hyprland Lua example for floating and centering. Leave the active configuration untouched.
- [x] Shared EGL context, per-surface EGL windows, OpenGL ES 3 and custom GLSL. Explicit software diagnostic mode.
- [x] Cosmic Text shaping, shared label cache and glyph atlas with coverage and color glyph rendering.
- [x] Premultiplied transparency, antialiased rounded boxes, solid borders, fills and two-color angled border gradients.
- [x] Dirty surfaces, frame callbacks and event-driven waiting for Wayland and configuration events.
- [x] Nested rectangular paint and hit clipping in the launcher and gallery. Text wraps and ellipses remain view-specific.
- [x] Independent corner radii for outer frames and images. Verify visually on both systems.
- [x] Decode sample images off the UI thread, upload textures and render icons, artwork and thumbnails with correct alpha.
- [x] Share a bounded image cache and work queue. Test reuse, eviction, bad images and rapid scrolling.
- [ ] **Partial** — output handling, integer and fractional scaling and viewporter paths exist. Complete the hardware matrix below.
- [ ] **Verify** font fallback, Nerd Fonts, Unicode, emoji, small text and transparent edges at multiple scales.

## 2. GUI engine and separation

- [x] Mouse hit testing, hover, press and selected visuals. Model state survives style changes.
- [x] dev5 separates the mock provider, read-only snapshot, typed actions, layout, widgets and TOML configuration. The renderer consumes paint commands. Preview closure is idempotent. Affected surfaces are selected by action.
- [x] Shared button state, panel, label, shape and frame primitives. Action identities are local to each scene. Shared rows and columns support fixed, auto and fill sizes. Uniform grids and top-right overlay placement share the same logical coordinates as hit testing.
- [x] Shared disabled controls and per-surface focus identities. Scenes still rebuild from snapshots.
- [x] Constrained row and column children and nested viewport clipping. View-specific positioning remains.
- [x] Wayland keyboard, XKB layout and modifiers, surface focus, key repeat, launcher arrows, Enter and Escape.
- [x] Tab traversal, reverse navigation, activation, focus ring, tray command scope and focus return. Live validation pending.
- [x] Single-line editor with caret movement, insertion, deletion, select-all and clear.
- [x] Launcher wheel input, reusable list cursor, visible selection and keyboard priority over stationary pointer.
- [x] Shared viewport clipping for scrolling lists and grids. Wheel behavior remains specific to each view.
- [x] Shared elapsed-time transitions with configurable duration, immediate zero duration, interruption and idle stop.

**Suggested component inventory** — Button, Label, Image, TextInput, Slider, ScrollView, Row, Column, Grid, Overlay, Menu and Tooltip. These names are design suggestions. Full IME, clipboard and accessibility support require separate implementation and testing later.

## 3. Mock applications

### Bar

- [x] Per-output bars, workspace highlights, clock/date, network, Bluetooth, volume, media and power preview.
- [x] Live ordering, visibility, measured or fixed widths, separate spacing, hover colors and bracket typography. Stable media target across play and pause.
- [x] WiFi, BT and volume show transient feedback only. No device toggles, utility launches or application tracking.
- [x] Tray icon pair opens the simulated tray menu panel.
- [x] Desktop dev8a dual-monitor test and one-output removal showed no duplicate bars.
- [ ] Verify reservation in both modes, reconnect, wake and zero-output recovery on dev18.
- [ ] **Decision** — original demo specified no reservation. dev4c ships with reserve_space = true after reports of windows covering the bar. Keep current behavior pending a final choice. Set false when testing alongside a reserving Python bar.

### Launcher

- [x] Mock application rows, pointer selection, configurable geometry and search field appearance.
- [x] Typing on focus, live filtering, clearing, empty results and selection reset.
- [x] 51 entries, scrolling, keyboard navigation and standalone launch. Two internal utility views open locally. External actions remain simulated.
- [x] Sample SVG category icons with adjustable size and optional letter tiles as fallback.

### Wallpaper picker

- [x] Dev8 integrates the wallpaper focus fix. Only one tile is highlighted after switching inputs or paging. No separate patch needed.
- [ ] Verify pointer and keyboard handoff under Hyprland.

- [x] Configurable grid, 72 bundled samples and pointer selection.
- [x] Load sample thumbnails through the shared cache. Exercise large collections, failed images, scrolling, keyboard selection and dismissal. Never change the wallpaper.

### Power menu

- [x] Mock power off, reboot and restart shell buttons.
- [x] Add suspend, lock and logout. Verify all six actions remain simulated. Configurable action order and visibility are optional improvements.

### Notifications

- [x] Single preview with title/body text, sample artwork, positioning, styling and inherited gradient.
- [x] Render sample artwork in the single-notification preview.
- [x] Separate burst test panel for stacking, expiry and dismissal. Replay resets mock cards. No history is stored.
- [x] Click dismissal, persistent cards, six-second expiry and replay with deadline cleanup.
- [x] Burst cards animate on entry, replay and dismissal. Tested 100 replay and dismissal cycles with immediate transitions.
- [ ] Verify animated replay and timeout under load. Single notification remains a click-dismiss reference with compositor-managed window effects.

### Desktop clock and calendar

- [x] Build the standalone clock with simulated time/date, calendar and month navigation. Add clock.toml for placement and styling. The bar time toggle covers only the bar.

### Media

- [x] Fake artist and track display, play/pause simulation and stable button width.
- [x] Add sample album art, previous and next actions and simulated progress. Test missing metadata and long titles.

### Tray and popups

- [x] Mock tray icons, hover, context menus, edge-aware placement, focus and dismissal.
- [x] Shared volume and seek slider. Volume demo lives in the tray panel.
- [x] Shared horizontal popup clamping and tray keyboard traversal.
- [ ] Verify focus changes and edge placement on both systems.
- [x] Future external tools selected — kitty with nmtui, blueman-manager and pavucontrol. No custom device managers planned.

## 4. Configuration

- [x] Named palettes, shared and per-app references, independent background opacity and nested directory watch.

- [x] Shared theme.toml and calculator, timer, bar, launcher, wallpaper, power, notifications, clock, media, tray, burst and playground TOML files.
- [x] Live reload, debounced saves and atomic replacement. Invalid candidates retain the last good configuration.
- [x] Colors and alpha, fonts, dimensions, gaps, padding, margins, radius, borders, gradients, visibility and bar module order.
- [x] Optional titles and close buttons on previews. Shared gradient fields can be overridden individually. A local border of zero permits compositor decoration.
- [x] Per-corner styling and bar limits. Deeper style inheritance and widget-level timing remain optional.
- [ ] **Verify** valid edit, invalid edit, repair and atomic editor rename during interaction on both systems. Preserve state and pointer alignment.

## 5. Playground and diagnostics

- [x] Shapes, text, layout samples, Square/Alpha controls, reset and preview switches.
- [x] **Verified on Intel Hyprland** — Square and Alpha update their sample cards in standalone RC2. The earlier report reflected an expectation that the whole playground would change.
- [x] Add font size and weight comparisons, icons, images, emoji, widget states, scrolling and animation examples.
- [x] Add layout bounds, pointer hitboxes, timing and render statistics.
- [x] Standalone launch for every view and the shared demo.
- [x] Add debug layout, rendering and input flags.

| Scenario | Exercise | Status |
|---|---|---|
| Normal | Typical desktop with all mock views | Demo, live dev18 pending |
| Empty | No apps, notifications or media | empty fixture |
| Crowded | Excess workspaces and tray icons | crowded fixture, 20 workspaces and 10 tray icons |
| Long text | Overflow, clipping, truncation and wrapping | long-text fixture. Measured wrapping implemented, live checks pending |
| Notification burst | Stacking, replacement and expiration | Mock replay and expiry implemented. Live stress pending |
| Wallpaper stress | Large set, quick scroll and cache bounds | 72 samples passed offscreen. Live stress pending |
| Animation stress | Concurrent motion, pacing and return to idle | animation fixture, live timing pending |

## 6. Hardware and release acceptance

Desktop — Ryzen 7 7800X3D, RX 9070 XT, dual 2560×1440. Laptop — 10th-generation Core i5 with Intel integrated graphics, the minimum performance target. Use matching workloads and record the actual monitor configuration. Mark unavailable counters with a reason.

| Check | AMD desktop | Intel laptop |
|---|---|---|
| Long text, row targets and right-clicks | Pending | RC2 long-text scenario tested. Clock and media right-clicks passed. User confirmed launcher and notification text fit. One launcher selection logged. Keyboard scrolling and focus alignment remain open. |
| Dynamic hover, selection and click alignment | Pending | dev15 default movement accepted. Edge checks pending |
| Bar menu alignment, switching outputs and live offsets | Pending | RC2 clock, media and tray alignment passed on one display. Live clock offset changes and recovery passed. Media and tray offset changes and switching outputs remain open. |
| Dev16b theme isolation, Apply and borders | Pending | Pending |
| Dev16a selection, menus and focus | Pending | Pending |
| Native editor, disk conflicts and demo reload | Pending | Pending |
| Overnight memory | Pending | Dev8a user reported stable memory, about 60 MB in btop in the morning. 963 matched frames and 1,197 ping replies. Log lacked timestamps and RSS. Dev15 pending. |
| Extract, build locked, run locally without installation | Pending | Pending |
| Actual GPU name and GLES version without software override | Pending | Intel UHD Graphics (ICL GT1), GLES 3.2, Mesa 26.3.2-arch1.1 |
| Alpha, edges, legibility, clipping, hit alignment and focus | Pending | Pending |
| Native and fractional DPI, changes during use | Pending | Pending |
| Enumeration, reservation and multiple outputs where available | Dev8a dual displays working. Reservation not measured | Pending |
| Unplug, reconnect, wake, zero outputs and recovery | Dev8a disabling one passed. Remaining cases pending | Pending |
| Workspace switching with media and burst | Pending | Dev8a retest clean. Monitor recurrence |
| Idle CPU, redraws and wakeups | btop 0.0% in one sample. Sustained idle pending | RC2 CPU ticks unchanged and 62,340 KiB RSS over 120 seconds paused. Redraws and wakeups remain open. |
| CPU during gallery and launcher scrolling | Pending | Up to 1.1% observed with all windows open |
| RSS and PSS at idle and under load | btop 82M all open. Matched RSS/PSS pending | Dev7 ps 61.7 MiB RSS. Dev8 btop 58M all open. Idle and PSS pending |
| GPU utilization and VRAM or shared memory | Pending | Pending |
| Frame times and smoothness under matched scenarios | Pending | Pending |
| Idle power where measurable | Pending | Pending |
| Repeated open/close and exit release resources | Pending | Pending |

For each run record date, build, host, compositor and driver, outputs, scale, refresh, scenario, duration, units, result and evidence in FEATURES.md. Compare trends without imposing an arbitrary RAM limit.

- [x] Local build.sh, run.sh, test.sh, Cargo.toml, Cargo.lock, pinned toolchain and documentation. No GTK, Qt, Quickshell or Vulkan.
- [x] Mock build leaves Python applications, startup and Hyprland rules untouched. No production socket ownership or real system actions.
- [ ] **Verify** clean extraction, rollback and safe coexistence on Arch. Document any remaining limitations and obtain final visual and interaction approval before service integration.

## 7. Proposed sequence

| Build | Focus |
|---|---|
| dev5 (delivered) | Separate mock state, UI and rendering. Extract reusable layout and widget foundations |
| dev6 (delivered) | Keyboard, focus, editable search, scrolling and launcher interaction |
| dev7 (delivered) | Images, asynchronous loading, shared cache and wallpaper picker |
| dev8 (delivered) | Window identities, floating sizes, optional Lua rules, clock, calendar, notifications, media, tray, menus and remaining mock actions |
| dev8a (laptop retest passed) | Frame pacing and workspace stall investigation |
| dev9 (delivered) | Animations, playground, debugging and stress scenarios |
| dev10 (delivered) | Corner radii, viewport clipping, constraints, keyboard focus and disabled controls |
| dev11 (delivered) | Launcher utilities, countdown status and completion card |
| dev12 (delivered) | Time entry, simultaneous bar status and local one-shot alarm |
| dev13 (delivered) | Shared named palettes and opacity |
| dev14 (delivered) | Adaptive media labels and tray sizing |
| dev15 (delivered) | Dynamic bar sizing and optional RSS logging |
| dev16 (delivered) | Standalone shared theme editor |
| dev16a (delivered) | Direct role selection and typography menus |
| dev16b (delivered) | Working copy, protected themes and preset browser |
| dev17 (delivered) | Output-specific bar menu placement and offsets |
| dev17a (delivered) | Fixed bar menu positions |
| dev18 (delivered) | Text fitting and pointer checks |
| RC1 (superseded) | File separation complete. Failed the all-target check. |
| RC2 (current) | Automated checks passed. Live regression review and profiling pending. |
| 0.1 | GUI acceptance and archived checklist |
| 0.2 or later | After approval, start real integration with native Hyprland IPC, workspaces, monitors and clock; integrate other providers separately |

Build numbers are provisional. Split work as needed. The original audit estimated roughly 55–60% overall, with rendering 80%, visual direction 90%, configuration 85%, GUI engine 40%, mock applications 55%, interaction 30% and performance validation 15%. These were subjective dev4c estimates. Use the individual checks for sign-off.

## 8. Deferred beyond Rev 0.1

Real Hyprland IPC, workspace and window tracking, D-Bus ownership, MPRIS, notifications, StatusNotifier, desktop entry discovery, launching applications, wallpaper changes, power operations, startup and installation. Preserve the Python parity ledger for these later stages.

## Revision log

| Date | Build | Evidence and change |
|---|---|---|
| 2026-12-16 | 0.1-dev4c | Initial checklist reconciled against Rev 0b, dev4c source, test records and user feedback. Six surfaces share gradients. Hardware matrix open. |
| 2026-12-16 | 0.1-dev5 | Extracted snapshot, mock actions, layout, widgets and view modules. 22 unit tests and offscreen readback passed. Hardware validation open. |
| 2026-12-16 | 0.1-dev6 | Recorded dev5 visual sign-off. Added focused mock launcher, editable search, scrolling and XKB. 29 unit tests plus offscreen readback passed. Live input pending. |
| 2026-12-16 | 0.1-dev6 feedback | Positive launcher review. Dev7 image work remains next. |
| 2026-12-16 | 0.1-dev7 | Confirmed dev6 feedback. Added shared image loading, gallery navigation, sample icons and notification artwork. 32 unit tests and GLES readback passed. Live verification pending. |
| 2026-12-16 | dev7 feedback | Recorded all-open memory and CPU snapshot. Hardware attribution pending. |
| 2026-12-16 | dev7 laptop | Confirmed Intel laptop for both measurements. Recorded observed scrolling CPU separately from the process lifetime average. |
| 2026-12-16 | dev8 scope | Fold window identity and sizing work into dev8. Skip dev7a. Tiled testing continues without rules. |
| 2026-12-16 | dev7 review | Otherwise accepted. Shared wallpaper selection fix staged for dev8. Live retest pending. |
| 2026-12-16 | 0.1-dev8 | Eight previews, shared wallpaper selection, stable identities, optional rules and bounded text cache. 40 unit tests and separate GLES test passed. Live tests pending. |
| 2026-12-16 | dev8 laptop | Recorded btop snapshot with all eight previews enabled and clarified the burst test. |
| 2026-12-16 | dev8a | Reopened workspace responsiveness. Added pacing, event dispatch and frame diagnostics. Live verification pending. |
| 2026-12-16 | dev8a laptop | No repeat of the warning during logged retest. Continue to monitor during dev9. |
| 2026-12-16 | dev8a desktop | Dual monitors and disabling one passed without duplicate bars. |
| 2026-12-16 | 0.1-dev9 | Playground samples, reusable motion, debug overlays, tray keyboard input and scenarios. 51 unit tests and separate GLES test passed. |
| 2026-12-16 | dev9 feedback | Render statistics visible. General feedback positive. |
| 2026-12-16 | dev9 feedback | Confirmed --debug-layout cyan boundaries on live desktop. |
| 2026-12-16 | dev9 audit | Compared Rev 0b to dev9, reran release tests and configuration checks. Proposed dev10 before RC1. No runtime changes. |
| 2026-12-16 | Desktop report | Recorded all-open btop snapshot and optional whole-window scaling preference. Matched profiling remains open. |
| 2026-12-16 | 0.1-dev10 | Constrained layout, corners, viewport clipping and keyboard traversal. 58 unit tests and offscreen GLES passed. Hardware verification open. |
| 2026-12-16 | dev10 feedback | All-open memory approximately 88 MB. Informal observation. |
| 2026-12-16 | 0.1-dev11 | Calculator and Timer utility views, bar integration and timer notification. Alarm preview only. |
| 2026-12-16 | 0.1-dev12 | Local alarm, editable time fields and concurrent bar indicators. Hardware checks pending. |
| 2026-12-16 | 0.1-dev13 | Shared color palettes, live file watch and compatibility checks. Live visual sign-off pending. |
| 2026-12-16 | 0.1-dev14 | Measured media titles and configurable tray icons. |
| 2026-12-17 | 0.1-dev15 | Dynamic bar spacing, emphasis, periodic memory diagnostics and Intel dev8a overnight report. |
| 2026-12-17 | 0.1-dev16 | Native theme editor, local TOML actions and file conflict checks. Hardware checks open. |
| 2026-12-17 | 0.1-dev16a | Corrected color assignments and field focus. Added searchable font menu and numeric dropdowns. |
| 2026-12-17 | 0.1-dev16b | Independent theme copies, protected presets, custom replacement checks and gradient capture tests. |
| 2026-12-17 | 0.1-dev17 | Clock, media and tray layer overlays, click remapping and independent live offsets. Live placement pending. |
| 2026-12-17 | 0.1-dev17a | Fixed menu positions independent of module width. |
| 2026-12-17 | 0.1-dev18 | Text fitting and pointer checks. Hardware review next. |
| 2026-12-17 | 0.1-rc1 preparation | Mechanical module split and static comparison complete. Rust toolchain unavailable; build, tests, hardware, profiling and sign-off pending. |
| 2026-12-17 | 0.1-rc2 | Restored shared Id after RC1 failed compilation. Automated checks passed. Live review pending. |
| 2026-12-17 | 0.1-rc2 feedback | User reported RC2 appears to work. Matched hardware checks remain open. |
| 2026-12-17 | 0.1-rc2 promotion | Promoted on user approval. Root configuration validation passed. Matched hardware checks remain open. |
| 2026-12-17 | 0.1-rc2 Intel smoke test | Standalone playground started on live Hyprland and rendered its first frame on Intel UHD. |
| 2026-12-17 | 0.1-rc2 Intel demo | Three bar menus and two right-click actions passed. Two-minute paused sample stable. Clean demo exit and bar removal confirmed. |
| 2026-12-17 | 0.1-rc2 continuation | User approved moving forward after Intel live checks. AMD verification deferred. |
| 2026-12-17 | 0.1-rc2 Intel follow-up | Long launcher and notification text accepted. Clock offsets updated, rejected invalid input, and recovered after repair. |
| 2026-12-17 | 0.1-rc2 playground feedback | User reported Square and Alpha still showed no visual change. Theme editor feedback was positive. |
| 2026-12-17 | 0.1-rc2 playground trace | Round and Fade changed internal state and submitted frames. User still saw no visible change. |
| 2026-12-17 | 0.1-rc2 playground capture | Live standalone compositor captures confirmed Square to Circle and Alpha 90% to 15%. User clarified that they expected a whole-playground change. |
| 2026-12-17 | 0.1-rc2 GUI sign-off | User approved the GUI and authorized functional integration. AMD verification remains deferred. |
