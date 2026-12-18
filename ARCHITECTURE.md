# Active architecture — Rev 0.2

## Read-only compositor snapshots

The opt-in command-line queries use src/hyprland.rs to request monitors or workspaces from Hyprland's command socket. Each opens its own connection and returns the JSON response. Response reads are bounded by time and size. The CLI branches exit before connecting to Wayland.

The opt-in live bar subscribes to Hyprland's event socket before fetching typed monitor and workspace snapshots on a worker thread. Workspace and monitor events schedule a refresh. The worker coalesces nearby events, reconnects after a failure and publishes the latest successful snapshot through a wake socket. The GUI matches each bar to its Wayland output name. The workspace snapshot carries the shared list of regular workspaces plus visible special indicators, with active styling following the globally focused monitor. All bars redraw when the shared workspace data changes. Until a snapshot is available, the bar reports that workspaces are unavailable.

Left-clicks on regular workspaces queue a typed focus request to the worker. The worker checks that the workspace still belongs to the clicked output and passes its selector as an escaped string to Hyprland's Lua dispatcher. Workspace highlights follow event-driven snapshots. The demo uses its mock workspace list and does not start the worker.

The [Hyprland IPC reference](https://wiki.hypr.land/ipc/) documents the runtime directory and query socket.

## Local clock

The live bar samples local time on startup and arms a realtime timer for the next minute boundary. The timer descriptor joins the Wayland poll loop, so the clock does not schedule redraws between minute boundaries. If the system time jumps, the timer is canceled and the loop samples the clock again. The bar and calendar share the same reading. When browsing a different month, the selected month stays in place across a clock refresh. The demo keeps its original fixed reading.

## Window switcher

The opt-in window switcher takes a Hyprland client snapshot before opening its xdg window. A worker subscribes to relevant Hyprland events and refreshes the snapshot outside the Wayland event loop. The GUI retains the order of surviving rows, appends new windows, and maps the query cursor and marked rows to their current indices by window identity. A refresh clears a pending press so releasing it cannot activate a replacement row. Once an action is selected, the snapshot stays fixed until the picker closes.

The switcher reuses the launcher's search and list rendering with title and class filters. After the picker closes, it verifies the selected address and process ID, plus the compositor's stable ID when available. Focus uses a validated hexadecimal address with Hyprland's dispatcher. Title and class data stay in process memory.

## Installed applications

The opt-in application launcher enumerates visible desktop entries through the system's GIO library. The native adapter owns the application list and copies its strings into Rust before presenting rows. On activation it revalidates the selected desktop entry and asks GIO to launch it. Terminal entries use an in-memory copy of the desktop entry, with Kitty wrapping the original Exec arguments. Explicit HTTP(S) URLs use the system browser handler. GIO is loaded at runtime only for this mode.

The application launcher ranks fuzzy name and description matches. For graphical entries it checks the selected entry's startup class, then its desktop ID, against exact classes in Hyprland's client list. The most recently focused matching window takes precedence over starting another instance. Stable desktop IDs key favorites, hidden entries, and successful activations in a project-local SQLite database. This state is loaded before opening the launcher and saved after the window closes. Save merges changed preference fields and increments activation counts in one transaction.

Desktop entry icon names resolve through XDG icon directories, theme inheritance and pixmaps. Resolved files use the bounded image decoder. An explicit Firefox database path enables bookmark results from an immutable SQLite connection. Direct URLs and bookmarks launch through GIO's default URI handler. When GIO accepts a URL, the local database records it or moves its existing record to the top of the history. A leading slash switches the list to website history and interprets a complete address as HTTPS. Shell Lab's own apps use stable launcher IDs and start through the executable's existing standalone modes.

Each client snapshot includes workspace metadata for every row. The window switcher and application launcher identify their own mapped windows by process and app ID to derive the move destination, including after either picker has moved to a different workspace. They read the destination when a move is requested and while the surface is still mapped. The application launcher resolves its desktop entry to the same window it would normally focus. After the picker closes, both modes use the same move path to check that the workspace still exists, revalidate client identities, confirm the resulting workspace, and focus the final confirmed window.

## GUI implementation and RC2 source organization

Paint::Flow fits text in physical bounds using cached Cosmic Text measurements. Layout breaks long words at grapheme boundaries and limits lines to the available height. Hit regions remain independent of text flow.

Media views share track metadata. Bar sizing measures both states and the popup wraps with the renderer’s font metrics. TrayStyle computes padded icon geometry for both views.

The active theme.toml includes its own colors and style. Presets are complete documents. Only legacy configurations without embedded colors follow the old selector. src/config/palette.rs resolves references only in color fields while constructing a candidate Config. The rendering path still receives numeric colors. The same inotify descriptor watches the config and themes directories. No new dependency or rendering pass is required.

| Boundary | Ownership |
|---|---|
| src/main.rs | Binary entry point |
| src/app/mod.rs, src/app/runtime.rs | Shared application state, argument handling, startup and event loop |
| src/app/wayland.rs, src/app/surface.rs | Protocol handlers, output/surface lifecycle, frame presentation and reload |
| src/app/input.rs, src/app/actions.rs | Input, popup ownership and typed action dispatch/invalidation |
| src/events.rs | File watching, deadlines and polling |
| src/images.rs | Worker, deduplication, decoding and eventfd wakeups |
| src/keyboard.rs | Narrow libxkbcommon FFI, compositor keymap, modifiers and cancellable repeat deadlines |
| src/input.rs | UTF-8 editor, list cursor and filtered indices into the mock catalog |
| src/config.rs | Validate and resolve TOML before changing the active configuration |
| src/state.rs | Snapshot data and typed Action values, independent of platform and graphics APIs |
| src/mock.rs, src/mock/ | Mock transitions, fixture data, scenarios and dedicated tests |
| src/ui.rs and src/ui/ | Surface routing, shared panel composition, individual panel modules, bar, playground and previews |
| src/tools.rs, src/tools/ | Public utility model API, calculator and time tools |
| src/layout.rs | Logical rectangles, row/column sizing, equal fill, overflow compression, uniform grids, anchored overlay and scaling |
| src/widgets.rs | Scene, reverse-order hit testing, button identity and feedback, shared frames, panels, shapes and labels |
| src/render.rs, src/egl.rs and GLSL | Shared text measurement, atlas and GPU resources, paint commands and presentation |

The event loop borrows a snapshot for each view. A pointer release over the pressed action routes to the provider. The view determines which surfaces need rebuilding. Hover or press feedback dirties the originating surface. A compositor close sends an explicit close intent. Reloading configuration leaves the provider intact. The GLES draw path receives a paint slice, dimensions, scale and font. Application state and input targets stay outside it.

The launcher accepts edits only during Wayland keyboard focus. The compositor provides the keymap and repeat settings. Seat loss, focus changes and closure cancel repeats. The existing poll loop waits on the earlier of reload and repeat deadlines. No typing timer runs at idle. Search results map to original catalog indices so a filtered row and Enter agree. Only visible rows produce paint commands and hits. A new query resets selection, while a row-count edit preserves it. The editor passes text and a byte-boundary caret to the renderer.

One worker accepts up to eight distinct outstanding image requests. It decodes packaged rasters to a maximum edge of 320 pixels and SVG to 192 pixels with linked images disabled. It signals completion through eventfd. Surfaces awaiting images redraw on completion. The renderer uploads premultiplied RGBA with mipmaps in the current EGL context. It shares 64 least-recently-used cache slots across views, including missing paths. The shader crops to fit and rounds corners. The gallery requests only visible tiles. Selection and scrolling remain in the mock provider.

src/pacing.rs tracks pending frame tokens independently per surface. A callback clears only its own token. Dirty state is retained while blocked. The first configure permits the initial draw. On xdg-shell v6, suspended toplevels wait for an unsuspended configure. Older versions rely on frame callbacks. The GL thread requests swap interval zero once per Wayland window after binding it. Driver waits can still occur. Accumulate decoded results until the next permitted draw. Dispatch pending Wayland events again before polling.

The first eight previews appear in Playground. Calculator and Timer use slots 8 and 9. Playground uses layout 10. src/tools/ implements session-local utility state, re-exported by src/tools.rs. Timer deadlines share the existing event loop and use monotonic time. A running stopwatch continues ticking once per second for the bar when its window closes. Local alarms resolve to the next matching real minute through localtime_r and use an absolute CLOCK_REALTIME timerfd in the poll loop. The alarm descriptor closes on cancellation or replacement. Native calls stay in src/events.rs. The mock provider owns playback and notification deadlines. Poll waits for the earliest keyboard, mock or reload deadline and also wakes for display and image events. Closing the panels drops their deadlines. src/ui/panels.rs owns shared panel composition; src/ui/panels/ contains the individual calendar, player, tray, burst, calculator and timer layouts. Slider regions map horizontal pointer position to typed actions. A 128-entry least-recently-used text cache prevents calendar labels from flushing the entire cache. The wallpaper grid shares one selection across input methods.

Window IDs follow hyprshell.NAME. Layer namespaces follow hyprshell-NAME. The shell reads xdg-shell tiled edges from v2 onward where available and leaves compositor-managed geometry alone on reload. The optional Lua example is never loaded by the program.

src/motion.rs samples monotonic elapsed time and retargets from the current interpolated value. Only active scenes request a follow-up frame through the existing pacing gate. The 96-shape wave uses one start time. Neither transitions nor overlays introduce a timer. A suspended surface catches up from elapsed time on return. src/diagnostics.rs appends noninteractive paint after hit testing. The previous per-surface frame snapshot supplies metrics. Test data comes from MockProvider::scenario and uses the same scene and input paths as normal mode.

To extend the shell, add data and actions to state.rs, simulate them in mock.rs and define the affected views in ui.rs. Add the view to src/ui and use shared layout and button bounds. Keep pixel and interaction tests independent of real desktop services. The renderer should only change for new drawing primitives.

These are foundations. Scenes are rebuilt when dirty. Per-surface keyboard focus follows action IDs across scene rebuilds. Rectangular clip stacks intersect hit targets and crop quad vertices with their original UVs. A four-component vertex attribute supplies corner radii in clockwise order from the upper left. Layout reserves child minima and distributes slack among uncapped fills. A full retained hierarchy remains optional. See [the living checklist](REV_0.1_CHECKLIST.md). The following layers describe the target design.

## Layers
- Platform: native Wayland registry, outputs, seats, xdg-shell windows and wlr-layer-shell surfaces; EGL/wayland-egl integration. Stable per-app IDs/layer namespaces; distinct test identifiers. Correct configure/ack/commit, buffer scale, input coordinates, output removal and zero-output operation. Fractional scaling and viewporter negotiated when available. Use compositor frame callbacks and avoid idle redraw loops.
- Renderer: one shared EGL/OpenGL ES 3.0 resource domain where practical; per-surface EGL surfaces, shared textures, shader programs and glyph caches. Custom GLSL for antialiased rounded shapes, borders, gradients, images and alpha compositing. Explicit clipping, premultiplied-alpha handling, correct color blending and resource teardown. Use CPU for layout/text preparation and GPU for drawing; no Vulkan backend planned. Keep render commands independent of graphics API without building a second backend now.
- Text: Cosmic Text for discovery, shaping, fallback and rasterization; own glyph atlas, layout placement and GPU blending. Cache by font/glyph/size/scale and relevant rasterization properties; support grayscale coverage and separate color glyph textures. Test Nerd Fonts, Unicode, emoji, truncation, wrapping, small sizes and transparent surfaces. No COSMIC runtime requirement.
- UI: custom retained scene/widget hierarchy with explicit ownership, stable widget IDs, geometry, hit testing, clipping, focus, pointer and keyboard input, scroll, animation and style resolution. Shared row/column/grid/overlay layout, sizing constraints, global defaults and per-widget overrides. No external GUI toolkit. Safe modules call a narrow graphics/platform interface; isolate unsafe FFI and document context/thread/lifetime invariants.
- Application: views consume typed state and emit typed UI intents. Mock provider implements all demo actions locally; later service provider supplies actual snapshots/events. The dev11 media worker publishes typed readings through a wake socket and accepts a bounded queue of playback actions. Native GIO D-Bus proxies retain cached properties; PropertiesChanged updates the cache and NameOwnerChanged triggers player discovery. An explicitly woken GLib main context dispatches notifications and GUI requests without periodic service polling. Playback requests target the unique owner of the displayed reading with a one-second method deadline. The GIO FFI is confined to src/media/gio.rs. For future live services, subscribe before initial discovery and refresh only on relevant events. The dev13 title animation is application state shared by all bars. A metadata signal retargets the visible title, using 10 ms Unicode-character replacement deadlines. Only changed text dirties bars; frame callbacks retain their independent pacing, and the final step clears the deadline. The panel reads the current metadata directly. The tray icon color mode is a scene-level option. The image worker measures source luminance during decoding, and the GLES image shader applies the chosen theme color with contrast and premultiplied alpha preserved. Color changes reuse the original cached image texture and leave other artwork unaffected. The dev15 media provider caches track ID, duration, artwork URI and playback capabilities. It samples Position on relevant events and accepts Seeked notifications, projecting time locally from the monotonic anchor and playback rate. Only an open playing media panel schedules local one-second redraw deadlines. Seek requests use a typed track ID with a revalidated selected owner and track, and drag commits on release. Local artwork is decoded read-only through the bounded image worker, using a track-aware texture cache key and a fallback label. The live media label can override the theme's font and size in bar.toml. Its chosen font is used consistently for width measurement, constrained labels, animation frames and text rendering. Renderer never knows about workspaces or MPRIS. Keep state independent of widget rebuilds on theme reload.
- Configuration: TOML theme and per-app layout files, runtime widget ordering and hierarchy, margins/gaps/rounding/colors/fonts, animation durations and visibility. Validate complete candidates atomically, debounce editor saves, preserve last valid configuration on error and report diagnostics. External shaders may support validated reload with previous program retained on failure; optional, not a Rev 0.1 gate.

## Runtime ownership
Prefer one resident process/event loop and shared caches, with independent app surfaces and selectable demo views. Keep expensive image decoding off the GUI thread; bounded thumbnail cache, no unbounded queue. Only render dirty surfaces or active animations; frame timing and debug bounds available. Remove resources for closed surfaces and disconnected outputs. Keep the loop responsive with zero outputs. Use normal floating windows or layer surfaces as appropriate; Hyprland owns compositor effects via optional separate Lua rules, not client-emulated effects.

## Hyprland IPC design and follow-up
Use std::os::unix::net::{UnixStream, UnixListener}. Resolve $XDG_RUNTIME_DIR/hypr/$HYPRLAND_INSTANCE_SIGNATURE; .socket.sock for requests, .socket2.sock for event stream. Verify protocol and Lua dispatch syntax against installed version before implementation. No Hyprland wrapper crates. Buffer complete event lines, tolerate unknown events/JSON fields, reconnect with bounded backoff, resnapshot, coalesce bursts, reject stale responses and keep last valid state on error. Distinguish successful empty outputs from failed queries. Keep blocking I/O off GUI loop. Shared service handles workspace switching and existing-window move/focus. Own a separate shell-control socket with GUI-loop ping; use isolated test sockets. D-Bus implementation candidate zbus; no real bus registration in Rev 0.1.

## Open technical items
See DEPENDENCIES.md for locked bindings and native linkage. Verify runtime linkage and font behavior on both Arch machines. OpenGL ES was selected based on suitability and the Noctalia architectural reference, not measured superiority over Vulkan. Noctalia's source is inspiration only; no code imported. Benchmark on AMD RX 9070 XT desktop and 10th-generation Intel i5 laptop; exact laptop GPU to verify. No promised RSS or power numbers.

## Standalone theme editor

The theme command uses the native xdg window slot normally used by the playground. src/editor.rs owns a transient draft. src/editor/view.rs builds scenes using the existing widgets and renderer. src/editor/storage.rs compares file snapshots, validates the proposed configuration via Config::load, preserves TOML decorations and publishes through a same-directory temporary file. New names use no-clobber hard links. Replacements use rename. The running demo handles notifications through its existing directory watch. The editor keeps its draft until an explicit reload or browse. toml_edit is now a direct dependency at the previously locked version.

The optional editor target separates role selection from palette editing. src/editor/menu.rs uses the renderer’s existing Cosmic Text database. Menu highlights and search strings stay in memory. Only a confirmed choice updates the draft.

The current file snapshot guards Apply. The last loaded or saved draft is the Restore baseline. The preset browser never writes. Save As checks src/editor/bundled.txt and verifies a custom target against its on-disk snapshot before confirmation and publication. Revert re-reads the current file. No editor preferences persist.

## Bar menus

src/bar_menu.rs maps clicks and uses fixed left (media) and right (clock and tray) bar edges. src/app/surface.rs binds the overlay to the selected wl_output and requests a top-left layer anchor with exclusive zone zero. With reservation enabled the compositor offsets the usable area. Otherwise the shell adds the bar’s top margin and height. Bar resizing updates layer margins, output changes recreate the layer, and removal closes the associated menus. No Hyprland IPC or global pointer coordinates are required.

## Service integration after GUI sign-off

Keep the GUI, renderer, layouts, demo fixtures and action tests separate from real providers. Before integrating each service, generalize its snapshot types and IDs to represent dynamic data (signed workspace IDs, actual track durations, owned metadata, stable notification and tray identities). Preserve the demo and do not add blocking socket or D-Bus I/O to the GUI event loop. The current fixed mock fields remain unchanged in RC2. Select a provider seam when beginning 0.2 rather than prematurely designing unused abstractions.
