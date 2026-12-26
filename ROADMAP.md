# Delivery checkpoints

## Next shell session · 26 December 2026

**Configuration audit recorded.** The [audit](docs/CONFIGURATION_AUDIT.md) covers the main files and presets, override priority, editor writes and isolated reload checks. Music now uses the shared theme. The editor displays each bar color source and checks the resolved bar height before Apply. The [verification ledger](FEATURES.md) records 200 ordinary tests and four offscreen tests. Next, check standalone utility reloads and concurrent writes before any migration.

**Completed — theme editor and tray hover.** The user approved compact tray spacing and hover expansion on 26 December. The editor now supports independent active and hover styles, transparent hover backgrounds, color copying and preset restoration. See the [verification ledger](FEATURES.md).

**Launcher follow-up on the work laptop.** Capture a slow start after inactivity with `./run.sh --app applications --profile-startup`. Compare presentation with catalog readiness and the [desktop results](launcher_improvements.md#parallel-startup-and-icon-cache--26-december-2026). The AMD median fell from 99.52 to 59.60 ms. The reported laptop delay remains open.

The current 0.2-dev16 working tree also includes Spotify artwork, timeline and notification fixes, and single-instance reopening across regular workspaces. Keep music independent. File-manager work and process consolidation are deferred.

## Earlier checkpoints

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
- [x] Rev 0.2-dev16 — Apply the bar hover effects and utility hover size to individual tray icons. With bracket reservation disabled, the hovered item expands and shifts its neighbors. The user approved the result on 26 December 2026.
- [ ] Complete broader installed-client and multi-output tray coverage. Consider menu item artwork and legacy XEmbed support if an installed app needs them.
- [x] Wire Wi-Fi, Bluetooth and volume utility shortcuts to Kitty/nmtui, Blueman and pavucontrol.
- [x] Direct native network and Bluetooth menus, continuous height with scroll overflow, and event-driven native volume/mute/output dropdown. Live audio discovery verified; interactive retest pending.
- [x] Connect the native wallpaper picker to the real collection with optional thumbnails, all-display/per-output selection and existing awww transitions. Live Intel collection rendering and same-window reuse verified.
- [x] Expose validated live-reloading awww transition and image scaling options in wallpaper.toml.
- [x] Correct the home preview folder to Thumbs, preload the full wallpaper collection, retain cached textures across scrolling and remove the count and normal apply-status messages. Automated cache reuse passed, the isolated home picker cached all 436 actual previews, and the user confirmed instant response at home.
- [x] Add a live-reloading signed bar text Y offset for optical alignment.
- [x] Add independently adjustable proportional interface scaling through each application TOML, including bar, anchored menus, music and theme editor. The home AMD fixture verified scaled dimensions and live reload for two bars and a floating wallpaper window.
- [ ] Verify applying real wallpapers, multi-output selection and awww restoration on both systems. Intel user reported the picker and configured transitions working as expected; home thumbnail and multi-output retests pending.
- [x] Implement the four agreed live power actions, using hyprshutdown for both machines and a configurable three-second DPMS delay with input wake. Retain mock mode.
- [ ] Verify actual power actions and display wake on both systems at a safe time.
- [x] Integrate the existing timer, stopwatch and alarm into the resident live bar, with launcher access, shared active statuses and notification delivery.
- [ ] Verify live timer interaction, closing and reopening the utility, and alarms on both systems. Isolated Intel window ownership and repeated-command reuse passed.
- [x] Restore the installed application launcher’s sample row geometry, single-line text and minimal search prompt. Move shortcut help to the launcher documentation.
- [x] User confirmed the live launcher layout and normal application, terminal and website launches. All agreed launcher launch/search features are implemented.
- [ ] Add clipboard paste and copy support to launcher text entry, particularly for URLs.
- [x] Laptop cutover to Rust bar and notification daemon with user-owned Hyprland Lua configuration and idempotent startup. Live reload, monitor state and service ownership verified.
- [x] Rebuild and restart the laptop on the current source (532679e). User confirmed the shell is running and both service logs show successful startup.
- [ ] Retest next-login startup after the 21 December 2026 output registry failure and verify physical monitor hotplug on the laptop. Then complete home PC cutover, matched benchmarks, overnight zero-output and stress tests and rollback rehearsal. See FEATURES.md for login evidence.
- [ ] Home PC: add `nm-applet --indicator` and `blueman-applet` to Hyprland autostart. Both are installed but were disabled during desktop slimming. The Rust bar uses its original shortcut glyphs when the applets are absent.
- [ ] Home PC: switch Hyprland autostart to the repository's `start-rust-shell.sh` for the live bar and notification daemon, retiring the Python startup entries at cutover.
- [x] Implement the resident per-monitor bar visibility command for Super+B during windowed gaming. AMD dual-output live test verified hide/restore on DP-2 while DP-1 retained its layer. User confirmed the Super+B binding works at home. Exact reservation geometry remains to be checked.
- [ ] Home PC: retire Dunst so its D-Bus activation cannot claim notifications while the Rust daemon is stopped.
- [ ] Home PC: configure Hyprland hotkeys for the application launcher, window switcher, wallpaper picker, power menu and other standalone utilities. Verify the bindings and next-login startup after the reliability fixes.

Current checkpoint — Rev 0.2-dev16, laptop built from commit 532679e and running on 21 December 2026. All three reliability audit rounds are implemented and regression-tested. The user is happy with the laptop shell and will fine-tune the TOML configuration separately. The live bar, notification daemon, launcher, window switcher, tray and audio dropdown, wallpaper picker, power menu, time tools and theme editor are in usable shape. Remaining shell work includes clipboard entry, home-PC cutover, live service and hardware checks, and long-running stability. Single-process consolidation remains deferred. See [the verification ledger](FEATURES.md) for test evidence and the historical [Rev 0.1 checklist](REV_0.1_CHECKLIST.md) for the approved GUI baseline.

## Home desktop soak · 18 December 2026

The user wants to complete outstanding feature work before the extended daily-use soak and further architectural changes. The home baseline is recorded for comparison. Use the current build through windowed games (including Super+B), media playback, tray actions, utility launches, notifications, wallpaper selection and normal display sleep/wake. Record symptoms and the affected process before restarting when practical. Compare the resident bar and notifier's memory, CPU time and process uptime against the baseline in FEATURES.md after sustained use. Existing repository-local service logs are in target/live-bar.log and target/notification-daemon.log. Complete next-login, physical monitor changes and stress tests separately. Check that the NetworkManager and Blueman tray applets survive resident-bar restarts, following the observed clean applet disappearance and successful manual relaunch. The user briefly saw both music navigation controls disabled in the player and media dropdown after the notification artwork update. A process restart restored them and both MPRIS capabilities were true afterward. If it recurs, collect the player state before restarting. Soak duration and acceptance remain open.

## Deferred tray overflow idea

The user chose to let the tray grow naturally into the available bar space. A clickable expand/collapse control can be considered later if real usage becomes crowded.

## Standalone file manager and file picker · 21 December 2026

The user approved a native three-pane file manager with live device mounting, file operations, application associations, archive actions and eventual file-preview and portal chooser support. It will remain a standalone process after resident shell consolidation. On 21 December the user changed the development order to prioritize a headless backend, independent file-integrity verification and hours-long stress tests on an empty drive at the home PC before GUI implementation. The drive identity and permitted test paths must be established before testing. See [design and development stages](file-manager/DESIGN.md), [risk assessment](file-manager/RISK-ASSESSMENT.md), [upstream source research](file-manager/UPSTREAM-RESEARCH.md) and [backend validation and endurance plan](file-manager/BACKEND-VALIDATION.md).

Independent review refined this sequence to require the [backend operation contract](file-manager/BACKEND-CONTRACT.md), verifier sabotage, copy-only development, deterministic hard-kill/fault recovery, then same- and cross-filesystem moves before endurance testing. Durable journal recovery and child-process ownership are explicit requirements. Destructive virtual-disk scenarios are separate from the home-drive soak; Trash, archive and device actions have separate validation gates.

A subsequent review narrows the first implementation milestone to [one regular-file copy to an absent name](file-manager/COPY-MILESTONE.md). The [declarative oracle fixtures](file-manager/fixtures/copy-v1.json) specify initial inventory, fault schedules, journal checkpoints, interrupted states and terminal verdicts. Qualification of the verifier and no-replace capability precedes that engine; replacement, directories, links, metadata and moves expand through separately approved gates.

Initial copy-v1 implementation is built and laptop quick qualification passed all 48 fixture IDs and checker controls. Seven principal seeded local runs completed 978 copies without integrity mismatches. Home-PC qualification passed all 48 cases on repository ext4 and the designated 970 EVO. The eight-hour retain-all copy-only run passed 22,747 copies and independent clean-remount read-back. The experimental tree path passed local and drive quick tests and a 483,000-file workload with same-mount rehash. The updated [master validation plan](file-manager/MASTER-VALIDATION.md) governs technical readiness: G0/G1 and subsequent tree gates remain open. The user prioritizes robust transfers of thousands of files. Follow the [progressive test rounds](file-manager/BACKEND-VALIDATION.md#development-and-endurance-sequence), including bulk directory trees, metadata, conflicts, moves, faults and combined endurance, and maintain the [test ledger](file-manager/TEST-LEDGER.md). GUI integration remains pending backend review.

## Deferred single-process shell · 18 December 2026

The user chose to finish building the live shell with the current independent application modes and separately restartable bar and notification daemon. Once feature development is complete, revisit the original design of one resident shell process and event loop, sharing the Wayland connection, EGL/OpenGL resource domain, image textures and font caches. Open and close individual application surfaces through lightweight session-scoped IPC requests from Hyprland keybindings. Keep desktop service workers event-driven and preserve the standalone development and demo modes. Evaluate memory usage, launch latency, resource cleanup and the effect of a process failure before switching the production startup scripts.

## Proposed reliability review · 18 December 2026

Grok reviewed an earlier Rev 0.2-dev16 source tree. A follow-up source review at commit `bea6eb1` identified the following candidates for investigation before single-process consolidation. The user requested a validation-first approach and asked to investigate all candidates together. Review the results with the user and agree on the appropriate behavior before changing implementation. Implement and regression-test only the confirmed issues. The initial validation results are recorded below.

| Candidate | Current source evidence | Validation before changing code |
|---|---|---|
| EGL and graphics failure handling (high) | `src/egl.rs` panics when display, context, surface, make-current or swap operations fail. `src/render.rs` also assumes several GL allocations succeed. | Distinguish startup failures, recoverable surface failures and context loss. Check how each propagates, whether cleanup is safe and whether other surfaces could continue. Establish the proper recovery or orderly exit for each case. |
| Service snapshot mutex poisoning | Snapshot exchange uses `lock().expect()` or `unwrap()` in tray, notifications, audio, MPRIS, workspace/window feeds and music import. Poison requires a panic while the lock is held. | Identify reachable panic sources and which protected data can safely be replaced or recovered. Reproduce worker failure with an isolated test and examine the GUI/worker outcome, especially where native callbacks are involved. |
| Service reconnection | MPRIS and tray workers can exit after loss of the session bus; the notification feed returns a disconnection error to the application loop. Audio and workspace workers already have reconnect paths. | Simulate interrupted and restored private service connections. Verify stale state removal, event subscription and discovery order after reconnection, no healthy-service polling, and clean worker shutdown. Decide whether daemon failure needs orderly restart or in-process recovery. |
| Wallpaper helper lifetime | `src/wallpaper.rs` waits for `awww` via `Command::output()` and joins the applying worker on picker drop. | Use a repository-local helper that stalls instead of invoking the production wallpaper daemon. Check picker responsiveness, shutdown time and child reaping. Choose a bounded timeout or cancellation behavior if necessary. GUI utilities that are intentionally long-lived have different lifetime requirements. |
| Image worker initialization and failure | `src/render.rs` calls `Loader::new().expect("image worker")`; ordinary missing and corrupt images already have fallback behavior. | Inject worker creation and worker disconnection failures in isolation. Check whether text and icon placeholders can continue rendering, whether the wake source remains valid and whether retry is appropriate. |
| Native FFI contracts | The GIO, PulseAudio, EGL, XKB and image/eventfd boundaries already contain local safety comments, with some library initialization assertions. | Review actual function signatures, nullability, ownership, callback lifetimes, thread affinity and teardown against the installed interfaces. Identify missing or incorrect invariants and document those explicitly. No blanket rewrite of native bindings. |

Other audit points were lower priority after source inspection. Wallpaper filenames are filtered before catalog matching, theme preset reads return errors, invalid TOML reloads keep the last good configuration, and missing images already have fallbacks. The runtime library names and Rust 1.90.0 toolchain are documented in DEPENDENCIES.md and README.md. Test-only panics are normal assertion failures. Internal unreachable branches should be reviewed when evidence shows an invalid action can reach them. Keep dependency updates deliberate and locked. The existing physical monitor hotplug, fractional scaling, mixed reservation and long-running hardware verification work remains relevant. These observations are source review findings, with no new runtime validation claimed.

### Validation results · 18 December 2026

All probes ran against an isolated repository-local copy of the current Rust source and the installed Intel laptop libraries. The temporary audit code and executable are retained under `target/reliability-audit/` for follow-up. No production behavior, real wallpaper, session bus or running bar/notification service was changed. The deliberate failure probes characterize existing behavior. Their successful assertions mean the failure was reproduced.

| Candidate | Observed result | Proposed priority and disposition |
|---|---|---|
| EGL and graphics failures | Injected `eglSwapBuffers` failure with `EGL_BAD_SURFACE` into a real offscreen EGL window. Existing `Window::swap` panicked at `egl.rs:44`. No natural driver failure or context loss was observed. | Confirmed failure handling gap. High priority; distinguish recoverable surface errors from fatal display/context errors, and verify teardown before deciding recovery. |
| Snapshot mutex poisoning | Deliberately panicked a worker while holding the tray snapshot mutex. The real `Feed::take` then panicked on `PoisonError`. Source inspection found simple protected exchanges and no demonstrated ordinary producer panic while holding the lock. | Conditional failure confirmed, natural trigger unproven. Lower priority than service disconnection or EGL. Review which fully owned snapshots can be safely discarded or recovered, including callback boundaries. |
| Service reconnection | Stopped three separate private buses and started replacements at the same addresses. MPRIS remained running but its feed FD became `-1` after five seconds. Tray and notification probes each exited with signal 15 (SIGTERM). Installed GIO introspection documents `g_bus_get_sync` connections usually default to `exit-on-close = true`, which raises SIGTERM on remote closure. Ordinary MPRIS player disappearance remains covered by existing fixture tests. | Confirmed, highest priority. Decide how to distinguish service/bus disruption from session termination. Validate stale state, reconnection and resubscription on a private bus; retain event-driven operation. |
| Wallpaper helper lifetime | A fake `awww` executable slept for two seconds. Dropping the picker immediately after queuing the command took 2.002 seconds because the worker joined after the helper exited. The finite child was reaped by `Command::output`. | Confirmed shutdown wait. Bound or cancel a stalled helper and verify child reaping; preserve valid wallpaper transitions. |
| Image worker failure | With an initialized Intel GLES renderer, lowered the probe process's soft file descriptor limit to force a real `eventfd` EMFILE error. The image path panicked at `render.rs:419`. A separate closed-channel probe showed the loader silently drops a request and publishes no result. | Confirmed initialization failure and conditional disconnection handling gap. Supply a placeholder/failure state, with bounded retry if needed. |
| Native FFI contracts | C compiler and Rust probes agreed on PulseAudio sample-spec/channel-map/volume sizes, all accessed sink prefix offsets, server default-sink offset, and GDBus vtable size and padding offset. All scanned GIO and PulseAudio library symbols resolved (80 and 20). Installed GIO documentation confirms same-thread signal unsubscription prevents later callbacks, and confirms the exit-on-close behavior above. EGL, XKB and eventfd ownership reviewed in source. | No ABI layout or missing-symbol defect reproduced on this laptop. Document and tighten contracts where necessary; this is a scoped check, not a complete ABI or memory-safety proof. |

The unchanged production source subsequently passed all 179 checks in the combined regression suite, including ordinary, Intel offscreen and private service tests. The user agreed to fix the issues in staged rounds and start with D-Bus recovery. Retain the current dependencies, native renderer and service architecture. Run targeted failure regressions after fixes, followed by the normal combined suite and relevant live hardware verification.

### Reliability fix checkpoints

- [x] Round 1 — D-Bus recovery. Private bus connections disable exit-on-close, clear obsolete snapshots, retry after failure and resubscribe/reclaim names on a replacement bus. Preserve generation-bound actions and interrupt retry waits on shutdown. All 180 regression checks passed, including an isolated bus restart with multiple retries, reused unique owner name, fresh tray/notification identities, stale intent rejection, normal controls, no healthy-service polling and shutdown during a second outage. See FEATURES.md for evidence. Live desktop use of the rebuilt services remains to be checked.
- [x] Round 2 — EGL failure handling. Return structured errors, clean up partial resources, retry affected surfaces independently, rebuild shared display/context and renderer while preserving Wayland roles, and exit cleanly on persistent standalone or rapid repeated context failures. All 181 combined regression checks and nine visible Intel fault-injection scenarios passed, including successful frames on all three mock surfaces after shared-context recovery. Physical GPU reset and AMD coverage remain open. See FEATURES.md.
- [x] Round 3 — wallpaper helper timeout/cancellation, image worker failure handling, conditional snapshot mutex recovery and FFI contract documentation. The helper has a 30-second submission deadline and is cancelled and reaped when the picker closes. The renderer retains cached artwork and uses placeholders after image-worker initialization failure or disconnection. Replaceable snapshot and intent slots discard an interrupted exchange. Documented native ownership and ABI contracts using the earlier audit and installed headers. All 185 combined checks passed on the home PC, including the three AMD offscreen tests. Live wallpaper behavior and desktop soak remain open.

## Native music player · library and playback · 18 December 2026

The user approved the laptop shell and made the local MP3 collection available for work on a separate music player while audio cannot be tested at work. Begin with the native GUI, actual library, playlist and queue management. Keep Tauon available. The user prefers a compact album-grouped track list, filtering, playlist tabs and playback controls at the bottom. Artwork belongs in the bar’s media dropdown rather than the music window. Integrate actual playback and the existing MPRIS bar controls later. Keep playback ownership separate from the bar process and the player window so closing a window can leave music playing.

- [x] Render the standalone native music library from `~/Music`, with compact album-grouped rows, playlist tabs and contextual track actions.
- [x] Build a persistent SQLite metadata index with background import progress, cached durations and track/disc tags, direct cached reopening and explicit refresh of changed files.
- [x] Implement persistent ordered playlists and queue, selection, rename, remove and reorder controls using a project-local SQLite database.
- [ ] Review the window layout and management workflow on both machines.
- [x] Prepare playback queues from the currently filtered list, keep the selected track as the start, persist shuffle mode and support dragging the scrollbar through large libraries.
- [x] Publish actual playing-track artwork and playback metadata to the existing MPRIS bar media dropdown. Keep the music window compact. The user chose an explicit library refresh workflow.
- [x] Add the first playback engine, playback state, queue advancement, resume position, and MPRIS service using existing FFmpeg and PulseAudio output. Silent-stream and private protocol tests verified source rates of 44.1 and 48 kHz, playback controls, embedded artwork and Spotify switching. The isolated live music window retained playback when closed and reopened in the same process.
- [x] Add individual music volume sliders, native stream mixer synchronization, persisted music volume, resident Quit and a retained paused title with a right-side status icon. Silent-stream tests verified MPRIS and pactl volume updates, retention on resume and track change, and bar Quit dispatch.
- [x] Simplify the music player to one searchable library, capture playback order from the full library or search results, follow track changes in the selected row, display artist and title in the footer, and apply both volume sliders during dragging. Legacy named playlists remain in storage for compatibility.
- [x] Use the approved two-row music footer layout, with grouped icon transport, repeat-current-track and shuffle, volume, animated artist/title, wide seek timeline and elapsed time.
- [x] Apply shuffle immediately during playback, preserve the current stream and position, use the randomized order for forward/backward controls and EOF, and restore the original library order when disabled. Persist the permutation and migrate legacy shuffled path lists.
- [x] Send native song-start and track-change notifications through the active desktop notification service, including during resident playback. Avoid duplicates from pause, seek, mixer changes and repeat.
- [x] Include album artwork in song notifications and match artist/title typography in the live notification and media dropdown.
- [ ] Verify listening with the actual home music collection and Spotify, long-running position accuracy, audio fidelity and playback recovery during normal use.

Earlier audio engine candidates included [Rodio](https://github.com/RustAudio/rodio) with [Symphonia](https://github.com/pdeljanov/Symphonia) for decoding and output, and [Lofty](https://github.com/Serial-ATA/lofty-rs) for tags and embedded artwork. Index the music directory read-only in local SQLite, store ordered playlists and the play queue separately, and update the index on filesystem events. Own the MPRIS metadata and track change events, and expose the upcoming queue to the native UI. Restore the last track and position. Tauon lacks the MPRIS TrackList and Playlists interfaces according to its [remote control documentation](https://tauonmusicbox.rocks/manual/remote-control/).

Audio quality requirements: retain the source sample rate and channels where possible, avoid unnecessary resampling, keep gain and ReplayGain explicit, and verify with known PCM/lossless inputs. PipeWire can resample streams, and Rodio's mixer can convert rate/channel formats, so compare the full path and preserve the option of direct audio output where needed. See [PipeWire](https://docs.pipewire.org/1.4/page_man_pipewire_1.html), [Rodio mixer](https://docs.rs/rodio/latest/src/rodio/mixer.rs.html), and [MPD's audio documentation](https://mpd.readthedocs.io/en/stable/user.html). The existing FFmpeg executable already supports PulseAudio output on the home PC, so the first implementation uses it without installing or changing Cargo dependencies. The playback worker uses GIO subprocess completion and source-rate float PCM. Future native decoder or direct hardware output evaluation remains open.
