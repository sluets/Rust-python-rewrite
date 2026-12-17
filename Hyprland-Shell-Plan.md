# Hyprland shell | Rev 0.1 project plan
16 December 2026 • Arch Linux • Hyprland 0.55.4+ Lua

Current working source — 0.2-dev1. Approved GUI — 0.1-rc2. Visual baseline — 0.1-dev4c. See [the Rev 0.1 sign-off](REV_0.1_CHECKLIST.md) for the baseline evidence.

## Goal
Build a lightweight native Rust desktop shell with a custom GPU-rendered GUI. Design and refine the visual experience first, with simulated data and real GUI interaction. Preserve the existing Python suite until functional parity and stability are proven. Development time and difficulty are not reasons to compromise the GUI foundation.

## Agreed architecture
Rust, native Wayland, EGL, OpenGL ES 3.0, custom GLSL, Cosmic Text, our own scene graph/layout/widgets/animation/theme engine, runtime TOML configuration. No GTK, Qt, Quickshell, Vulkan or COSMIC desktop dependency. Use established low-level libraries for standardized interfaces; own Hyprland-specific IPC using std Unix sockets. Keep system integrations separate from GUI. Delegate placement, outer decoration, blur, shadows and window animations to Hyprland rules where supported; use native layer-shell for bar positioning/reservation. Do not edit user rules automatically.

## GUI-first workflow
Rev 0.1 is a real native GUI proof of concept for all agreed shell views, using fake data only. See REV_0.1.md for scope. Iterate on appearance, interaction, layout, scaling, typography and rendering quality before wiring real services. Retain mock mode permanently. Test with the Python shell running, using separate identifiers, reserve_space = false for overlay testing alongside the Python bar (dev4c ships with reservation enabled) and no ownership of production services. Local scripts build/run from the extracted folder without sudo or installation.

## Later functional scope
Retain the historical parity ledger and launcher acceptance requirements. Implement shared monitor/workspace/window state and direct Hyprland IPC after GUI approval. Preserve wallpaper picker's move-existing-window-to-current-workspace and focus behavior, generalize it to the launcher, and avoid duplicate application windows when that policy applies. Restore MPRIS, notifications, clock, external shortcuts and power actions, then add tray support. Confirm notification replacement and no backlog with zero outputs. Preserve launcher search, keyboard navigation, desktop entries and Terminal=true handling through kitty; planned enhancements include favorites/hiding, recent/frequent ranking, direct HTTP(S) URLs, read-only Firefox bookmarks and local SQLite usage tracking. Preserve per-output wallpaper choices and bad-image recovery; exact wallpaper backend and transition policy to be confirmed later. Calculator/color picker remain optional until source/scope confirmed.

## Baseline and delivery
Original source archives and Python reference copies are read-only baselines. Review deployed source match, assets, Lua rules and startup, measure current resource use and capture visual references. Historical checklist and overnight protocols remain applicable with native Wayland replacing GTK lifecycle assumptions. No private Git remote has been verified. Tag a sanitized baseline when available. Each implementation revision must ship local build/run/test scripts, dependency requirements, known limitations and rollback instructions. Production cutover only after parity, live tests, soak and rollback validation.
