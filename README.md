# Shell Lab · Rev 0.1-dev7

Native GUI experiment for Arch Linux and Hyprland. Everything on the bar is simulated, including power, volume and time. There are no commands behind the buttons, production sockets, D-Bus services, installation steps or Hyprland edits. You can keep the Python shell running. Two reserving bars can stack.

WiFi, BT and volume show hover and press feedback only. Their future targets are nmtui, Blueman and pavucontrol. This build launches nothing and tracks no utility windows.

## Dev7 scope

This release adds a shared image cache, launcher icons, notification artwork and an interactive wallpaper gallery. All seven dev6 TOML files work unchanged. Keep the old folder intact for rollback. See [the checklist](REV_0.1_CHECKLIST.md) and [architecture](ARCHITECTURE.md). Use [the evidence ledger](FEATURES.md) for comparison details. Historical links and original Python references are available in the separate project packet.

## First run

Use a writable extracted directory. From a terminal in that directory run

```sh
./build.sh
./run.sh --demo
```

The playground is a normal xdg toplevel. Hyprland may tile it. Close it with your usual window-close binding to end the entire demo. For bar-only testing, stop the terminal process with Ctrl+C. To roll back, exit and discard the extracted directory. No configuration restore is needed.

| Command | Purpose |
|---|---|
| ./run.sh --app wallpaper | Open only the sample gallery |
| ./run.sh --app launcher | Open only the mock launcher and exit on dismissal |
| ./run.sh --app playground | Just the playground |
| ./run.sh --app bar | Just the bars |
| ./test.sh | Formatting, check, strict Clippy, release tests and release build |
| ./test.sh --offscreen | Also exercise all six views on a Mesa surfaceless EGL pbuffer |
| ./run.sh --demo --allow-software | Explicit software diagnostic, unsuitable for performance measurements |

The scripts resolve their own directory. run.sh builds only if the binary is absent. Re-run build.sh after Rust or GLSL edits. If the extractor strips executable bits, use `chmod +x build.sh run.sh test.sh`. Cargo writes build products under target and uses its normal user cache. Rustup may fetch the pinned toolchain. A first build needs these downloads unless already cached. No vendor tree is included.

## Dependencies

Use rustup with 1.90.0, rustfmt and Clippy, a linker (Arch base-devel), pkgconf, wayland with wayland-client and wayland-egl, libffi, libglvnd with EGL, Mesa and a working GLES 3 driver. Install fonts separately if needed. JetBrains Mono matches the Python CSS. Cosmic Text uses system fallback. The protocol crates supply XML bindings. No GTK, Qt, Vulkan, Quickshell or COSMIC session needed. The shell links the system libxkbcommon.so.0 (Arch package libxkbcommon). The keyboard test reads the US layout from xkeyboard-config. Image decoding uses image 0.25.8 and resvg 0.45.1. No additional system image libraries are required.

Cargo.lock is authoritative. The system backend of wayland-client 0.31.15 supplies the native handles to EGL. wayland-protocols 0.32.13 includes staging fractional scaling and cursor shape with its tablet protocol dependency. wayland-protocols-wlr 0.3.12 supplies layer-shell. Direct EGL and wayland-egl bindings cover a small API. glow 0.16.0 loads GLES entry points, cosmic-text 0.14.2 shapes and rasterizes, serde and toml 0.8 handle configuration. Linux poll and inotify use libc. No shell IPC in this build.

## Try the GUI

The four switches open previews. You can also use PWR on the bar. The launcher logs a simulated choice and closes. Wallpaper thumbnails come from bundled samples and no power action executes. Use the playground switch to dismiss any preview. For normal windows you can also use your compositor close binding. The notification remains open for layout work. Make sure the terminal prints Shell Lab 0.1.0-dev6.

### Gallery and image checks

Run `./run.sh --app wallpaper`. Scroll through the 72 samples. Click to select and log a path while keeping the grid open. Use arrows, Page Up, Page Down, Home and End to navigate. Enter logs the selection and closes the picker. Escape dismisses it. The desktop wallpaper stays unchanged. Try changing the grid dimensions in config/wallpaper.toml while the last item is selected.

In config/launcher.toml set `enabled = false` under `[icons]` to restore letter tiles. Set it back to true and edit `size = 36` to compare sizes. The 17 sample designs represent categories. Desktop entry and icon theme lookup come later. Toggle show_art in config/notifications.toml to compare notification layouts.

Only bundled paths are read. Missing images use the fallback until cache eviction or restart. Restart after replacing an asset. TOML reload remains live.

### Launcher check

Run `./run.sh --app launcher` for a single test, or use the Launcher switch in the demo to reopen repeatedly. The mock catalog contains 50 entries. It never scans the desktop or runs a command. The first six entries match dev5.

- Type once the window has keyboard focus. Try `fire`, Down, Enter. Expect `mock launch: Firefox Nightly` in the terminal. A click on the same result uses the same ID. Escape cancels. Reopening starts with an empty query.
- Use Left, Right, Home, End, Backspace and Delete for editing. Ctrl+A selects the full field. Ctrl+U clears it. Search is a case-insensitive name substring. With no matches, Enter leaves the launcher open.
- Hold Up or Down to repeat at the compositor rate. Page Up and Page Down move by the configured number of rows. Scroll the wheel and verify that selection stays visible. With the pointer parked over a result, type or move by keyboard. Mouse selection resumes on motion. Change launcher.toml rows from 6 to 3 and back during a search.
- Move focus away while holding a key. Repeat must stop. Return and verify that the query survives. The normal window relies on compositor focus. In layer mode the launcher requests on-demand keyboard focus with layer-shell v4 and may require a click. Use position = "window" for older layer-shell implementations. Other keyboard-focused previews accept Escape.
- The field uses a steady caret and a 512-byte limit. Editing moves by Unicode scalar, with basic left-to-right caret positioning. Full bidirectional caret layout, mouse caret placement, partial selection, compose sequences, IME, clipboard and accessibility remain open. Wheel input accumulates vertical axis units into row steps. Check sensitivity with your mouse or touchpad.


## Live configuration

Start with this revision’s config folder. Keep your original copies. You can bring over dev2 theme.toml and bar.toml. The five new files must be present. Run `./run.sh --check-config` to validate all seven without a Wayland connection. During use, saving a file or renaming one into config triggers a 120 ms debounce. The entire candidate must validate. Errors go to stderr, leaving the previous UI and mock state intact. Keep the directory itself in place.

Edit the existing keys above [style]. Every [style] section can override individual theme.toml keys. Remove or comment out an override to restore inheritance. Colors use quoted RRGGBB or RRGGBBAA, alpha last. For example, try these lines in the existing launcher [style] section.

```toml
background = "#282828e0"
size = 16
radius = 8
hover = "#8ec07c"
selected = "#fe8019"
```

The hover and selected colors default to secondary and accent. Global keys include font, size (10–32), border (0–6), radius (0–64), animation_ms (0–2000), background, foreground, accent, secondary and panel. Animation timing applies to the playground shape. The bar height must exceed the resolved bar font size by at least 8 pixels.

| File in config/ | Main controls |
|---|---|
| theme.toml | Shared typography, colors, animation and frame defaults |
| bar.toml | Reorder or remove unique modules. Space absorbs slack. Height up to 100, margin 0–100. gap, workspace_gap, workspace_padding, module_padding and edge_padding accept 0–60. reserve_space defaults to true in the shipped file. Two reserving bars can stack. |
| launcher.toml | Rows 1–6, search_height 24–120, item dimensions for rows, minimum 240×32. [icons] enabled and size 12–96, capped to fit |
| wallpaper.toml | Columns 1–8 and rows 1–6, item dimensions for thumbnails, minimum 80×48 |
| notifications.toml | show_art, text block dimensions minimum 120×40, artwork side follows item_height |
| power.toml | Three buttons, each at least 90×72 |
| playground.toml | Cards at least 140×140, switch_height 32–130. Use position = "window". |

### Shared borders

The [border_gradient] table in config/theme.toml sets the outer frame for the bar, launcher, wallpaper picker, notifications, power menu and playground. Save edits for live reload. Each component file can include its own [border_gradient] table with only the fields you want to override. For example, append this to notifications.toml to keep both theme colors and rotate the gradient.

```toml
[border_gradient]
angle = 90
```

Use enabled = false in the local gradient table for a solid accent frame. To let Hyprland supply the entire border, set border = 0 inside the component’s existing [style] table. This leaves the shared theme unchanged. No compositor rules are installed.

When upgrading from dev4b, move your [border_gradient] table from bar.toml to the end of theme.toml to share it. Keeping it in bar.toml preserves the bar override. Without a global table, supply enabled, start and end together for a local gradient.

### Bar sizing and hover

Edit config/bar.toml and save to reload. Keep gap and padding above all tables. Existing dev3a files work. Copy the desired tables from the shipped file to expose the controls.

- **[border_gradient]** controls the outer frame. Set enabled = true with start and end colors in #RRGGBB or #RRGGBBAA form. The optional angle is an integer in degrees clockwise from left to right. Use 0 for horizontal, 90 for top to bottom and 180 to reverse horizontal. The gradient follows the physical angle, so on a wide thin bar use angles close to 90 for a strong vertical change. Set enabled = false for a solid accent border. The existing border thickness and radius still apply. A thickness of zero hides the frame.
- **[widths]** accepts workspaces (each number), media, network, bluetooth, volume, clock and power. Zero or omitted uses Cosmic Text advances plus bracket slots and twice the relevant padding. A value from 1 to 3840 sets the complete button and pointer width in logical pixels. It overrides padding. Narrow targets shrink type to fit, so start near the natural width. If the row exceeds the output, buttons and gaps compress together. The space module takes any slack.
- **[brackets]** accepts enabled, font, size (6–96), bold and active color. Omit font to follow the bar font and size to follow its size plus two. Keep the height large enough for the font. Enabled brackets reserve measured space even at rest to avoid jitter. Disable them for minimum spacing.
- **[hover]** applies to every bar button. background falls back to panel, text to the style hover color and brackets to hover text. Optional border draws a one-pixel outline. pressed sets the top of the pressed gradient. Use six or eight hex digits. Explicit hover settings override inherited colors.
- To check media, click near the right edge of the playing title twice without moving. The paused label centers in the same button. Automatic sizing reserves the wider state. Setting media to a positive width locks both to that width.

All five view files use logical pixels. width (200–3840) and height (80–2160) set the preferred size. item_width and item_height are capped at 1600 and 800. padding (0–96) is the minimum inset in the design before scaling. gap (0–64) separates items. Content is centered and shrinks proportionally to fit. Extra space stays around the content. Choose a larger surface or smaller items if text is too small. title controls the in-view heading. Each preview accepts `show_close = true` above [style] to restore × independently of title. It defaults to false when omitted and reloads live. Very large fonts can clip.

### Placement

- `position = "window"` gives Hyprland an ordinary xdg toplevel. The compositor controls its actual dimensions and location. The requested size is used at creation when the compositor leaves it unspecified. Live width and height edits change the content bounds. Reopen to request new initial dimensions. The playground always uses this mode.
- Previews can also use `"center"`, `"top-left"`, `"top-right"`, `"bottom-left"` or `"bottom-right"` for a layer-shell overlay. The compositor chooses the output. Corner placements use margin (0–300). Changing placement between window and overlay recreates the surface while retaining selection. If an overlay covers its switch, enable show_close live to dismiss it. The notification starts at top-right. Without layer-shell, previews fall back to normal windows in playground-only mode.
- The bar uses shell-lab-dev3. Overlay namespaces append the view name. Window IDs use org.shelllab.dev3 with .lab, .launcher, .wallpaper, .notifications or .power. No rules are installed.

### Playground diagnostic

Click anywhere on Square and Alpha. Look for selected borders, a circle, reversed gradient and 15% opacity. Reset restores both samples. If the visible frame stays unchanged, run `env SHELL_LAB_TRACE=1 ./run.sh --app playground` and compare the circle, faded and animating flags with docs/captures/lab.png and after.png. Set animation_ms = 0 in the playground [style] section to skip interpolation. The trace reports client-side state before presentation. It does not prove the compositor displayed a frame.

## Implementation and safety

src/main.rs owns the Wayland registry, configure acknowledgments, frame pacing, resizing and pointer dispatch. Each output global gets its own bar. Removed outputs drop their native window before the role and wl_surface. A closed bar stays retired until that output global is replaced. Fractional scale plus viewporter take precedence over integer buffer scaling. src/events.rs waits on the Wayland, inotify and image completion fds with no polling timer at idle.

src/ui.rs routes read-only snapshots to the views in src/ui/. The mock provider owns the data and handles actions. Shared widgets produce paint commands and hit regions. A flexible row arranges bar modules. The playground scales a three-card layout to the window. src/render.rs batches triangles and clips glyph quads to widget boundaries. A 128-entry shaping cache and one 1024×1024 RGBA8 glyph atlas serve all windows. On atlas exhaustion, pending geometry is submitted before reuse. Coverage and color glyphs share storage with separate shader paths. GLSL uses premultiplied alpha, distance-based edges and vertical gradients.

Unsafe calls are confined to egl.rs, render.rs, events.rs, keyboard.rs and images.rs. All EGL/GL operations are single-threaded. The connection outlives the display, each native window retains its display, and the shared context is current before drawing. Eviction deletes image textures while the context is current. A fatal EGL error stops the demo. Known software renderers are rejected by name unless explicitly allowed. Check the reported driver yourself.

## Validation and limitations

The locked release built on Debian x86_64 with Rust 1.90.0. ldd confirmed libwayland-client, libwayland-egl and libEGL. 32 unit tests and one explicit offscreen test passed. See FEATURES.md and docs/captures for actual Mesa llvmpipe GLES 3.2 output with fallback fonts. The build environment had no target GPU or live Hyprland session. Unit tests check configuration, hit regions and close actions. Offscreen readback checks both sample changes using deterministic fixtures in tests/defaults. Verify compositor events, redraw, closing, scaling and reservation on Arch.

1. Start on the Intel laptop first. Confirm Intel graphics in stderr, crisp small text, aligned clicks, idle CPU and smooth radius transitions. Check the display at native scale and your usual fractional setting.
2. Repeat on the Radeon desktop. Inspect `hyprctl layers` for exactly one shell-lab-dev3 per enabled monitor. Confirm tiled windows stop below the bar. Toggle reserve_space to compare the work area. Change the module order and height live.
3. Disconnect and reconnect each display. Check both-off recovery separately. Compare idle CPU, RSS and PSS under matched conditions. No performance targets have been certified.

Rev 0.1 remains in development. Single-seat mouse and keyboard. Launcher and gallery navigation is implemented. Other widgets still need general focus traversal. No full layout tree, real app discovery, wallpaper changes or system services. Narrow layouts clip labels. Extreme font sizes can clip samples. Cursor shape depends on compositor support. Older compositors without preferred scale or fractional protocols have limited scaling support. No GPU reset recovery or overnight validation yet.

The original active planning documents are preserved under docs/rev0b for context. Historical links there refer to the separate baseline archive. Python code and private assets are intentionally excluded.
