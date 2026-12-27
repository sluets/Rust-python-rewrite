# RC2 review and verification handoff
17 December 2026 · automated checks passed · RC2 approved as the Rev 0.1 GUI baseline

The gate procedures below are the historical RC2 review plan. The user approved RC2 on 17 December 2026 after Intel testing and deferred AMD verification. The signed-off checklist is available through `git show e4b27a8:REV_0.1_CHECKLIST.md`. RC2 is the Rev 0.2 rollback baseline. Dev18 was the fallback during RC2 preparation.

## Source organization

| Before | After |
|---|---|
| src/main.rs (1,553 lines) | src/main.rs (25), src/app/{mod,runtime,wayland,surface,input,actions}.rs |
| src/ui/panels.rs (738) | Shared panel shell (168) and six view modules under src/ui/panels/ |
| src/ui.rs (801) | Router (147) and named test modules under src/ui/ |
| src/render.rs (1,119) | Renderer (580) and src/render/tests.rs (538) |
| src/mock.rs (778) | Reducer (484), fixture, scenarios and named test modules |
| src/tools.rs (576) | Stable re-export API (7), calculator and timer modules |

The original launcher/wallpaper/notification/power compositions in src/ui/previews.rs remain together (296 lines) for now; their shared positioning does not need churn before functionality. No provider contract or service implementation changes. Scope is intentionally mechanical. The only intentional visual change is the version label.

## Original RC1 static checks
- Compared 382 function blocks found by indentation-aware textual matching, including their bodies (normalizing indentation, module visibility, moved include paths and the version label). The check is not a Rust parser or a compilation guarantee.
- Matched 94 test names to dev18, including the ignored offscreen test.
- Confirmed 176 immutable config, test fixture, asset, shader, build script, toolchain and preset-index files match byte for byte.
- Checked the literal Rust include paths resolve after moving tests.
- Verified manifests change only package version; dependencies unchanged.
- Original dev18 Rust and project ZIP integrity checks passed; the previously recorded dev18 archive digest differs from the uploaded ZIP. The new project packet records the new source ZIP digest. The dev18 checklist in both archives matched the standalone project file.

## Gate 1 — passed on RC2

RC1 failed Rust compilation because the split left bar_menu importing a missing crate-level Id. RC2 restores the alias at the crate root and imports it in app. Rustfmt removed a blank line in calculator tests. Run `./test.sh --offscreen` with the pinned Rust 1.90.0 to repeat the checks.

## Gate 2 — laptop first
Run the unchanged shipped settings:
```sh
./run.sh --demo
./run.sh --demo --scenario long-text
./run.sh --demo --scenario crowded
```
Check every preview, launcher search and launch of internal tools, timer/alarm, tray/clock/media menus, click targets, theme editor Apply/Revert, and valid/invalid TOML reload. Confirm CPU returns to idle with playback paused and animation finished. Use reserve_space=false if running beside a reserving Python bar; keep the shipped default unchanged in the delivered config.

## Gate 3 — matched performance and home desktop
Run the same candidate and scenario on both systems. Record real GPU/driver, Wayland output resolution and scale, test duration and exact open windows. Repeat dev18 for a baseline where needed:
```sh
./run.sh --demo --debug-memory 2>&1 | tee rc2-memory.log
```
Use the recorded PID from a separate terminal for the existing Python diagnostic: `python shell-soak.py PID` from the project packet. The sampler is diagnostic only; it does not drive shell actions. Note RSS/PSS, CPU, frame diagnostics and available GPU/memory counters. Compare stable idle with repeated open/close and scrolling workloads; log overnight separately. Run with debug overlays off for measurements. On the dual-monitor desktop, test menu placement and switching outputs, hotplug/reconnect, reservation, fractional scaling, zero outputs and wake/sleep per living checklist. Preserve any failure log locally; do not assume a visual pass proves a performance pass.

## Next step
Use the remaining checks for regression coverage and matched AMD measurements when available. Record new results against the build tested.
