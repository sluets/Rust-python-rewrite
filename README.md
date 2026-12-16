# Shell Lab · Rev 0.1-dev2

Native GUI experiment for Arch Linux and Hyprland. Everything on the bar is simulated, including power, volume and time. There are no commands behind the buttons, production sockets, D-Bus services, installation steps or Hyprland edits. You can keep the Python shell running. Two reserving bars can stack.

## First run

Use a writable extracted directory. From a terminal in that directory run

```sh
./build.sh
./run.sh --demo
```

The playground is a normal xdg toplevel. Hyprland may tile it. Close it with your usual window-close binding to end the entire demo. For bar-only testing, stop the terminal process with Ctrl+C. To roll back, exit and discard the extracted directory. No configuration restore is needed.

| Command | Purpose |
|---|---|
| ./run.sh --app playground | Just the playground |
| ./run.sh --app bar | Just the bars |
| ./test.sh | Formatting, check, strict Clippy, release tests and release build |
| ./test.sh --offscreen | Also exercise all six views on a Mesa surfaceless EGL pbuffer |
| ./run.sh --demo --allow-software | Explicit software diagnostic, unsuitable for performance measurements |

The scripts resolve their own directory. run.sh builds only if the binary is absent. Re-run build.sh after Rust or GLSL edits. If the extractor strips executable bits, use `chmod +x build.sh run.sh test.sh`. Cargo writes build products under target and uses its normal user cache. Rustup may fetch the pinned toolchain. A first build needs these downloads unless already cached. No vendor tree is included.

## Dependencies

Use rustup with 1.90.0, rustfmt and Clippy, a linker (Arch base-devel), pkgconf, wayland with wayland-client and wayland-egl, libffi, libglvnd with EGL, Mesa and a working GLES 3 driver. Install fonts separately if needed. JetBrains Mono matches the Python CSS. Cosmic Text uses system fallback. The protocol crates supply XML bindings. No GTK, Qt, Vulkan, Quickshell, xkbcommon or COSMIC session needed.

Cargo.lock is authoritative. The system backend of wayland-client 0.31.15 supplies the native handles to EGL. wayland-protocols 0.32.13 includes staging fractional scaling and cursor shape with its tablet protocol dependency. wayland-protocols-wlr 0.3.12 supplies layer-shell. Direct EGL and wayland-egl bindings cover a small API. glow 0.16.0 loads GLES entry points, cosmic-text 0.14.2 shapes and rasterizes, serde and toml 0.8 handle configuration. Linux poll and inotify use libc. No shell IPC in this build.

## Try the GUI

Click the whole Square card to morph it into a circle. Click Alpha to alternate 90% and 15% opacity. Reset restores the samples. Input requests a redraw independently of animation callbacks.

The four switches open independent previews. Launcher, wallpaper picker and power menu use regular xdg windows and may tile. The notification stays in the top-right corner until dismissed. Use × or the switch to close a preview. A compositor close on a preview leaves the playground running. The PWR module also toggles the power preview on Hyprland. Rows and tiles only change selection. The search field is illustrative. Wallpaper samples are procedural. No files are scanned or desktop operations performed.

The bar namespace is shell-lab-dev2. The notification namespace is shell-lab-dev2-notifications. App IDs use org.shelllab.dev2 with .lab, .launcher, .wallpaper or .power. The shipped bar requests an exclusive zone equal to its height. Hyprland accounts for the top margin. This applies to normal tiling, not necessarily fullscreen or floating windows. Set reserve_space = false for the previous overlay behavior. If you bring your old bar.toml forward, add reserve_space = true explicitly.

Edit config/theme.toml or config/bar.toml while running. Saves and editor renames trigger a 120 ms debounce. Both files must validate before either replaces the active configuration. Invalid startup files stop launch. For a recovery test, change accent to "#83a598", save, enter an invalid hex digit, then fix it. Watch stderr. Reorder modules, remove a module or move the flexible space. Save one file at a time or save both together. Keep the config directory in place.

| Setting | Accepted values |
|---|---|
| Colors | Quoted six or eight hex digits, alpha last |
| Font and size | Nonempty family, 10–32 logical pixels |
| radius, border, animation_ms | 0–64, 0–6, 0–2000 |
| height, margin, gap | size + 8 through 100, 0–100, 0–60 |
| workspace_gap | 0–60 px between workspace buttons |
| module_padding, workspace_padding | 0–60 px extra on each side, in addition to bracket slots |
| edge_padding | 0–60 px inside the bar ends |
| reserve_space | true or false |
| modules | Unique entries from the shipped list, at least one |

## Implementation and safety

src/main.rs owns the Wayland registry, configure acknowledgments, frame pacing, resizing and pointer dispatch. Each output global gets its own bar. Removed outputs drop their native window before the role and wl_surface. A closed bar stays retired until that output global is replaced. Fractional scale plus viewporter take precedence over integer buffer scaling. src/events.rs waits on the Wayland and inotify fds with no polling timer at idle.

src/ui.rs builds paint commands and hit regions from the shared model. A flexible row arranges bar modules. The playground scales a three-card layout to the window. src/render.rs batches triangles and clips glyph quads to widget boundaries. A 128-entry shaping cache and one 1024×1024 RGBA8 glyph atlas serve all windows. On atlas exhaustion, pending geometry is submitted before reuse. Coverage and color glyphs share storage with separate shader paths. GLSL uses premultiplied alpha, distance-based edges and vertical gradients.

Unsafe calls are confined to egl.rs, render.rs and events.rs. All EGL/GL operations are single-threaded. The connection outlives the display, each native window retains its display, and the shared context is current before drawing. GPU objects live until context destruction. A fatal EGL error stops the demo. Known software renderers are rejected by name unless explicitly allowed. Check the reported driver yourself.

## Validation and limitations

The locked release built on Debian x86_64 with Rust 1.90.0. ldd confirmed libwayland-client, libwayland-egl and libEGL. Five automated tests and one explicit offscreen test passed. See FEATURES.md and docs/captures for actual Mesa llvmpipe GLES 3.2 output with fallback fonts. The build environment had no target GPU or live Hyprland session. Offscreen tests check switch hit regions, close actions and pixel differences in both samples. Verify compositor events, redraw, closing, scaling and reservation on Arch.

1. Start on the Intel laptop first. Confirm Intel graphics in stderr, crisp small text, aligned clicks, idle CPU and smooth radius transitions. Check the display at native scale and your usual fractional setting.
2. Repeat on the Radeon desktop. Inspect `hyprctl layers` for exactly one shell-lab-dev2 per enabled monitor. Confirm tiled windows stop below the bar. Toggle reserve_space to compare the work area. Change the module order and height live.
3. Disconnect and reconnect each display. Check both-off recovery separately. Compare idle CPU, RSS and PSS under matched conditions. No performance targets have been certified.

This is the first subset of Rev 0.1. Single-seat mouse input only. No keyboard navigation, full layout tree, image widgets, real app search, wallpaper changes, keyboard focus handling or system services. Narrow layouts clip labels. Extreme font sizes can clip samples. Cursor shape depends on compositor support. Older compositors without preferred scale or fractional protocols have limited scaling support. No GPU reset recovery or overnight validation yet.

The original active planning documents are preserved under docs/rev0b for context. Historical links there refer to the separate baseline archive. Python code and private assets are intentionally excluded.
