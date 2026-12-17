# Rev 0.1 | Living GUI checklist

**Updated 2026-12-16 · Current build 0.1-dev9 · Visual baseline dev4c · Milestone open**

The playground, bar and eight previews use simulated data. General focus traversal, layout constraints, clipping, independent corner radii and full hardware validation remain open.

**Next proposed step — RC1 preparation.** Review open GUI requirements, address gaps and run matched hardware checks before considering GUI acceptance. Keep real services deferred.

### Evidence at dev9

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
- [ ] **Partial** — glyphs clip to label bounds. Add nested widget and scroll viewport clipping, wrapping and predictable truncation.
- [ ] Add independent corner radii.
- [x] Decode sample images off the UI thread, upload textures and render icons, artwork and thumbnails with correct alpha.
- [x] Share a bounded image cache and work queue. Test reuse, eviction, bad images and rapid scrolling.
- [ ] **Partial** — output handling, integer and fractional scaling and viewporter paths exist. Complete the hardware matrix below.
- [ ] **Verify** font fallback, Nerd Fonts, Unicode, emoji, small text and transparent edges at multiple scales.

## 2. GUI engine and separation

- [x] Mouse hit testing, hover, press and selected visuals. Model state survives style changes.
- [x] dev5 separates the mock provider, read-only snapshot, typed actions, layout, widgets and TOML configuration. The renderer consumes paint commands. Preview closure is idempotent. Affected surfaces are selected by action.
- [x] Shared button state, panel, label, shape and frame primitives. Action identities are local to each scene. Shared rows and columns support fixed, auto and fill sizes. Uniform grids and top-right overlay placement share the same logical coordinates as hit testing.
- [ ] **Partial** — extend the current flat scene with retained widget identities, ownership, focus and disabled states. Current actions identify clickable targets within a surface.
- [ ] **Partial** — add nested min/max constraints, general overlay anchoring and scroll clipping. Some internal child placement still uses view-specific calculations.
- [x] Wayland keyboard, XKB layout and modifiers, surface focus, key repeat, launcher arrows, Enter and Escape.
- [ ] **Partial** — add focus traversal between multiple widgets and extend navigation to other views.
- [x] Single-line editor with caret movement, insertion, deletion, select-all and clear.
- [x] Launcher wheel input, reusable list cursor, visible selection and keyboard priority over stationary pointer.
- [ ] General scroll containers with nested clipping and scrolling grids.
- [x] Shared elapsed-time transitions with configurable duration, immediate zero duration, interruption and idle stop.

**Suggested component inventory** — Button, Label, Image, TextInput, Slider, ScrollView, Row, Column, Grid, Overlay, Menu and Tooltip. These names are design suggestions. Full IME, clipboard and accessibility support require separate implementation and testing later.

## 3. Mock applications

### Bar

- [x] Per-output bars, workspace highlights, clock/date, network, Bluetooth, volume, media and power preview.
- [x] Live ordering, visibility, measured or fixed widths, separate spacing, hover colors and bracket typography. Stable media target across play and pause.
- [x] WiFi, BT and volume show transient feedback only. No device toggles, utility launches or application tracking.
- [x] Tray icon pair opens the simulated tray menu panel.
- [x] Desktop dev8a dual-monitor test and one-output removal showed no duplicate bars.
- [ ] Verify reservation in both modes, reconnect, wake and zero-output recovery on dev9.
- [ ] **Decision** — original demo specified no reservation. dev4c ships with reserve_space = true after reports of windows covering the bar. Keep current behavior pending a final choice. Set false when testing alongside a reserving Python bar.

### Launcher

- [x] Mock application rows, pointer selection, configurable geometry and search field appearance.
- [x] Typing on focus, live filtering, clearing, empty results and selection reset.
- [x] 50 simulated entries, scrolling, keyboard navigation, Escape, standalone launch and mock-only click or Enter activation.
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

- [x] Shared theme.toml and bar, launcher, wallpaper, power, notifications, clock, media, tray, burst and playground TOML files.
- [x] Live reload, debounced saves and atomic replacement. Invalid candidates retain the last good configuration.
- [x] Colors and alpha, fonts, dimensions, gaps, padding, margins, radius, borders, gradients, visibility and bar module order.
- [x] Optional titles and close buttons on previews. Shared gradient fields can be overridden individually. A local border of zero permits compositor decoration.
- [ ] **Partial** — extend layout hierarchy, widget-level overrides, animation timing and per-corner settings as shared widgets arrive.
- [ ] **Verify** valid edit, invalid edit, repair and atomic editor rename during interaction on both systems. Preserve state and pointer alignment.

## 5. Playground and diagnostics

- [x] Shapes, text, layout samples, Square/Alpha controls, reset and preview switches.
- [ ] **Verify** Square and Alpha visibly change on Hyprland. Earlier clicks logged without an obvious change. Later offscreen samples differed.
- [x] Add font size and weight comparisons, icons, images, emoji, widget states, scrolling and animation examples.
- [x] Add layout bounds, pointer hitboxes, timing and render statistics.
- [x] Standalone launch for every view and the shared demo.
- [x] Add debug layout, rendering and input flags.

| Scenario | Exercise | Status |
|---|---|---|
| Normal | Typical desktop with all mock views | Demo, live dev9 pending |
| Empty | No apps, notifications or media | empty fixture |
| Crowded | Excess workspaces and tray icons | crowded fixture, 20 workspaces and 10 tray icons |
| Long text | Overflow, clipping, truncation and wrapping | long-text fixture. General wrapping open |
| Notification burst | Stacking, replacement and expiration | Mock replay and expiry implemented. Live stress pending |
| Wallpaper stress | Large set, quick scroll and cache bounds | 72 samples passed offscreen. Live stress pending |
| Animation stress | Concurrent motion, pacing and return to idle | animation fixture, live timing pending |

## 6. Hardware and release acceptance

Desktop — Ryzen 7 7800X3D, RX 9070 XT, dual 2560×1440. Laptop — 10th-generation Core i5 with Intel integrated graphics, the minimum performance target. Use matching workloads and record the actual monitor configuration. Mark unavailable counters with a reason.

| Check | AMD desktop | Intel laptop |
|---|---|---|
| Extract, build locked, run locally without installation | Pending | Pending |
| Actual GPU name and GLES version without software override | Pending | Intel UHD Graphics (ICL GT1), GLES 3.2, Mesa 26.3.2-arch1.1 |
| Alpha, edges, legibility, clipping, hit alignment and focus | Pending | Pending |
| Native and fractional DPI, changes during use | Pending | Pending |
| Enumeration, reservation and multiple outputs where available | Dev8a dual displays working. Reservation not measured | Pending |
| Unplug, reconnect, wake, zero outputs and recovery | Dev8a disabling one passed. Remaining cases pending | Pending |
| Workspace switching with media and burst | Pending | Dev8a retest clean. Monitor recurrence |
| Idle CPU, redraws and wakeups | Pending | Pending |
| CPU during gallery and launcher scrolling | Pending | Up to 1.1% observed with all windows open |
| RSS and PSS at idle and under load | Pending | Dev7 ps 61.7 MiB RSS. Dev8 btop 58M all open. Idle and PSS pending |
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
| RC1 | Matched hardware checks, profiling, regression review and documentation |
| 0.1 | GUI acceptance and archived checklist |
| 0.2 or later | After approval, start real integration with native Hyprland IPC and workspaces |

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
