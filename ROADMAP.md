# Delivery checkpoints

- [x] Rev 0a — Python references, audit and historical regression procedures.
- [x] Rev 0b — native Rust architecture and mock GUI scope.
- [x] Rev 0.1-dev4c — visual baseline with six surfaces and shared gradient styling.
- [x] Rev 0.1-dev5 — mock provider and reusable GUI foundations.
- [x] Rev 0.1-dev6 — launcher input, mock search and scrolling. Positive user feedback.
- [x] Rev 0.1-dev7 — shared textures, sample icons, artwork and navigable gallery. Live verification pending.
- [x] Rev 0.1-dev8 — stable identities, shared wallpaper cursor, calendar, player, tray, notification stack and power actions. Live testing pending.
- [x] Dev8a retest on Intel and desktop dual-display report. Keep monitoring for workspace stalls.
- [x] Dev9 — samples, finite motion, burst transitions, diagnostics and scenarios.
- [x] Dev10 — independent corners, nested clipping, bar limits and keyboard focus.
- [x] Dev11 — Calculator and Timer via Launcher. Alarm preview only.
- [x] Dev12 — typed time entry, simultaneous statuses and a session-local alarm.
- [x] Dev13 — named palettes, scoped overrides and independent alpha.
- [x] Dev14 — measured song titles and tray geometry.
- [x] Dev18 — fixed menu baseline, multiline labels and pointer checks.
- [x] Rev 0.1-rc1 source preparation — separate large modules and tests; preserve dev18 behavior and locked dependencies.
- [x] RC2 repaired the shared output ID import and passed automated checks.
- [x] Rev 0.1 GUI approval — RC2 accepted. [Intel evidence and deferred AMD coverage](REV_0.1_CHECKLIST.md).
- [x] Rev 0.2-dev1 — native read-only Hyprland monitor and workspace queries.
- [x] Rev 0.2-dev1 — decode snapshots, subscribe to workspace and monitor events, and show live workspace state in the opt-in bar.
- [x] Rev 0.2-dev1 — focus regular workspaces from the opt-in bar with a left-click.
- [x] Rev 0.2-dev2 — local time and current date in the opt-in live bar and calendar.
- [x] Rev 0.2-dev3 — add an opt-in window switcher that searches and focuses existing Hyprland windows.
- [x] Rev 0.2-dev4 — move existing windows to the picker workspace individually or as a marked group.
- [x] Rev 0.2-dev5 — refresh window switcher rows on Hyprland events and preserve marks by window identity.
- [x] Rev 0.2-dev5 — display workspace on window rows and follow the moved picker's actual workspace as the destination.
- [ ] Reuse live window data in other views as those views need it.
- [x] Rev 0.2-dev6 — search and launch installed graphical applications from an opt-in launcher.
- [x] Rev 0.2-dev7 — add fuzzy match ranking, favorites, hide and restore controls, launch frequency and recency, and direct web URLs.
- [x] Rev 0.2-dev7 — reuse existing windows through exact startup-class and desktop-ID matching.
- [x] Rev 0.2-dev7 — add Kitty terminal entry support, themed application icons, and opt-in read-only Firefox bookmark search.
- [x] Rev 0.2-dev8 — add slash shortcuts, recent websites, and built-in Shell Lab apps.
- [x] Rev 0.2-dev9 — Ctrl+Enter and Ctrl+click in the application launcher move the matching window to the launcher's current workspace.
- Special-workspace controls and music-player placement are deferred until the user chooses how to set them up.
- [ ] Integrate media, notifications, tray, launcher parity, wallpaper, power and confirmed utilities separately. Retain mock mode.
- [ ] Before production cutover — matched benchmarks, regression ledger, overnight zero-output and stress tests, rollback rehearsal and optional startup integration.

The old Rev 1–8 order is superseded. Keep historical functional requirements in FEATURES.md and KNOWN_ISSUES_AND_FIXES.md.
