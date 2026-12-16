# Proposed architecture

One resident Rust process owns the GTK4 event loop, layer-shell surfaces, Hyprland IPC, D-Bus subscriptions and command socket. A ping must complete on the GUI thread. Keep the application alive with no windows. Scope per-output resources to connector ownership as described in [M1](KNOWN_ISSUES_AND_FIXES.md).

Use TOML for behavior, shared and per-module GTK CSS for appearance, and a separate shell.lua for Hyprland rules and bindings. Launch pavucontrol, nmtui in kitty and blueman-manager on demand. Defer wallpaper transitions. Store launcher preferences locally and access Firefox bookmarks read-only. Keep the test runner separate from production.

## Source audit decisions

- Proposed Rust dependencies are gtk4 with Gio/GLib, gtk4-layer-shell, serde/serde_json and toml. Resolve compatible crate and native versions at build time. Use Gio session bus proxies for MPRIS and the notifications object. Defer SQLite to Rev 5. Keep Cairo and GDK_DISABLE=gl,vulkan scoped to the shell and restore inherited values for children.
- Keep one GTK application hold. Read Hyprland .socket2.sock asynchronously, buffer lines across reads, reconnect and refresh on EOF. Coalesce workspace, focus, window and monitor events. Replace synchronous hyprctl batch queries on GTK with asynchronous snapshots. Reject stale replies. Python returns an empty set on monitor command failure, which can destroy all bars. Preserve last good state on error and retry. Successful empty results retire all surfaces.
- Use a separate test socket under XDG_RUNTIME_DIR, separate application ID, config and layer namespace. Reply to ping only after GTK dispatch. Test toggle with a fake focused connector. Do not unlink the production socket. Stable titles and module-specific CSS roots matter because the separate Python apps will share one display provider. Check Lua class matching before combining app IDs.
- Notifications are a separate entry point despite the bar filename. Python holds the app but has no explicit zero-output policy. Proposed behavior on loss of all outputs is to close the active notification, answer new requests without queuing, and never replay on wake. Test on a private bus first.
- The supplied launcher reads Name and Exec only. Terminal=true handling through kitty is a planned correction. No explicit initial grab_focus, bookmark indexing, favorites or usage database. Preserve the original reference before changing discovery order. Picker preview decoding is synchronous and eager. Bound decoding work and release textures on close.
