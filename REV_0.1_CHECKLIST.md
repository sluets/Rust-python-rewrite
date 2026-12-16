# Rev 0.1 | Living GUI checklist

**Updated 2026-12-16 · Current build 0.1-dev7 · Visual baseline dev4c · Milestone open**

The six existing surfaces establish the look and feel. The biggest gaps are reusable widgets and focus traversal, missing mock views and hardware validation. Keep all desktop data simulated until GUI approval.

**Next proposed build — dev8.** Clock and calendar, notification bursts, media, tray, menus and remaining simulated actions. Keep real .desktop discovery and themed icon lookup for integration.

### Evidence at dev7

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
- [ ] **Partial** — generalize sample animation timing to reusable transitions with configurable duration, immediate zero-duration behavior and idle stop.

**Suggested component inventory** — Button, Label, Image, TextInput, Slider, ScrollView, Row, Column, Grid, Overlay, Menu and Tooltip. These names are design suggestions. Full IME, clipboard and accessibility support require separate implementation and testing later.

## 3. Mock applications

### Bar

- [x] Per-output bars, workspace highlights, clock/date, network, Bluetooth, volume, media and power preview.
- [x] Live ordering, visibility, measured or fixed widths, separate spacing, hover colors and bracket typography. Stable media target across play and pause.
- [x] WiFi, BT and volume show transient feedback only. No device toggles, utility launches or application tracking.
- [ ] Add tray icons and menus. Consider configurable icons for text placeholders.
- [ ] **Verify** one bar per output, usable work area, no duplicates or migration after reconnect. Test both reservation modes.
- [ ] **Decision** — original demo specified no reservation. dev4c ships with reserve_space = true after reports of windows covering the bar. Keep current behavior pending a final choice. Set false when testing alongside a reserving Python bar.

### Launcher

- [x] Mock application rows, pointer selection, configurable geometry and search field appearance.
- [x] Typing on focus, live filtering, clearing, empty results and selection reset.
- [x] 50 simulated entries, scrolling, keyboard navigation, Escape, standalone launch and mock-only click or Enter activation.
- [x] Sample SVG category icons with adjustable size and optional letter tiles as fallback.

### Wallpaper picker

- [x] Configurable grid, 72 bundled samples and pointer selection.
- [x] Load sample thumbnails through the shared cache. Exercise large collections, failed images, scrolling, keyboard selection and dismissal. Never change the wallpaper.

### Power menu

- [x] Mock power off, reboot and restart shell buttons.
- [ ] Add suspend, lock and logout. Verify all six actions remain simulated. Configurable action order and visibility are optional improvements.

### Notifications

- [x] Single preview with title/body text, sample artwork, positioning, styling and inherited gradient.
- [x] Render sample artwork in the single-notification preview.
- [ ] Add a separate stacked burst scenario.
- [ ] Simulate click dismissal, timeout, persistent notifications, appearance and dismissal animations. Check replacement and cleanup under bursts.

### Desktop clock and calendar

- [ ] Build the standalone clock with simulated time/date, calendar and month navigation. Add clock.toml for placement and styling. The bar time toggle covers only the bar.

### Media

- [x] Fake artist and track display, play/pause simulation and stable button width.
- [ ] Add sample album art, previous and next actions and simulated progress. Test missing metadata and long titles.

### Tray and popups

- [ ] Mock tray icons, hover, context menus, edge-aware placement, focus and dismissal.
- [ ] Build reusable slider and popup controls. The original volume slider demo remains in scope pending a decision on keeping it in the playground only.
- [x] Future external tools selected — kitty with nmtui, blueman-manager and pavucontrol. No custom device managers planned.

## 4. Configuration

- [x] Shared theme.toml and bar, launcher, wallpaper, power, notifications and playground TOML files.
- [x] Live reload, debounced saves and atomic replacement. Invalid candidates retain the last good configuration.
- [x] Colors and alpha, fonts, dimensions, gaps, padding, margins, radius, borders, gradients, visibility and bar module order.
- [x] Optional titles and close buttons on previews. Shared gradient fields can be overridden individually. A local border of zero permits compositor decoration.
- [ ] **Partial** — extend layout hierarchy, widget-level overrides, animation timing and per-corner settings as shared widgets arrive.
- [ ] **Verify** valid edit, invalid edit, repair and atomic editor rename during interaction on both systems. Preserve state and pointer alignment.

## 5. Playground and diagnostics

- [x] Shapes, text, layout samples, Square/Alpha controls, reset and preview switches.
- [ ] **Verify** Square and Alpha visibly change on Hyprland. Earlier clicks logged without an obvious change. Later offscreen samples differed.
- [ ] Add font size and weight comparisons, icons, images, emoji, widget states, scrolling and animation examples.
- [ ] Add layout bounds, pointer hitboxes, timing and render statistics.
- [ ] **Partial** — demo, bar, playground, launcher and wallpaper entry points work. Proposed individual launches also cover clock, power and notifications. Proposed flags include --debug-layout, --debug-render and --debug-input.

| Scenario | Exercise | Status |
|---|---|---|
| Normal | Typical desktop with all mock views | Partial |
| Empty | No apps, notifications or media | Open |
| Crowded | Excess workspaces and tray icons | Open |
| Long text | Overflow, clipping, truncation and wrapping | Open |
| Notification burst | Stacking, replacement and expiration | Open |
| Wallpaper stress | Large set, quick scroll and cache bounds | 72 samples passed offscreen. Live stress pending |
| Animation stress | Concurrent motion, pacing and return to idle | Open |

## 6. Hardware and release acceptance

Desktop — Ryzen 7 7800X3D, RX 9070 XT, dual 2560×1440. Laptop — 10th-generation Core i5 with Intel integrated graphics, the minimum performance target. Use matching workloads and record the actual monitor configuration. Mark unavailable counters with a reason.

| Check | AMD desktop | Intel laptop |
|---|---|---|
| Extract, build locked, run locally without installation | Pending | Pending |
| Actual GPU name and GLES version without software override | Pending | Pending |
| Alpha, edges, legibility, clipping, hit alignment and focus | Pending | Pending |
| Native and fractional DPI, changes during use | Pending | Pending |
| Enumeration, reservation and multiple outputs where available | Pending | Pending |
| Unplug, reconnect, wake, zero outputs and recovery | Pending | Pending |
| Idle CPU, redraws and wakeups | Pending | Pending |
| RSS and PSS at idle and under load | Pending | Pending |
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
| dev8 | Clock, calendar, notifications, media, tray, menus and remaining mock actions |
| dev9 | Animations, playground, debugging and stress scenarios |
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
