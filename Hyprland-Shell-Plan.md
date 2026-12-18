# Hyprland shell | Rev 0.1 project plan
16 December 2026 • Arch Linux • Hyprland 0.55.4+ Lua

Current working source — 0.2-dev16. Approved GUI — 0.1-rc2. Visual baseline — 0.1-dev4c. See [the Rev 0.1 sign-off](REV_0.1_CHECKLIST.md) for the baseline evidence.

## Goal
Build a lightweight native Rust desktop shell with a custom GPU-rendered GUI. Design and refine the visual experience first, with simulated data and real GUI interaction. Preserve the existing Python suite until functional parity and stability are proven. Development time and difficulty are not reasons to compromise the GUI foundation.

## Agreed architecture
Rust, native Wayland, EGL, OpenGL ES 3.0, custom GLSL, Cosmic Text, our own scene graph/layout/widgets/animation/theme engine, runtime TOML configuration. No GTK, Qt, Quickshell, Vulkan or COSMIC desktop dependency. Use established low-level libraries for standardized interfaces; own Hyprland-specific IPC using std Unix sockets. Keep system integrations separate from GUI. Delegate placement, outer decoration, blur, shadows and window animations to Hyprland rules where supported; use native layer-shell for bar positioning/reservation. Do not edit user rules automatically.

## GUI-first workflow
Rev 0.1 is a real native GUI proof of concept for all agreed shell views, using fake data only. See REV_0.1.md for scope. Iterate on appearance, interaction, layout, scaling, typography and rendering quality before wiring real services. Retain mock mode permanently. Test with the Python shell running, using separate identifiers, reserve_space = false for overlay testing alongside the Python bar (dev4c ships with reservation enabled) and no ownership of production services. Local scripts build/run from the extracted folder without sudo or installation.

## Later functional scope
Rev 0.2-dev16 includes native Hyprland workspace and window integration, the live clock and an opt-in application launcher. The live bar matches the Python reference visually, with shared workspace labels, themed sample tray icons, monospaced animated titles and live MPRIS controls. The launcher reuses existing windows where applicable and can move a matching window to its current workspace. It supports keyboard search, favorites, hiding, ranking by launch history, direct HTTP(S) URLs, read-only Firefox bookmarks, local SQLite tracking and Kitty for terminal entries. See [the roadmap](ROADMAP.md) for completed milestones.

Live MPRIS discovery, metadata and playback controls use native GIO signal subscriptions and cached properties, verified against the private fixture. Playing title changes use the Python bar's 10 ms character replacement animation, shared across outputs. Future integrations must also listen for events. Local artwork, duration, position and seek controls are implemented and verified with a private fixture and a read-only Tauon panel render. Live interactive seeking and broader player coverage remain open. The user accepted the live bar's visual parity on 17 December and chose to keep Tauon until the remaining shell services are working. Notification replacement, real tray integration, utility shortcuts, power actions, live wallpaper and zero-output recovery remain in the parity plan. A standalone music player is deferred. Preserve the wallpaper picker's existing-window workflow, per-output choices and recovery from bad images when implementing its backend. The native calculator is already available as a standalone app and through the launcher. Color picker scope is open.

## Baseline and delivery
Original source archives and Python reference copies are read-only baselines. Review deployed source match, assets, Lua rules and startup, measure current resource use and capture visual references. Use the historical checklist and overnight protocols with the native Wayland lifecycle. The current source is tracked on `origin/main`. Keep the approved RC2 archive available for rollback. Each implementation revision must ship local build, run and test scripts, dependency requirements, known limitations and rollback instructions. Production cutover follows parity, live tests, soak and rollback validation.
