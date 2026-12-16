# Delivery checkpoints
- [x] Rev 0a: seven reference scripts, historical tests and source audit (deployment match remains open).
- [x] Rev 0b: agree GUI-first native rendering architecture; documentation only.
- [ ] Rev 0.1: full mock GUI proof of concept, as specified in REV_0.1.md. Develop platform/renderer, text, layout/widget playground, live config and all mock views in incremental builds. Validate Intel/AMD, output lifecycle and safe isolation.
- [ ] Subsequent GUI revisions: refine appearance, input, animations, scaling, scrolling, text and performance until user approves. No fixed number or deadline.
- [ ] After GUI approval: shared native Hyprland IPC, monitor/workspace/window state, shared move/focus behavior; bar and clock services.
- [ ] Then: media, notifications, tray, launcher parity and enhancements, wallpaper/power and remaining confirmed utilities. Test each separately before cutover.
- [ ] Final: matched benchmarks, regression ledger, overnight zero-output and stress tests, rollback rehearsal and optional installation/startup integration.

Historical Rev 1–8 order is superseded; functional requirements remain in FEATURES.md and KNOWN_ISSUES_AND_FIXES.md. No Rust implementation or hardware test completed yet.
