# Rust port · Rev 0 source audit · 15 December 2026

The seven scripts in python/ are unmodified reference copies with upload prefixes removed. Their directory layout here is for review. FEATURES.md maps tests to those files. SOURCE.md lists hashes and literal CSS hooks. Nothing here installs or starts a shell.

## What can start now

Build Rev 1 around monitor reconciliation and a GUI-thread ping. Use synthetic snapshots first. Feed [A,B], failure, [B], [B with a new GDK object], [], [A,B]. Expect two unchanged after failure, B alone, one replacement, zero with ping, then two. Toggle A before failure. It stays hidden until removed, then returns visible as in this source. Keep the production bar running during isolated tests.

## What still needs the Arch machine

Run `python baseline.py` from the extracted folder for a read-only asset and command check. For a five-second combined sample append space-separated numeric PIDs of the running shell apps and awww daemon. Include each process once. MPRIS runs inside the bar. Use both displays awake, record the process set, then repeat after opening and closing the picker and letting memory settle. Measure launcher keypress to first focused frame separately. Use shell-soak.py for the longer single-process test. No logs are uploaded.

Collect the six CSS files and three SVGs listed by baseline.py, the font for the three bar glyphs, and relevant Lua startup, rules, binds, socket sender, wrappers and user units including symlink targets. Check the actual paths against SOURCE.md. The ten-second startup delay is absent from these scripts. Confirm how notifications start and whether clock and power are still used. No calculator or color picker source supplied. Keep private data and wallpaper collections local.

No private Git remote or deployed tree was verified. Tag python-baseline only after reviewing the deployed snapshot. Keep the Python fallback and startup untouched.
