# Hyprland Shell — Rev 0b planning baseline
16 December 2026 | Arch Linux | Hyprland 0.55.4+ Lua

**Next implementation: Rev 0.1, GUI-only proof of concept.** This archive is documentation and unchanged Python reference code, not a runnable Rust build. Rev 0b supersedes the GTK-based Rev 0a plan; historical documents remain under docs/history/rev0a and are not active requirements.

Start with [project plan](Hyprland-Shell-Plan.md), [architecture](ARCHITECTURE.md), [Rev 0.1 specification](REV_0.1.md), [dependency policy](DEPENDENCIES.md), and [roadmap](ROADMAP.md). [FEATURES.md](FEATURES.md) and [KNOWN_ISSUES_AND_FIXES.md](KNOWN_ISSUES_AND_FIXES.md) preserve the functional regression ledger for later integration. [SOURCE.md](SOURCE.md) describes the seven original Python reference scripts.

No GTK, Qt, Quickshell or Vulkan renderer. Rust + native Wayland + EGL + OpenGL ES 3.0 + Cosmic Text. Build our own GUI engine. Prioritize visual quality and control over development time; use simulated data until the GUI is satisfactory.

Existing Python scripts, baseline.py and shell-soak.py are unchanged. The original separate project archives remain the authoritative full source/assets. No deployed files, startup, services or Hyprland rules have been modified. Run baseline.py only for the optional historical Python baseline; shell-soak.py is an independent diagnostic utility. No Rust tests or live hardware checks have been run.
