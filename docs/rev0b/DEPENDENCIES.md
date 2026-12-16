# Dependency and build policy

| Component | Decision |
|---|---|
| Rust stable toolchain | Pin exact tested version in rust-toolchain.toml |
| wayland-client / wayland-protocols / wayland-protocols-wlr | Candidate native bindings/protocols; exact versions/features pending |
| EGL / wayland-egl | Native graphics context; khronos-egl and suitable Wayland EGL binding candidates |
| glow | GLES bindings candidate |
| cosmic-text | Selected font engine; pin compatible version and features |
| serde / toml / serde_json | Configuration and later JSON IPC |
| File watching | notify or native mechanism; choose after evaluation, no GIO requirement |
| D-Bus | zbus candidate later, not needed for mock services |
| Unix sockets | Rust std, no Hyprland wrapper, no socket2 direct requirement |
| GTK/Qt/Quickshell/Vulkan | Excluded |

Prefer compiled-in Rust crates, thin standard API bindings and low-level libraries over desktop-specific frameworks. Keep third-party interfaces behind our own abstractions. Cargo.lock committed, build --release --locked; no unattended dependency updates. Preserve source backup via cargo vendor and generated source replacement config; offline build requires vendored sources/caches, toolchain and native libraries. Do not ship bulky vendor tree in every revision unless requested. Review licenses and security fixes deliberately. Cosmic Text is normally compiled into executable and does not require COSMIC; system fonts, Mesa/EGL, Wayland and any dynamically linked native libraries remain runtime dependencies. Verify actual linkage with ldd/readelf.

Arch development prerequisites (provisional): base-devel, rustup, pkgconf, mesa, libglvnd, wayland, wayland-protocols, libxkbcommon; exact list depends on selected bindings. GTK packages no longer required by Rust shell. Existing Python setup stays installed. Use rustup toolchain and cargo; build.sh runs cargo build --release --locked; run.sh executes local binary with local config; test.sh runs formatting/check/clippy/tests and build as appropriate. No sudo or system writes in build/run scripts; dependency installation is a separate user action. First build may need network, later locked cached builds can run offline. No compiled Rust artifact or verified package list in Rev 0b.
