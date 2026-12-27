# Hyprland shell | Known issues, fixes and regression tests

Historical Rev 0 evidence · 15 December 2026 (retained in Rev 0b) · [Project plan](Hyprland-Shell-Plan.md) · [Historical test program](https://github.com/sluets/Rust-python-rewrite/blob/545a48eda4af915dd2baaf5a5402e23ec51622b2/Hyprland-Shell-Rev0b/shell-soak.py)

GTK/GDK references below describe the original Python baseline; implement equivalent tests using native Wayland output lifecycle. P1 GTK renderer settings are historical baseline comparisons only, not Rust settings. Real-service tests are deferred until GUI approval.

**Release rule.** Each connected, enabled, visible output gets exactly one bar. A disconnected output owns no bar or callbacks. With zero usable outputs the same process must remain responsive. Check the actual surfaces on each connector as well as the total count.

These are historical findings and proposed Rust tests. All Rust checks are pending. Compare the archived Python behavior against the deployed files before declaring parity. Record results in [FEATURES.md](FEATURES.md).

## Python incidents and expected behavior

### M1 • Two bars on the surviving monitor

The user confirmed that powering off one display could leave both bars on the other. The October 27 snapshot, `bar_main-mpris-done-start notifs(1).py`, reconciles connector names from Hyprland and GDK. It removes obsolete entries before creating bars. If a connector keeps its name but receives a new GDK monitor object, the old window is replaced. Never reassign a disconnected bar to the default monitor.

On removal, pop the registry entry, unregister its workspace box and MPRIS label, cancel its clock timer and close the window. Release equivalents in Rust, including any per-output signal handlers. Keep shared listeners alive. Repeated removal must be harmless.

**Test** — Disconnect either monitor while music plays. Check the remaining connector with `hyprctl layers`, the reserved area and the visible clock. Reconnect in both orders. Repeat rapidly and simulate replacement of a monitor object under the same name. Confirm one update per event, no duplicate labels and no accumulating timers or file descriptors.

### M2 • Wake and startup races

Earlier work used monitor synchronization and startup delay. Capture the deployed delay and event handling before changing them. Proposed Rust behavior is to coalesce events and reconcile after both sources settle. Distinguish a failed monitor query from a successful empty result. Retry failures with bounded backoff. Avoid blocking the native GUI event loop.

**Test** — Start with delayed GDK enumeration, then delayed Hyprland enumeration. Inject a query failure and recover. Check correct bars without restarting or requiring a second hotplug.

### M3 • Process starts with no bar on laptop

October 20 troubleshooting found creation nested inside removal and missing initial synchronization. Run initial reconciliation on activation. Creation must work with an empty registry.

**Test** — Launch on one display, two displays and zero displays followed by one. Verify the first visible bar without manual intervention.

### M4 • Manual hide leaves visual artifacts

October 2 discussion proposed destroying the surface and tracking hidden connectors separately. The October 27 snapshot instead uses set_visible(False) and present() for the manual toggle. Disconnect teardown is confirmed. Verify the deployed toggle and whether hidden state survives reconnection.

**Test** — Toggle only the focused bar, trigger monitor sync and switch workspaces. Check for stale pixels, leaked reserved space, unexpected recreation and changes on the other output. Show it again and verify a single bar.

### N1 • Notification bursts and absent outputs

The October requirement was one notification window, no history or wake backlog. Preserve D-Bus service responsiveness without a display. Confirm the exact policy for active notifications on disconnect.

**Test** — Send a synthetic Discord-style burst of 100 notifications and verify at most one visible surface. Send more with no outputs. Restore displays and confirm no replay.

### N2 • Tauon replacement IDs

October testing reported successful reuse of live notification IDs and removal of closed IDs. Replay updates against a live ID, close it and request replacement again. Expect a fresh ID and no stale duplicate. Verify media controls still work after reconnecting.

### P1 • Large GTK memory footprint

October 20–21 measurements on the desktop showed Python GTK4 at about 175 MiB RSS and 69 MiB PSS with Vulkan. With both `GSK_RENDERER=cairo` and `GDK_DISABLE=gl,vulkan`, it measured 81.8 MiB RSS and 44.8 MiB PSS. Cairo alone had increased RSS in a previous test. Much of the LLVM mapping was shared. These values are historical comparisons, not Rust targets.

**Test** — Compare default rendering with the combined settings scoped to the shell. Check rendering, CPU, startup and settled PSS, private dirty and anonymous memory under identical workloads. Avoid propagating renderer overrides to launched apps.

## Quickshell failures to reproduce independently

**Q1 • Zero outputs, July 20.** ZERO_OUTPUT_WATCHDOG.md describes physical power-off, Qt FALLBACK, IPC and notification timeouts after roughly two minutes, and two threads using about 50% and 40% CPU. Restart was required. The Qt-specific diagnosis does not establish a GTK cause. Test a main-loop ping with a timeout even when the process is alive. Disable automatic recovery during diagnosis.

**Q2 • Growth under load, July 22.** MEMORY_LEAK_HANDOFF.md reports 532.9 to 1,513.9 MiB RSS over 2 h 41 min at about 171 actions/min, then 1.55 GiB about four hours after stopping. Three consecutive IPC failures stopped the workload. Track post-load growth separately from loss of responsiveness.

## Overnight protocol

1. Start with both displays active. Record build, compositor version, initial visibility and connector names. Run `python shell-soak.py PID` with the actual PID. Add `--ping 'BINARY ping'` once the native GUI-loop command exists. Default sampling is every 30 seconds for ten hours.
2. Separate idle tests from stress. Test one physical screen off for 30 minutes, then separate nights of DPMS sleep and physical power-off. Keep the computer awake. Verify the output trace. An error, fallback display or suspend gap cannot prove zero-output coverage.
3. Wake in reverse order before logging ends. Compare connector placement, reserved space, visibility, workspaces, MPRIS, notifications, wallpaper and launcher focus. Require the same process, responsive IPC and no duplicated surfaces. Inspect CPU, memory, threads and descriptor trends.
4. Run three hours of isolated synthetic actions with screens on and again with screens off once test actions exist. Follow with at least an hour idle. Extend to 24–72 hours before cutover. Preserve the first failure and investigate sustained growth.
5. Record revision, scenario, timestamps, physical state, observed outputs, first failure, recovery and log location. Keep raw logs local. The tester cannot verify visual placement or generate shell-specific events by itself. Mark incomplete runs explicitly.
