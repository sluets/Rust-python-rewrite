# Dependency and build policy

The optional private MPRIS, notification, tray, music playback and session-bus recovery tests use existing Python 3 with dbus-python and PyGObject (GLib), dbus-daemon and GNU timeout. They require local Unix socket access. No Cargo changes.

The optional visible EGL recovery fixture uses Python 3, the existing C compiler and EGL, GLES and Wayland EGL headers to build a test-only LD_PRELOAD interposer under target/egl-recovery. It runs against an active Wayland session and the installed GPU driver using isolated mock surfaces. No new runtime dependencies.

The standalone file-manager copy milestone has its own locked Rust crate (`file-manager/backend/`) using the existing libc 0.2.191, serde 1.0.230 and serde_json 1.0.145 versions. It uses a verified repository-local unmodified rsync 3.5.2 Arch executable, GNU sha256sum, Python 3 standard library and the existing C compiler for a separate test-only fault interposer. Preparation verifies the signed Arch archive and executable digest. No system installation, root-shell dependency change or resident shell rebuild. See [home-PC copy verification runbook](file-manager/HOME-TEST-RUNBOOK.md).

The checkpoint-14 copy-v1 isolation candidate additionally uses existing Linux unprivileged private user/mount namespaces, tmpfs and bind mounts, plus `/usr/bin/unshare` and `/usr/bin/setpriv` from util-linux. The pinned rsync binary is unchanged. The source bind mount is checked read-only and the worker runs with all capabilities dropped. If the private namespace cannot be prepared, the copy refuses. No installation or privileged host mount required. The experimental tree path has separate unqualified behavior. See `file-manager/TEST-LEDGER.md`.

## Rev 0.2-dev16

The Rust archive contains the authoritative Cargo.lock and rust-toolchain.toml. Direct versions below come from that lockfile.

| Component | Decision |
|---|---|
| Text boundaries | unicode-segmentation 1.14.0, already locked, now used directly |
| Rust | 1.90.0, edition 2024, rustfmt and Clippy |
| Wayland | wayland-client 0.31.15 (system), wayland-protocols 0.32.13 (client and staging), wayland-protocols-wlr 0.3.12 (client) |
| EGL | Native libEGL and libwayland-egl bindings in src/egl.rs |
| OpenGL ES | glow 0.16.0 and custom GLSL ES 3.00 |
| Text | cosmic-text 0.14.2 with shared shaping and atlas caches |
| Configuration | serde 1.0.230 with derive, toml 0.8.23 and toml_edit 0.22.27 for comment-preserving updates |
| Event waiting and file watching | libc 0.2.191 for polling and Linux inotify |
| Keyboard | Native libxkbcommon.so.0 via src/keyboard.rs on Linux. xkeyboard-config supplies the test layout |
| Image decoding | image 0.25.8 with PNG, WebP and JPEG only. resvg 0.45.1 for self-contained SVG. Both disable default features |
| Hyprland workspace snapshots | serde_json pinned to 1.0.145. The lock adds itoa 1.0.19 and ryu 1.0.23. Existing crate versions are unchanged. |
| Installed application launcher | Optional runtime libgio-2.0.so.0. Uses libloading 0.8.9, which was already in Cargo.lock. |
| Launcher preferences, website history and Firefox bookmarks | Existing system sqlite3 and GNU timeout commands required for persistent state and explicit read-only bookmark import. The basic launcher can operate without SQLite. No new crate. |
| Terminal desktop entries | Optional existing Kitty executable. Required only to open a terminal entry. |
| Spotify artwork | Optional existing /usr/bin/curl for HTTPS requests to i.scdn.co. Uses the locked image decoder and in-memory pixels. No new crate or installation. |
| Live MPRIS playback | Existing system libgio-2.0.so.0 with locked libloading. Persistent proxies, cached properties and D-Bus notifications. No new Cargo dependency. |
| Live bar typography and utility icons | Existing Noto Sans Mono (live media label) and JetBrainsMono Nerd Font Propo (dedicated utility glyphs). Optional installed AdwaitaLegacy or Adwaita status artwork for the volume icon. The glyphs were verified on the AMD desktop. |
| Live utility shortcuts | Optional installed `kitty` and `nmtui`, `blueman-manager`, and `pavucontrol`. Standard Rust process launch and wait on an on-demand worker. No new Cargo dependencies. |
| Live power menu | Existing hyprshutdown executable on both machines, systemctl for its post-exit shutdown/reboot commands, and native Hyprland Lua IPC for the delayed display-off action. No additional Cargo dependencies. |
| Live wallpaper picker | Optional existing `awww` client and running `awww-daemon`. Read-only PNG, JPEG and WebP previews reuse the locked image decoder and GLES cache. No new Cargo dependencies. |
| Native notification daemon | Existing runtime libgio-2.0.so.0 and locked libloading. GDBus object registration and method/signal handling. Existing Rust image decoder and GLES rendering. The optional private test uses the same Python D-Bus/GLib dependencies as the MPRIS fixture. |
| Live sound dropdown | Optional installed runtime libpulse.so.0 and an existing PulseAudio-compatible server (including PipeWire-Pulse). Uses the locked libloading dependency and native subscription callbacks; pavucontrol remains optional for the full mixer. |
| Live StatusNotifier tray | Existing runtime libgio-2.0.so.0 and locked libloading. GDBus watcher registration, event subscriptions and item/DBusMenu calls. Named icons and ARGB pixmaps reuse existing image and GLES resources. Private fixture uses existing Python D-Bus and GLib. |
| Music player library and playback | Existing native Wayland/GLES stack, Rust filesystem discovery, sqlite3 and GNU timeout for ordered playback state storage and the reusable metadata index. Optional already-installed ffprobe reads embedded metadata during background import. Missing or failing metadata helpers are reported. Playback uses the existing FFmpeg executable with its PulseAudio output, and artwork extraction uses FFmpeg only for the selected queue track. GIO provides asynchronous child completion and the MPRIS service. No new Cargo dependencies or installations. |
| Future integrations | Prefer native event subscriptions and cached state |
| Unix sockets | Rust std, no Hyprland wrapper, no socket2 direct requirement |
| GTK/Qt/Quickshell/Vulkan | Excluded |

Prefer compiled-in Rust crates, thin standard API bindings and low-level libraries over desktop-specific frameworks. Keep third-party interfaces behind our own abstractions. Cargo.lock committed, build --release --locked; no unattended dependency updates. Preserve source backup via cargo vendor and generated source replacement config; offline build requires vendored sources/caches, toolchain and native libraries. Do not ship bulky vendor tree in every revision unless requested. Review licenses and security fixes deliberately. Cosmic Text is normally compiled into executable and does not require COSMIC; system fonts, Mesa/EGL, Wayland and any dynamically linked native libraries remain runtime dependencies. Verify actual linkage with ldd/readelf.

See [the build guide](README.md#first-run) for setup and commands. Arch prerequisites include base-devel, rustup, pkgconf, wayland, libffi, libglvnd, Mesa, a GLES 3 driver and fonts. The protocol crates provide XML. The shell needs libxkbcommon and the keyboard tests use xkeyboard-config. Use `./build.sh`, `./test.sh --offscreen --mpris --notifications --tray` and `./run.sh --demo` from the Rust source directory. The test script uses target/local-cargo, target/local-tmp and target/test-cache. Its offscreen option selects rendering tests. The MPRIS, notification and tray options run bounded private-bus protocol checks. Live audio discovery uses the existing libpulse runtime and a read-only ignored test. First builds may require approval to download missing pinned sources into the repository-local cache. No system installation, dependency upgrade or external cache writes are permitted. Preserve the Python environment. Intel live checks are recorded in [the verification ledger](FEATURES.md). Matched AMD coverage remains open.
