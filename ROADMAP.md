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
- [x] Verify a bounded private MPRIS fixture with simulated playback.
- [x] Rev 0.2-dev10 — integrate MPRIS track information and playback controls in the opt-in live bar. Private fixture and UI scene tests passed. AMD dual-output smoke test confirmed player discovery and bar frame submission.
- [x] Rev 0.2-dev11 — replace periodic MPRIS queries with GIO cached properties and signals. Private external-change, idle and player lifecycle tests passed.
- [x] Rev 0.2-dev12 — mirror all live workspace labels and globally focused highlight on every bar, use the Python bar's Wi-Fi, Bluetooth and volume glyphs. Verified on AMD dual-output captures.
- [x] Rev 0.2-dev13 — reproduce the active Python MPRIS song-title character-replacement animation and test Unicode, interrupted changes and both output bars. Private fixture and AMD compositor capture passed.
- [x] Rev 0.2-dev14 — configurable original, monochrome and accent tray icon modes. Verified live config reload with simulated tray items.
- [x] Rev 0.2-dev15 — live media dropdown with local album artwork, elapsed time, duration and capability-gated seeking. Private fixture controls and read-only Tauon offscreen render passed.
- [x] Rev 0.2-dev16 — monospaced MPRIS font and size overrides. User confirmed the Python and Rust bars are almost exact visual matches on the AMD desktop.
- [x] Hide the live media label when no eligible player remains and exclude browser MPRIS players. Private fixture and scene tests passed.
- [ ] Verify interactive live media panel control and seeking in Tauon, cross-output workspace clicks and other player behavior. Consider remote artwork separately.
- [x] Implement the opt-in event-driven notification daemon with single-card replacement, timeouts, image hints and actions. Preserve the existing service until cutover testing succeeds.
- [x] Animate replacements on an already-visible notification using the shared media text animation. Scene and private-bus Intel frame tests passed.
- [x] Implement native StatusNotifier watcher/host registration, event-driven item icons and status, activation and DBusMenu actions in the live bar. Private service verification and desktop testing documented in the ledger.
- [x] Route NetworkManager and Blueman StatusNotifier items to their existing utility positions with direct native menus and fallback shortcuts.
- [x] Display every visible general tray icon on the bar with its own direct native menu. The user approved the resulting layout on Intel.
- [x] User confirmed the live Discord tray menu works as expected, alongside NetworkManager and Blueman.
- [x] Render StatusNotifier overlay artwork and cached native tooltips. Private watcher/host tests and isolated Intel hover, live update and dismissal passed.
- [ ] Complete broader installed-client and multi-output tray coverage. Consider menu item artwork and legacy XEmbed support if an installed app needs them.
- [x] Wire Wi-Fi, Bluetooth and volume utility shortcuts to Kitty/nmtui, Blueman and pavucontrol.
- [x] Direct native network and Bluetooth menus, continuous height with scroll overflow, and event-driven native volume/mute/output dropdown. Live audio discovery verified; interactive retest pending.
- [x] Connect the native wallpaper picker to the real collection with optional thumbnails, all-display/per-output selection and existing awww transitions. Live Intel collection rendering and same-window reuse verified.
- [x] Expose validated live-reloading awww transition and image scaling options in wallpaper.toml.
- [x] Add a live-reloading signed bar text Y offset for optical alignment.
- [ ] Verify applying real wallpapers, multi-output selection and awww restoration on both systems. Intel user reported the picker and configured transitions working as expected; home thumbnail and multi-output retests pending.
- [x] Implement the four agreed live power actions, using hyprshutdown for both machines and a configurable three-second DPMS delay with input wake. Retain mock mode.
- [ ] Verify actual power actions and display wake on both systems at a safe time.
- [x] Integrate the existing timer, stopwatch and alarm into the resident live bar, with launcher access, shared active statuses and notification delivery.
- [ ] Verify live timer interaction, closing and reopening the utility, and alarms on both systems. Isolated Intel window ownership and repeated-command reuse passed.
- [x] Restore the installed application launcher’s sample row geometry, single-line text and minimal search prompt. Move shortcut help to the launcher documentation.
- [x] User confirmed the live launcher layout and normal application, terminal and website launches. All agreed launcher launch/search features are implemented.
- [ ] Add clipboard paste and copy support to launcher text entry, particularly for URLs.
- [x] Laptop cutover to Rust bar and notification daemon with user-owned Hyprland Lua configuration and idempotent startup. Live reload, monitor state and service ownership verified.
- [ ] Verify next-login startup and physical monitor hotplug on the laptop, then complete home PC cutover, matched benchmarks, overnight zero-output and stress tests and rollback rehearsal.

Current checkpoint — Rev 0.2-dev16, working tree based on commit 7e83f8a (18 December 2026). The user is happy with the laptop shell and will fine-tune the TOML configuration separately. The live bar, notification daemon, launcher, window switcher, tray and audio dropdown, wallpaper picker, power menu, time tools and theme editor are in usable shape. Remaining shell work includes clipboard entry, home-PC cutover, live service and hardware checks, and long-running stability. Single-process consolidation remains deferred. See [the verification ledger](FEATURES.md) for test evidence and the historical [Rev 0.1 checklist](REV_0.1_CHECKLIST.md) for the approved GUI baseline.

## Deferred tray overflow idea

The user chose to let the tray grow naturally into the available bar space. A clickable expand/collapse control can be considered later if real usage becomes crowded.

## Deferred single-process shell · 18 December 2026

The user chose to finish building the live shell with the current independent application modes and separately restartable bar and notification daemon. Once feature development is complete, revisit the original design of one resident shell process and event loop, sharing the Wayland connection, EGL/OpenGL resource domain, image textures and font caches. Open and close individual application surfaces through lightweight session-scoped IPC requests from Hyprland keybindings. Keep desktop service workers event-driven and preserve the standalone development and demo modes. Evaluate memory usage, launch latency, resource cleanup and the effect of a process failure before switching the production startup scripts.

## Native music player · GUI and library phase · 18 December 2026

The user approved the laptop shell and made the local MP3 collection available for work on a separate music player while audio cannot be tested at work. Begin with the native GUI, actual library, playlist and queue management. Keep Tauon available. The user prefers a compact album-grouped track list, filtering, playlist tabs and playback controls at the bottom. Artwork belongs in the bar’s media dropdown rather than the music window. Integrate actual playback and the existing MPRIS bar controls later. Keep playback ownership separate from the bar process and the player window so closing a window can leave music playing.

- [x] Render the standalone native music library from `~/Music`, with compact album-grouped rows, playlist tabs and contextual track actions.
- [x] Build a persistent SQLite metadata index with background import progress, cached durations and track/disc tags, direct cached reopening and explicit refresh of changed files.
- [x] Implement persistent ordered playlists and queue, selection, rename, remove and reorder controls using a project-local SQLite database.
- [ ] Review the window layout and management workflow on both machines.
- [x] Prepare playback queues from the currently filtered list, keep the selected track as the start, persist shuffle mode and support dragging the scrollbar through large libraries.
- [ ] Publish actual playing-track artwork and playback metadata to the existing MPRIS bar media dropdown. Keep the music window compact. The user chose an explicit library refresh workflow.
- [ ] Add the native audio engine, playback state, queue advancement, resume position, and MPRIS service. Test actual audio output at home.

Evaluate [Rodio](https://github.com/RustAudio/rodio) with [Symphonia](https://github.com/pdeljanov/Symphonia) for decoding and output, and [Lofty](https://github.com/Serial-ATA/lofty-rs) for tags and embedded artwork. Index the music directory read-only in local SQLite, store ordered playlists and the play queue separately, and update the index on filesystem events. Own the MPRIS metadata and track change events, and expose the upcoming queue to the native UI. Restore the last track and position. Tauon lacks the MPRIS TrackList and Playlists interfaces according to its [remote control documentation](https://tauonmusicbox.rocks/manual/remote-control/).

Audio quality requirements: retain the source sample rate and channels where possible, avoid unnecessary resampling, keep gain and ReplayGain explicit, and verify with known PCM/lossless inputs. PipeWire can resample streams, and Rodio's mixer can convert rate/channel formats, so compare the full path and preserve the option of direct audio output where needed. See [PipeWire](https://docs.pipewire.org/1.4/page_man_pipewire_1.html), [Rodio mixer](https://docs.rs/rodio/latest/src/rodio/mixer.rs.html), and [MPD's audio documentation](https://mpd.readthedocs.io/en/stable/user.html). No audio playback dependencies have been added. The initial library phase uses the existing renderer, SQLite and the optional read-only ffprobe import helper. Audio integration is deferred until it can be tested at home.
