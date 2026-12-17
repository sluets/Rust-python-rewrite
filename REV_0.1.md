# Rev 0.1 — GUI proof of concept
Status — RC2 automated checks passed, hardware acceptance pending. See [the living checklist](REV_0.1_CHECKLIST.md) for current evidence and open work. Goal: render all agreed views using the final stack, not a temporary toolkit or screenshot. No real desktop actions or service ownership.

## Views
| View | Simulated content and interaction |
|---|---|
| Bar | Per-output layer surfaces; workspace highlight, clock, media, network, Bluetooth, volume, tray and power; rearrange modules live |
| Calculator | Launcher entry, keypad and arithmetic preview |
| Timer | Session countdown, bar status, notification, stopwatch, laps, editable fields and one-shot local alarm |
| Launcher | Fake apps/icons, editable search, filtering, keyboard and pointer selection, scroll, Escape; two internal utility views and simulated external actions |
| Wallpaper picker | Sample thumbnails, grid, scroll, keyboard selection; no wallpaper changes |
| Power | Shutdown/reboot/suspend/lock/logout and reference restart action; mock only |
| Clock | Fake time/date, calendar display and navigation |
| Notifications | Sample titles/body/icons, stacked stress scenario and single-notification reference mode, dismissal/timeout simulation |
| Media | Fake album art/title/artist, previous/play/pause/next, simulated progress |
| Tray | Fake icons and menus, no StatusNotifier registration |
| Popups | Volume slider, menu positioning, dismissal and focus |
| Playground | Shapes, text comparison sizes, icons/images, layout, all widget states, scrolling, animation and debug overlays |

## Required foundation
Native Wayland xdg and layer-shell surfaces; EGL and GLES 3.0 hardware rendering; custom shaders; Cosmic Text; shared glyph/image resources; transparency, rounded corners (including per-corner), borders, gradients, clipping, image rendering; row/column/grid/overlay layout with fixed/auto/fill and constraints; pointer, scroll, focus, keyboard navigation and basic editable text; visual hover/press/selected/disabled states; animations; runtime TOML styles and layouts. Support multiple outputs and scaling; validate fractional-scale path on hardware. Do not claim complete IME/accessibility/clipboard support until tested; these need explicit implementation later.

## Configuration and test interface (proposed)
config/theme.toml, bar.toml, launcher.toml, wallpaper.toml, clock.toml, power.toml, notifications.toml; shared defaults and per-module overrides. Edits reload without restart/recompile; bad edits preserve last good UI. Demo scenarios: normal, empty, crowded, long text, notification bursts, wallpaper stress, animation stress. Proposed commands: ./build.sh; ./run.sh --demo; ./run.sh --app bar|launcher|wallpaper|clock|power|notifications|playground; --debug-layout, --debug-render, --debug-input. Scripts resolve paths relative to their own folder. The original demo proposed no reserved bar space. The dev4c default reserves space to keep tiled windows clear. Set reserve_space = false to restore overlay behavior. The final default remains open. The demo has no production socket, no launching apps, power operations, wallpaper changes, notification daemon or real media control. No install scripts required.

## Acceptance criteria

Track individual checks in REV_0.1_CHECKLIST.md. Final acceptance is pending.
- Build on Arch with locked dependencies and no GUI framework; run from extracted folder without installing shell.
- Every listed view renders via actual GLES and Cosmic Text, interacts with mock state; verify AMD and Intel hardware paths (no silent software fallback).
- Live working-copy activation, shared color references, typography, gaps, rounding, dimensions, visibility and module arrangement; invalid file recovery.
- Correct alpha, clipping, text readability, input alignment, DPI and output lifecycle; one bar per output, no migration/duplicates, responsive with no outputs.
- Shared caches, bounded image work, event-driven idle, frame callback pacing, no uncontrolled redraw; record RSS/PSS, CPU/GPU/VRAM, frame time and idle power where available. Compare desktop and laptop under matched workloads; no arbitrary memory target.
- Preserve Python baseline and startup; demo cannot execute real system actions. Verify closing demo releases surfaces and resources.
- Document build dependencies, limitations, revision and actual evidence. Automated checks and live visual sign-off are separate.

GUI quality approval is the gate to real service integration, not a fixed schedule. Partial builds may be delivered while working toward this milestone; they are not a completed Rev 0.1.
