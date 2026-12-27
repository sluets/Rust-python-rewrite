# Verification ledger

## File guide · 27 December 2026

Mapped the current checkout in the [file guide](docs/FILE_GUIDE.md), including the combined host, configuration, test fixtures and separate file-manager backend. Documentation review only.

## Home resident shell · 27 December 2026

**Home AMD Hyprland · Rev 0.2-dev16 · base `1004353` plus working tree** — Stopped PIDs 160776 and 160789 via `./restart.sh --stop`, rebuilt with the locked toolchain, validated configuration and restarted the separate services. Tray PID 213920 and notification PID 213933 owned their respective names. Both displays reserved 51 px. Saved this build as `target/pre-host-shell-lab` for rollback.

**Combined build** — The new `--app live-shell` uses a shared renderer, event loop and configuration. Existing commands send bounded requests to a session-scoped Unix socket with peer credential checks. The host owns the launcher, window switcher, calculator, theme editor, wallpaper picker, timer and power menu. The window switcher has separate search state and can list other windows owned by the host. Music remains independent.

**Regression checks** — The isolated copy passed `./test.sh --offscreen --tray --mpris --notifications --recovery` after correcting borrow and Clippy findings. Formatting, locked checks, strict Clippy, 209 ordinary tests, four offscreen GLES checks, eight private service checks, release build and configuration validation passed. The two helper scripts passed Bash syntax checks.

**Private host** — The first fixture needed a GLib event loop and the active theme preset. A later nested checkout exceeded the Unix socket path limit. A byte offset also missed a pause event in a decoded trace. The corrected run from the main checkout used the isolated candidate binary. It mapped all seven utilities concurrently, repeated the launch commands, observed the same identities, updated MPRIS playback, reloaded the bar configuration and displayed and closed a notification. All seven windows closed while both bars and D-Bus registrations survived. A separate forced exit released both private names and layers. No power or wallpaper changes were requested.

**Home cutover** — Stopped the two services, rebuilt and validated the combined release, and ran `./restart.sh host`. PID 224469 owned both the notification and StatusNotifier watcher names. One bar on DP-1 and one on DP-2 each reserved 51 px. Repeated startup and service commands kept one resident process. Opened and reopened Calculator, Applications and Windows together, displayed and closed one notification and closed the three test windows. A final check showed both bars and service names intact, 20 threads, 44 descriptors, 175,388 KiB RSS, 48,046 KiB PSS and zero swap. This was a short post-start sample. The combined host still needs endurance and fresh-login verification.

**Window rules** — The user updated the dedicated home Lua rules after the cutover. The file matches all seven live classes for floating and centering. Calculator, Timer and Theme can lose focus. Applications, Windows, Wallpapers and Power use `stay_focused`. Hyprland 0.57.2 reported no configuration errors. No shell utility was mapped during the readback, so focus and placement still need an interactive check.

## Home playback and launcher follow-up · 27 December 2026

**Home desktop · Rev 0.2-dev16 · base `1004353`** — The user confirmed launcher copy and paste and a good seek-slider response with physical input on the resident build. A separate read-only panel saw elapsed-time jumps from 26 to 96, 97 to 148 and 149 to 194 seconds during the check. The trace did not measure pointer coordinates or the exact size of each drag. Both displays reserved 51 px.

**Simulated playback** — A private Spotify-compatible player started at 12.920 seconds and later emitted Seeked at 108.920 seconds. The original panel took 1.000 and 0.999 seconds to advance the respective labels. The corrected panel took 80 ms in both cases. Both runs used one GetAll and two Position reads. The new local deadline follows the next playback second or track end and accounts for playback rate. A pending seek preview uses its existing confirmation or timeout.

**Live AMD Hyprland** — Used separate instrumented release builds with click-through, non-reserving surfaces, artwork downloads and duplicate notices suppressed. The first setup attempted to add a second media namespace key. Replacing the existing key in the test copy allowed the panel to launch. Over 180 seconds on the original build, the median delay was 139 ms across 175 consecutive label changes spaced more than 800 ms apart. Over 360 seconds on the corrected build it was 0.8 ms across 357 such changes. These are timings of scene labels against a projected clock anchored by occasional reference readings. They exclude compositor presentation time. The earlier 1.924-second gap was a comparison at arbitrary sampling times.

**Clock corrections** — The corrected trace included three one-second backward label changes near track transitions. A further 300-second event trace saw Spotify emit two Seeked signals before a metadata change. The panel adjusted its timing to the new samples. The projected reference can drift across such events. The resident bar continued running the original build.

**Build and regressions** — Six ordinary tests failed in the sandbox on socket and helper paths. The host rerun passed 209 ordinary tests with 15 ignored. A separate locked Rust 1.90.0 checkout copy passed `./test.sh --offscreen --mpris --notifications --tray --recovery`, including formatting, all-target checks, strict Clippy, release build, configuration validation, four surfaceless GLES checks and eight private service checks. The instrumented build disabled dismissal surfaces and produced unused-code warnings. The uninstrumented build passed strict Clippy.

**Service recovery** — A private player disconnected during a delayed Position request. Both bars cleared the player in 167 ms from the start of the reload check. A replacement owner appeared on both bars in 1.438 seconds with one GetAll and one Position read. The private PipeWire fixture recovered two sinks with a different default and confirmed mute. The candidate bar recovered from two forced exits with both outputs ready in 107, 84 and 82 ms over three launches. The private notification daemon recovered from a forced exit with an active card. The two launches displayed a card in 89 and 90 ms and cleared the name and layer in 7 and 6 ms.

**Notification faults** — Two cold runs reached the first overlay check before a frame was ready. A traced rerun recorded a 209 ms first draw and a layer 201 ms after the burst. Replaced the 120 ms delay with a two-second wait for the expected count, retaining duplicate detection. The corrected workload passed. A separate private daemon rejected a malformed Notify signature, retained a persistent card after sender disconnect, rendered with 16 MiB and 16 MiB plus one byte image payloads, and survived 100 replacements during a theme reload. The check verified frames and cleanup. The decoder rejects the oversized hint.

**MPRIS controls** — The original release handled 120 bursts at five-second intervals across ten minutes. Each burst sent 5,000 Seeked and 1,000 repeated metadata signals, then alternated playback status. Both outputs rendered the final state within 243 ms on every burst. The private player counted one GetAll and 121 Position reads. From the first to the last burst RSS rose from 168,308 to 173,608 KiB. The bar held 16 threads and 30–31 descriptors. A headless worker gained 92 KiB over 40 mixed bursts. A separate GUI run with 80 status changes alone gained 420 KiB from first to last. These workloads differ in duration and frame count.

**Fault isolation** — The first `--live --bursts 121` run stopped at burst 116 waiting for a paused frame on both outputs. The trace showed repeated access denials for the private StatusNotifier host. The cause of the frame timeout is unresolved. An untraced copy with the same denial gained 5,616 KiB from first to last over 120 bursts at five-second intervals. The one-second version gained 1,136 KiB. The fixture now permits the private KDE service names and reports layer and player state on timeout.

**Retry cleanup** — With the tray host deliberately denied and no player, a 60-second bar sample gained 1,080 KiB. The worker now closes the session and runs bounded nonblocking GLib iterations after unregistration and before retry. The corresponding sample gained 184 KiB. The first isolated suite used the probe binary name and stopped at the configuration check. Restoring the standard manifest in the isolated copy allowed the full combined suite to pass again with the cleanup change.

**Matched retry test** — Two non-reserving bars on separate private buses ran for 180 seconds with tray host registration denied and no media events. The original bar went from 168,024 to 169,748 KiB RSS. The corrected bar went from 168,028 to 168,228 KiB. Each recorded 180 denials, 366 frames and 29 descriptors at the final sample. Both cleaned up their layers. The test isolates the retry path. Longer service outages remain open.

**Notification stress** — The original release passed `python3 -IB tests/notifications_fixture.py --stress 1800` on one private daemon in 1,808.65 seconds. All 169 workloads verified 183,027 Notify calls and 106,977 exact close signals. Post-workload RSS ranged from 172.14 to 172.32 MiB and PSS from 33.22 to 36.08 MiB. Every idle interval recorded zero CPU ticks. Each workload ended with 12 threads and 16 file descriptors. The longest measured call took 7.267 ms. This run included concurrent private bar tests and normal desktop use.

**MPRIS rerun** — With tray registration permitted, the playback timing candidate completed all 121 bursts, including 605,000 seeks and 121,000 metadata signals. Both bars rendered the final state within 304 ms on every burst. RSS rose from 167,972 to 168,608 KiB and held steady from burst 70. The bar retained 16 threads and 30 descriptors. During the subsequent stalled request both bars reloaded in 134 ms and published pause in 993 ms. The player counted one GetAll and 124 Position reads including the recovery check. This run used the candidate before the separate tray cleanup change.

**Resident check** — At the end of testing the original bar and notification daemon retained PIDs 160776 and 160789 and their D-Bus names. Each display had one resident bar and 51 px reserved. All private layers cleared. The services had been running for about 6 hours 21 minutes. The changes were verified in isolated builds.

## Home desktop controls and Spotify timing · 27 December 2026

**AMD Hyprland · Rev 0.2-dev16** — Used a separate instrumented release build with non-reserving layers, no pointer or keyboard input and the real session services. The first compile attempt used a test-only media constructor. The corrected copy suppressed duplicate Spotify notices and artwork downloads. The driver used the shell's action handlers. The resident bar remained visible on DP-1 and hidden on DP-2.

**Installed tray** — The test host attached to the existing watcher. It opened all four active items on both displays. Spotify's passive item stayed hidden. The first pass sampled two menus before the resize settled. The rerun waited for the final layout. Both outputs showed Blueman with 16 rows at 396 × 612, Discord with 6 at 396 × 272, NetworkManager with 19 at 396 × 714 and Steam with 16 at 396 × 612. No menu actions were selected.

**Physical audio and alarm** — The Topping E30 II Lite was the only sink. The test slider changed its level from 100% to 99% and back to 100%. The bar confirmed both changes and pactl reported the original two channel values of 65,536 after restoration. A next-minute alarm ran for 52 seconds with Timer closed. Both test bars displayed and cleared the alarm indicator. The resident notification service returned one ID and displayed the card on DP-1. The test closed that card.

**Spotify** — On DP-1 the test dispatched one seek to the nearest slider step, from 13.651 to 13.586 seconds. The time label held at 0:13, then advanced to 0:14 and 0:15. Playback continued on the same track. In a separate read-only 30-second comparison, the reported position led the rendered whole-second label by 0.921–0.923 seconds on four samples and 1.923–1.924 seconds on the last two. A follow-up showed consecutive labels from 1:29 through 1:46 with differences of 0.860–0.862 seconds. The larger gap did not recur in that shorter sample. A large seek, physical pointer interaction and sustained timing remain open.

**Cleanup** — Verified the original reservations and resident service PIDs after the test layers cleared. The Rust notification daemon retained its name.

## Tray menu faults and owner replacement · 27 December 2026

**AMD Hyprland · Rev 0.2-dev16** — Built a separate release copy with an action driver in the test event loop. The driver used the bar's tray click and menu row handlers on DP-1. The private StatusNotifier fixture used its own D-Bus session and non-reserving bars. Three runs progressively added a malformed root reply and owner replacement. The production binary stayed running.

**Timeout and malformed replies** — The first GetLayout call took 1.2 seconds and exceeded the 800 ms timeout. Both bars rendered a private height change in about 126 ms while the call was pending. The late layout did not reopen the popup. The second request returned a string in place of the root layout. Each failure produced exactly one ContextMenu fallback. A mixed layout with a string, a valid Open row and an integer produced only the Open row. A normal layout then showed Open, More, a separator and disabled text. Both valid menus delivered one click on row 1.

**Owner loss** — Closing the original item's connection while its menu was open cleared the icon, menu and popup. A new connection registered under the same name. The bar showed one item and delivered the next click to the new owner. Each owner received one property read. The private layers cleared, the original reservations remained in place and the resident bar and notification daemon retained their PIDs.

## MPRIS burst and delayed player · 27 December 2026

**AMD Hyprland · Rev 0.2-dev16** — Ran `python3 -IB tests/mpris_stress.py --live` three times with the existing release, a private player and two non-reserving test bars. Each fresh process received a burst of 5,000 Seeked signals and 1,000 repeated metadata signals followed by a playing status. The final playing state and frames on both outputs arrived in 120, 122 and 121 ms from the start of each burst. The trace counted 4,000, 3,925 and 3,666 media updates in the GUI. The corresponding RSS increases were 136, 48 and 12 KiB. Each process had 16 threads before and after. These are short bursts with tracing enabled.

**Delayed response** — The player delayed its next Position reply by 1.6 seconds. A private bar height change reloaded and rendered on both outputs within 134–137 ms of observing the blocked request. The paused state appeared after 984–1,006 ms, before the reply. The next playing event restored both bars. The final run recorded one GetAll and four Position reads including 1.1 seconds of idle time. The private layers cleared and the original reservations remained intact.

**Regression** — Repeated the private audio and bar recovery fixtures after sharing the process and timeout helpers. Both passed. Sustained MPRIS traffic and long-term resource growth remain open.

## Private PipeWire restart · 27 December 2026

**AMD Hyprland · Rev 0.2-dev16** — Ran `python3 -IB tests/audio_recovery_fixture.py --live` with a non-reserving test bar on both outputs and private PipeWire and Pulse sockets. The fixture uses two stereo null sinks. The first invocation lacked the local import path under Python isolated mode. After that correction the trace showed reconnection but the test timed out expecting a redraw. The disconnected fallback and the new full-volume sink share the high-volume icon. The corrected test checks the connection separately and requires new frames for icon changes.

**Release run** — Bar PID 164155 observed two sinks with fixture_a selected. Changing its volume to 25% redrew both bars. Stopping both private servers cleared the outputs to zero and redrew both bars. Restarting them with fixture_b selected restored two outputs. Muting fixture_b through pactl triggered fresh frames on both displays. The same bar survived throughout. The private layers cleared and the original reservations returned.

**Control probe** — A separate copied release build dispatched the bar's SoundVolume and SoundMute actions when the new default sink reported mute. The first command omitted the required live flag. The rerun confirmed 42% on both channels and mute off on fixture_b through pactl. The resident bar and notification daemon retained their PIDs and the Rust daemon retained the notification name. Physical audio controls remain open.

## Desktop launcher clipboard · 27 December 2026

**AMD Hyprland 0.57.2 · Rev 0.2-dev16** — Opened the installed application launcher on DP-1 (Microstep G272QPF E2) with a one-shot floating placement rule and initial focus disabled. The first placement guard stopped when focus moved from the ASUS DP-2 to DP-1. The retry confirmed the launcher was on DP-1 and preserved the active window until the test focused the launcher. Used Hyprland's targeted shortcut dispatcher with the existing release binary.

**Clipboard** — Typed `https://example.org` and sent Ctrl+C. A separate `wl-paste` process returned the exact URL. Ctrl+U restored the original empty field. Ctrl+V restored the typed field with zero differing pixels above the comparison threshold in the cropped search area. Escape closed the launcher process. At 150 ms and again one second later, `wl-paste` reported no selection and could no longer retrieve the URL. Clipboard persistence depends on a desktop clipboard manager. Physical key presses remain untested.

## Isolated shell process recovery · 27 December 2026

**AMD Hyprland · Rev 0.2-dev16** — Ran the existing release at working tree base `e4b27a8`. Both 2560 × 1440 outputs were enabled. The resident log recorded an explicit hide on DP-2. The baseline had one resident bar on DP-1 with 51 px reserved and zero on DP-2. The fixtures used private session buses, separate runtime identities, local configuration and dedicated layer namespaces.

**Bar** — `python3 -IB tests/bar_recovery_fixture.py --live` started a non-reserving test bar on both outputs. Each launch produced frames on both displays, acquired the private tray watcher and accepted a duplicate launch without adding layers. The first attempt cleared both forced exits but expected status zero after SIGTERM. Corrected the assertion to check the terminating signal. The rerun reached readiness in 111, 110 and 110 ms. The first two processes received SIGKILL and the last received SIGTERM. The layers and watcher cleared in 10, 14 and 15 ms respectively. The fixture checked the original reservations and resident layers throughout.

**Notifications** — `python3 -IB tests/notifications_fixture.py --live-recovery` displayed a persistent notice in 91 ms. SIGKILL cleared the private notification name and visible layer in 7 ms. A fresh owner displayed a new notice in 118 ms, handled CloseNotification and exited on SIGTERM. The final name and layer check took 7 ms. These timings include the fixture's compositor queries and readiness checks.

**Resident check** — Bar PID 160776 and notification PID 160789 stayed active. The Rust daemon retained the desktop notification name. DP-2 remained hidden. These are explicit relaunch tests. Fresh login, physical hotplug and sustained workloads remain open.

## Seek slider after release · 27 December 2026

**AMD Hyprland** — An isolated media panel used a private Spotify-compatible MPRIS fixture with a 180-second track. The player returned the old position immediately after SetPosition and emitted Seeked 240 ms later. With a synthetic click from 30% to 60%, the rendered elapsed time went from 0:54 to 1:48, back to 0:54 on release and then to 1:48. After the fix the panel held 1:48 through release and advanced to 1:49. One seek reached the player at 108 seconds. Disconnecting during a second drag cleared the controls. The replacement owner showed 0:42 with zero seek calls.

**Regression checks** — Both timelines use a temporary display target until a matching position arrives, the track changes or 750 ms elapse. The media panel test covers a stale sample, confirmation, paused timeout and connection replacement. The native player test checks the rendered time and the underlying playback position separately. Its first assertion used the wrong paint type and passed after correction. Formatting, Clippy, configuration validation, 208 ordinary tests, four offscreen checks, four private MPRIS cases and private local playback passed on Rev 0.2-dev16.

**Restart** — Verified one bar on each output and Rust notification ownership. The native player reopened stopped at its saved position of 72,617,128 microseconds. Interactive verification with actual Spotify playback remains open.

## Notification stress and service recovery · 27 December 2026

**AMD Hyprland** — Used the existing Rev 0.2-dev16 release on Radeon RX 9070 XT with a private D-Bus session, copied configuration and a dedicated layer namespace. The first fixture launch reused the resident instance identity and exited. The next run isolated the daemon but sent compositor queries to the private runtime directory. Giving the daemon its own identity and keeping the client on the real compositor resolved both setup failures. The initial successful workload handled 1,083 requests and 633 exact close signals in 11.43 seconds. Median D-Bus round trip was 0.125 ms, p95 was 0.318 ms and maximum was 0.366 ms.

**Five-minute run** — The isolated wrapper repeated the same workload 27 times on one process over 308.45 seconds. All 29,241 requests completed with 17,091 matching close signals. Each workload included three rounds of independent notices and same-ID replacements with RGB, RGBA, malformed image hints and changing actions, followed by 30 expirations. Each round showed one layer, which cleared on close. No stale deadlines, duplicate closes or ownership loss occurred. The five-second idle checks recorded zero CPU tick increases. The last sample had 12 threads and 16 descriptors, matching the first completed workload. RSS changed from 172.17 to 172.38 MiB, PSS from 42.53 to 42.73 MiB and private memory from 22.11 to 22.31 MiB. The post-workload PSS dipped to 39.06 MiB once and recovered. These are short-run samples with idle intervals.

**Faults and recovery** — A separate private sender supplied a 16 MiB plus one byte image hint, then empty text with an unmatched action. The daemon remained responsive after sender disconnection. A second client closed the card and queried capabilities. The private session-bus replacement test passed for MPRIS, tray and notifications, including stale action rejection, idle property checks and shutdown while disconnected. The resident PIDs, one bar per output and Rust notification ownership were verified afterward.

**Repeatable fixture** — Added `python3 -IB tests/notifications_fixture.py --stress 300` using the same workload. The repository entry point passed one workload and a timed two-workload run with `--stress 12`. The original private protocol test and `--live` passed, including duplicate ownership rejection and layer reuse. This pass used existing binaries. Longer sustained traffic, GPU utilization, queue measurements and matched laptop coverage remain open.

## Dual-output tray, audio and alarm · 27 December 2026

**Isolated build** — Built a separate release copy with the pinned toolchain and locked dependencies. The fixture drove the bar's action handlers on AMD Hyprland with two non-reserving bars, a private D-Bus session and a private PipeWire server. The production binary stayed running. The first setup on 26 December lacked a client configuration. A retry without the metadata module crashed the private pw-metadata client. Adding the module fixed discovery. The first tray attempt omitted registration and a second used the wrong bus connection. Registration from the item owner succeeded.

**Tray and audio** — The 26 December run delivered the menu action but missed the first output in the compositor snapshot. The 27 December rerun paused the fixture at each menu. Hyprland showed a single menu on DP-1 and then on DP-2. The synthetic item received two layout requests and one click on row 1. The bar changed both channels of fixture A to 37%, muted and unmuted it. The private server confirmed the changes. Selecting B updated the configured default. The fixture then published the effective default through PipeWire metadata to stand in for a session manager. The bar followed B and pactl confirmed it. This checks the request and event response with virtual sinks.

**Alarm** — Both runs armed a next-minute alarm and closed Timer. Both bars showed the alarm target while the window was closed and cleared it at expiry. The private receiver recorded one Shell Lab Timer alarm with timeout zero per run. The rerun waited 19 seconds for the deadline and observed no duplicate during the following 1.2 seconds.

**Resident snapshot** — At 29,763 seconds of uptime the bar had 170,336 KiB RSS, 41,999 KiB PSS, 18 threads, 35 descriptors and 0.45 seconds of cumulative CPU time. The notification daemon had 144,792 KiB RSS, 24,180 KiB PSS, 12 threads, 16 descriptors and 0.02 seconds of CPU time. One bar per output and the original notification owner remained after the test. This single sample leaves resource trends and matched hardware comparisons open.

## Media seeking and player recovery · 26 December 2026

**Private MPRIS fixture** — The existing release test for the Spotify timeline and notification passed with exactly one SetPosition call. The browser fixture received no requests. The test used a local cover and a private session bus.

**AMD Hyprland panel** — A copied release build connected the standalone media window to the private Spotify fixture and injected pointer presses, movement and release into the panel handlers. The first run timed out waiting for the drag preview. Starting playback after the window settled allowed two successful runs. The preview moved from 0:12 to 1:30 on a 3:00 track. Release sent one seek to 90,352,941 µs. The next elapsed label was 1:31. During the second drag, removing the service cleared the pressed state, slider and bar title, and the panel showed No media player. Releasing the drag sent no further seek. Re-registering the player restored 0:42. A separate run closed its connection and registered a new owner, which received zero seeks. Both windows exited normally. Live Spotify controls and long-term timing remain open.

**Desktop audio** — The existing read-only audio test found one connected output with a default volume of 100% and mute off. No control changes were made. These checks used an isolated panel build and the existing test binary.

**Decision** — The user accepts Dunst temporarily owning notifications during a Rust daemon outage and plans to remove it later. No startup or activation settings changed.

## Home startup and service ownership · 26 December 2026

**Configuration review** — The home Hyprland startup module calls start-rust-shell.sh, nm-applet with indicator support and blueman-applet. The Python bar, Python notification and Waybar startup lines are commented out. The active keybinding module maps Super+R to applications, Super+W to wallpapers, Super+M to power-menu and Super+B to toggle-bar. The corresponding bindings appeared in the compositor. The check covered configuration and loaded bindings.

**Live AMD Hyprland** — Two repeat helper calls kept the existing bar and daemon PIDs. The Rust bar owned org.kde.StatusNotifierWatcher and the Rust daemon owned org.freedesktop.Notifications. The watcher listed Discord, Spotify, nm-applet, Steam and blueman-tray. Both 2560×1440 outputs had one 2542×42 bar at a 9 px inset. The 51 px top reservation matched the scaled height and margin. The three visible tiled windows began at y=64, 64 and 754 with no overlap.

**Remaining checks** — Dunst was inactive and its service file still advertises activation for org.freedesktop.Notifications. An existing wl-copy process was present. The process check found no identifiable clipboard manager. The desktop selection was left alone. Physical clipboard shortcuts, persistence after launcher exit, fresh-login startup and interactive binding tests remain open. The first ownership queries used an incompatible Python D-Bus helper and then failed on a unique tray name. Direct bus PID lookups succeeded. This was a runtime and documentation check using the existing release build.

## Launcher clipboard · 26 December 2026

**Build** — Rust 1.90.0 formatting, locked offline all-target checks, strict Clippy, release build and configuration validation passed. All 208 ordinary tests and four surfaceless GLES tests passed. The first compile check caught an unused queue handle name in keyboard dispatch. Corrected it before the full suite.

**Fixtures** — XKB tests checked Ctrl+C and Ctrl+V without repeat. Search tests covered caret insertion, whole-field replacement, focus loss, Unicode, a trailing CRLF, rejected controls and oversized input. A pasted URL selected the direct web result and left the launcher open. The transfer test covered split UTF-8, invalid bytes, the size bound and timeout. A private Wayland peer using the clipboard module and a minimal app fixture verified MIME priority, receipt of a synthetic URL, byte-for-byte copy with the supplied keyboard serial, source cancellation and cancellation of a pending paste. The sandbox denied the initial socket bind. A scoped retry passed.

**Live AMD Hyprland** — Opened the installed launcher, demo launcher and window switcher with isolated configuration copies. All three accepted valid reloads, retained their backgrounds on invalid and missing files, restored the original appearance and closed normally. Restarted the resident bar and notification daemon. Each monitor had one bar and the Rust daemon owned notifications. Clipboard exchange used the private peer. Physical shortcut testing and clipboard persistence after launcher exit remain open. Laptop startup profiling is deferred until the user returns to that machine.

## Draft and playback continuity during reload · 26 December 2026

**Live AMD Hyprland · music** — Used the existing release binary, an isolated library with a 45-second silent WAV, a private D-Bus session and a fixture wrapper that redirected FFmpeg to a real-time null output. A bar height change, invalid clock offset, missing clock file, clock restoration, external theme change and theme restoration produced four successful reloads and two rejections. At all seven MPRIS samples the player reported Playing with the same track ID and FFmpeg PID. Position advanced from 599,040 to 4,504,306 µs. After Pause, another valid reload preserved Paused and 4,504,684 µs exactly. MPRIS Quit exited with status 0. This exercised the player and decoder with a synthetic output.

**Live AMD Hyprland · editor** — A separate locked release build of a copied source tree used the editor's normal controls to set an unsaved accent, 30 px size and unfinished hex input. Assertions on the live reload path confirmed the draft, selected role and input survived valid, invalid and missing-file changes. The preview followed the bar to 44 px. A 32 px bar was valid for the saved theme but too short for the draft. The editor retained the 44 px preview and reported the error. Restoring 38 px cleared the error. An external theme replacement caused Apply to report a conflict while preserving the draft and the exact external file.

**Rerun** — The first test timed out waiting for a dirty editor to close after one request. A repeat run verified that the first request left it open and the second closed it with status 0. The external file still matched after exit. The checkout's production source and resident binaries were unchanged.

## Gradient editing and layout review · 26 December 2026

**Build** — Rust 1.90.0 formatting, locked offline all-target checks, strict Clippy, release build and configuration validation passed. All 206 ordinary tests and four surfaceless GLES checks passed.

**Editor fixtures** — A nested gradient used a linked red start and literal RGBA end. The editor matched both resolved colors, exposed both hit targets, restored the original start and saved the new end in place. The saved text preserved comments and table location. Reopening reproduced the preview. With only a local bar gradient, the preview retained that gradient and the shared endpoint controls had no hit targets. Applying another color edit preserved the absent shared table and the local file.

**Live AMD Hyprland** — Two isolated editor launches used a 1259×1414 window with editor scale 1.4. A nested gradient produced red and green swatch samples (255, 0, 0) and (0, 255, 0). With the table removed both samples showed the background (46, 52, 64). Both windows closed normally. Editing and persistence were exercised in fixtures. Restarted the resident bar and notification daemon and verified one bar per output and Rust notification ownership.

**Layout review** — Source inspection confirmed that calendar and media panels omit gap, the playground has no show_close control, and live launcher, switcher and wallpaper identities take precedence over configured app IDs and window titles. The layout documentation now states these exceptions. Existing parser compatibility remains in place.

## Concurrent configuration edits · 26 December 2026

**Reproduction** — In a copied source tree on ext4, an injected atomic replacement after the final comparison made Apply report success and discard an external comment. A second probe changed the theme size and bar height in sequence. The loader accepted 17 px and 44 px although the only on-disk pairs were 17/38, 19/38 and 19/44.

**Corrective fixtures** — The same late replacement now returns a conflict, preserves the exact external file and leaves the draft dirty. A newly created preset survived a competing Save As. The clean editor suite passed 20 tests, including lock contention, stale drafts, a second writer during conflict recovery and rejection of the mixed read followed by a successful 19/44 read. The second-writer case retained the newest file at the target and the displaced edit at the staging path.

**Build** — Rust 1.90.0, formatting, locked offline all-target checks, strict Clippy, release build and configuration validation passed. All 204 ordinary tests and four surfaceless GLES tests passed. The initial copied package shared the main package's Cargo test identity. Cargo reused its two failing probes on subsequent runs, including after refreshing source timestamps. A broad run against the fault-injected copy also failed ordinary saves and lacked the bundled presets. The corrective runs used distinct package names and a complete clean fixture. Moving the stale test executable and fingerprint aside forced a fresh checkout build. The final test list included the three new regressions and no injected probes.

**Live AMD Hyprland** — Restarted the bar and notification daemon from the rebuilt checkout. DP-1 and DP-2 each had one bar. The Rust daemon owned the notification name. The concurrent edits were isolated filesystem fixtures.

**Limits** — The editor lock coordinates cooperating writers. The exchange can briefly expose a draft before conflict recovery. An external writer holding the old inode open can still write after verification. The second read detects changed inputs across passes. It cannot guarantee a transaction across independently saved files or detect changes that revert before comparison.

## Standalone configuration reload and directory replacement · 26 December 2026

**Build** — Rust 1.90.0, offline locked all-target checks, formatting, strict Clippy, release build and configuration validation passed. All 201 ordinary tests and four surfaceless GLES tests passed. The new inotify test checks removal and recreation, edits to the old and new directories and their themes, and unrelated parent events.

**Live AMD Hyprland** — Used isolated configuration and asset copies, separate utility identities, an empty wallpaper library and an empty music library with a private session bus. The launcher, window switcher, Calculator, Timer, power menu, wallpaper picker, Playground, theme editor and music player each changed their sampled background from #2e3440 to #ad2259. An invalid clock offset and a missing clock file retained the changed color. Restoring the clock file, changing the font and restoring the theme produced successful reloads and the original background. The window switcher needed a shorter fixture socket path after the first launch exceeded the Unix path limit. No power or wallpaper action was selected.

**Regression and rerun** — Before the fix, replacing the config directory left Calculator watching the old one. Editing the new theme did nothing until an edit in the old directory triggered a read. After the fix, edits to the replacement changed and restored the background, and editing the old directory produced no reload. The editor and music player previously failed silently. Both now reported rejection and recovery. A centered Calculator sample matched for JetBrains Mono and a nonexistent family and changed for DejaVu Serif. Earlier edge samples covered only the background. The isolated player quit over MPRIS. Restarted both resident services and verified one bar on each output and the Rust daemon's notification ownership.

**Outstanding** — Concurrent publication and mixed reads across files remain open. The checks measured window appearance and reload diagnostics. Active playback and unsaved editor changes during reload need separate coverage.

## Theme draft validation · 26 December 2026

**Build** — Rust 1.90.0 formatting, locked all-target checks, strict Clippy, release build and configuration validation passed. All 200 ordinary tests and four surfaceless GLES tests passed.

**Editor fixture** — Selecting 32 px with a 38 px bar showed the 40 px height requirement before Apply and kept the previous preview. The warning survived switching color assignments. Saving rejected the same draft and preserved the working file. Selecting 30 px cleared the warning and saved successfully. An 18 px local bar size allowed a 32 px shared theme. These are fixture and offscreen results.

## Shared music theme and bar color sources · 26 December 2026

**Build and fixtures** — Pinned Rust 1.90.0, locked all-target checks, formatting, strict Clippy, release build and configuration validation passed. All 199 ordinary tests and four surfaceless GLES tests passed. Fixtures checked shared music values against bar-only font, size, background, accent, border and animation overrides. Bar colors retained their priority and the source labels followed local style values, explicit overrides and inherited text.

**Live AMD Hyprland** — Used an empty library, a private D-Bus session and an isolated configuration. The initial bus setup needed a listen address and GUID-aware address comparison. One window disappeared during a capture. Full-window hashes varied on retry, including with an opaque background. The final run compared a 160×100 interior frame sample. It stayed identical after the bar-only edit, changed after a shared background edit and matched the original after restoration. Full-window differences on the final run were confined to a small footer region for the bar edit and restoration. The isolated player quit through MPRIS. The resident bar restarted with one surface per output.

## Configuration audit · 26 December 2026

**Source and validation** — Reviewed 13 main TOML files and 37 presets against the current Rev 0.2-dev16 source. The existing release binary passed configuration checks for the active copy and each preset. All 13 missing-file cases failed as expected. The [configuration audit](docs/CONFIGURATION_AUDIT.md) records defaults, priority, write paths, accepted but unused settings and remaining checks. This pass used the existing build.

**Live AMD Hyprland** — Two isolated simulated bars and a simulated notification changed on a valid background edit. An invalid clock offset and a missing clock file each triggered rejection and retained the previous sampled pixels. Restoring the original files restored the initial pixels on both monitors and the notification. The running services used their original configuration.

## Compact tray hover sizing · 26 December 2026

**Build and fixtures** — Rust 1.90.0 formatting, locked all-target checks, strict Clippy, release build, configuration validation, 197 ordinary tests, four offscreen GLES tests and both private tray protocol runs passed. The right-aligned tray fixture verified 20 to 24 logical pixel growth, movement of the preceding items, pointer containment, pressed geometry and menu anchoring.

**Live AMD Hyprland** — The private tray tooltip opened, refreshed and dismissed. Restarted the resident bar and verified one surface per monitor. DP-2 captures showed compact Discord and Steam icons at rest. Hovering Steam enlarged its artwork, drew blue brackets and shifted Discord left. The pointer was restored. No application menu was opened during the capture. The user approved the tray hover behavior on 26 December 2026.

## Live tray hover effects · 26 December 2026

**Build and fixtures** — Pinned Rust 1.90.0, locked release build, formatting, all-target checks, strict Clippy, configuration validation, 197 ordinary tests and four surfaceless GLES tests passed. Both private StatusNotifier watcher modes passed registration and menu action checks. The live-bar scene fixtures checked individual bracket placement, transparent fill, underline, text-only tint, pressed feedback, unchanged hit rectangles and stable menu anchors.

**Live AMD Hyprland** — The first private tooltip run timed out after the pointer left the item before its 600 ms deadline. The retry verified tooltip display, refresh and dismissal. A separate capture without diagnostic outlines showed the current blue brackets and transparent hover fill around the test icon. The resident bar restarted with one surface per output. Discord and Steam were visible on DP-2. Menu interaction checks used synthetic items.

## Hover background and preset restoration · 26 December 2026

**Build** — Pinned Rust 1.90.0, locked release build, formatting, all-target check, strict Clippy and configuration validation passed. All 197 ordinary tests and four surfaceless GLES tests passed.

**Fixtures** — Applied a red shared hover assignment and verified the saved value and the bar's explicit text override. Copied the background into the bar hover fill, selected No fill, saved and reopened the working copy. Both the preview and the live-bar scene retained the brackets with no hover box. Reload saved recovered applied red edits. Reset to preset restored the original Nord draft, and Apply reproduced the bundled file byte for byte in the fixture.

**Live AMD Hyprland** — Captured the isolated editor with red hover brackets and a transparent background. The pressed sample retained its gradient. Verified the two reset controls visually. Restarted the resident bar and verified one surface per output. The working theme matched bundled Nord at the final check. Hover interaction and preset restoration were exercised in fixtures.

## Theme editor color copy and paste · 26 December 2026

**Build** — Pinned Rust 1.90.0, locked release build, formatting, all-target checks, strict Clippy and configuration validation passed. All 194 ordinary tests and four selected surfaceless GLES tests passed.

**Fixture** — Checked disabled Paste before copying, Background to Hover, Restore, alpha preservation after restoring the source, and paste into a bar color and a palette swatch. Copy left the draft clean. The working theme on disk matched the original throughout the test.

**Live AMD Hyprland** — Captured the row containing the hex field, Copy, disabled Paste and Restore in the isolated editor at 1259×1363. Interaction checks used the fixture.

## Bar effects · 26 December 2026

**Build** — Pinned Rust 1.90.0, locked release build, formatting, all-target check, strict Clippy and configuration validation passed. The first release run caught a change in label and bracket draw order in hover_width_and_colors. Restored the original order. The rerun passed 193 ordinary tests and four selected surfaceless GLES tests.

**Fixtures** — Checked independent active and hover styles, hover precedence, text-only and no-brackets behavior, named and RGBA colors, invalid theme values, Escape, Save As, Apply, reopening and default restoration. The editor fixture compared bar.toml before and after the changes. The GLES run drew the effects menu.

**Live AMD Hyprland** — On isolated demo bars, reloaded a red active underline, red pill and text-only style. Both DP-1 and DP-2 showed 24, 530 and zero red pixels respectively in the first 150 pixels of each bar. Restoring the original copy reproduced the original workspace pixels on both outputs. Captured the editor's Bar effects button. Live changes used atomic file replacement. Menu selection and saving used fixtures. Restarted the resident bar and verified one surface per output.


## Theme editor bar preview · 26 December 2026

**Build** — Rev 0.2-dev16, pinned Rust 1.90.0. Formatting, locked all-target checks, strict Clippy, release build and configuration validation passed. The sandbox run had six failures in socket and worker fixtures. The same suite with local socket access passed all 190 ordinary tests. Fifteen tests were ignored by the ordinary run.

**Simulated checks** — Compared utility label fonts, sizes, colors, brackets, button widths and fills against live-bar scenes for normal, hovered, selected and pressed states. The preview has no hit targets. Editor fixtures covered linked palette changes, bar overrides, preset browsing, Escape cancellation, Apply, Save As, Revert and file conflict protection. All four selected surfaceless GLES tests passed on the Radeon RX 9070 XT.

**Live AMD Hyprland** — Opened the editor and isolated non-reserving demo bars on DP-1 and DP-2 at 2560×1440, scale 1. The captured editor preview showed all four states. Atomically replaced the isolated working theme with Gruvbox, then restored Nord. Both bars submitted fresh frames after each reload. On each output the captured bar pixels changed and returned to their original SHA-256 hash. The resident bar restarted with one surface per output. Live reload used file replacement. Editor input and save actions were exercised in fixtures.


## Launcher startup improvements · 26 December 2026

**Build and fixtures** — Locked Rust 1.90.0 release build, formatting, all-target checks, strict Clippy, configuration validation and 188 ordinary tests passed. The cache test exercised positive and missing results, new higher-priority icons, unchanged publication and malformed data recovery.

**Live AMD desktop** — Ten warm starts with parallel discovery and cached icon lookups reached first swap in 48.75 ms median and first presentation in 59.60 ms median, down from 99.52 ms. The cache reduced icon probes to 711 and retained its inode and timestamp on repeat launch. The [comparison](docs/LAUNCHER.md#desktop-measurements) records the intermediate build and forced rebuild. During an isolated exclusive SQLite lock, the window appeared in 57.28 ms and the catalog arrived in 669.40 ms. Closing a second blocked launch stopped both SQLite helpers. The bar and notification daemon resumed with one bar per monitor.

The reported delay occurs primarily on the work laptop. First login and post-inactivity measurements there remain open. Full catalog caching and font selection changes are deferred pending those results.

## Launcher startup profiling · 26 December 2026

**Build** — Rust 1.90.0 formatting, locked all-target checks, strict Clippy, release build, configuration validation and 187 ordinary tests passed. The first timing implementation rejected a compositor timestamp slightly ahead of callback receipt. After correcting the monotonic clock conversion, ten first submissions were discarded. Following subsequent feedback captured the first presented buffer in all final runs.

**Live desktop** — On AMD Hyprland, the installed launcher reached its first swap in 88.12 ms median and first presentation in 99.52 ms median across ten warm starts. Worst presentation was 105.19 ms. Font initialization was the largest measured stage at 38.93 ms. The [baseline](docs/LAUNCHER.md#desktop-measurements) includes both controls and first samples. First login, extended idle and Intel measurements remain open.

**Privacy and opt-in** — A synthetic Firefox database produced a separate bookmark timing and four SQLite invocations. The output omitted the fixture URL and database path. An ordinary launch emitted zero startup lines. The bar and notification daemon restarted successfully and one bar remained on each output.

## Single-instance shell utilities · 26 December 2026

**Build and fixtures** — Rust 1.90.0 formatting, locked all-target checks, strict Clippy, release build, configuration validation, 186 ordinary tests, four private MPRIS checks and the private notification protocol passed. The instance test covers concurrent opens during startup and rebinding after exit.

**Live Hyprland** — On AMD, five simultaneous launches per utility produced one owner for Calculator, Theme Editor, Applications, Windows, Wallpapers and Playground. Moved each test window from workspace 2 to workspace 3 without following it. Reopening returned the same PID and window address to workspace 2 with focus. The same move passed for Music using an isolated library. Five requests each for Timer and the live power menu reused the bar-owned windows, including reopening Timer through its other command. No power action was invoked. Repeated service starts left one notification owner and one bar on each monitor.

**Playback** — The private music fixture and isolated live window check passed. Playback continued after window closure, paused through MPRIS and reopened in the same process. The live window fixture reported unavailable notification delivery on its private bus after the protocol test's service exited. The separate protocol run verified track notices. Special workspaces and non-Hyprland focus remain unverified.

## Spotify notification follow-up · 26 December 2026

**Live diagnosis** — With permission to advance tracks, observed Spotify sending the song title with an opaque Skip action and no image. Shell Lab sent the same title with artist and RGB artwork and no actions. The Rust daemon now removes the native Skip action and waits up to one second for the cover card. A late native duplicate with the same title leaves the current artwork card visible.

**Checks** — Formatting, locked checks, strict Clippy, release build, configuration validation, 185 ordinary tests, four private MPRIS cases and the private notification protocol passed. The private Spotify case now sends both notifications. Unit coverage includes fallback timing, late duplicate handling and another application's Skip action.

**Live verification** — Restarted the notification daemon and confirmed its D-Bus ownership. A new Spotify track produced a 330 × 90 card on DP-2 with no extra action row. Compared the artwork interior in a transient compositor capture against the transmitted cover. Mean absolute RGB difference was 14.25 on the 0–255 scale after resizing. The capture stayed in memory.

## Spotify dropdown, track notices and editor preview · 26 December 2026

**Live discovery** — Spotify reported a string track ID with a valid D-Bus object path, an unsigned 64-bit duration, signed microsecond position, a rate of 1 and seeking support. Position advanced from 54.951 to 55.951 seconds. The artwork URI matched the HTTPS i.scdn.co image format. The former metadata reader discarded the duration, track ID and remote cover.

**Build and simulated checks** — Rust 1.90.0 formatting, locked offline all-target checks, strict Clippy, release build and configuration validation passed. 184 ordinary tests passed with 15 ignored. Four private MPRIS checks and the private notification protocol passed. The Spotify fixture used a local JPEG in place of the network response and verified the decoded notification pixels, artist, title, SetPosition and suppression of duplicate notices on pause/resume. The first attempt received a second seek update before pause. The corrected test waited for the playback status and passed. Four offscreen GLES checks passed on AMD Radeon RX 9070 XT.

**Live desktop** — The read-only media panel test used the real Spotify session and verified a cover texture, duration, elapsed time and seek control with surfaceless GLES. The original test expected a single slider and failed with Spotify's additional volume slider. Checking for the seek action specifically passed. During the rebuild Dunst acquired the notification name. Stopped that instance and used the repository restart helper. Confirmed the Rust daemon owned the name, a notification layer appeared on DP-2 and each of DP-1 and DP-2 had one bar. Live notification pixels, interactive seeking, elapsed animation and editor appearance remain unverified.

## File manager validation checkpoint 14 · 23 December 2026

Integrated private bind-mounted file aliases for the pinned single-file rsync worker, with exclusive destination reservation, read-only source alias and capability-dropped in-place transfer. W06/W07 corrective bound-write and ENOSPC tests passed, both original and foreign files preserved. 71/71 quick and 71/71 history audit, 71 checker controls, 13 confirmed I/O schedules and 130 repeat recoveries passed. Strict Clippy and locked offline build passed. Weekly session paused with G0/G1, isolation review, AR16 rerun and physical/large-file qualification open. Evidence and resume instructions in `file-manager/TEST-LEDGER.md`.


## File manager validation checkpoint 13 · 23 December 2026

Registered W07, actual pinned rsync temporary-name unlink after confirmed write ENOSPC. The worker deleted an independently substituted foreign file while its original temporary inode remained aside. Reproduced three times, with two subsequent unchanged RecoveryRequired replays in the final run. W06 also remains failing; ordinary E01 passed. All 71 checker controls passed. Locked build and strict C interposer compile passed. Full 71-case suite not rerun. Worker namespace authority remains a critical G0/G1 blocker. Evidence in `file-manager/TEST-LEDGER.md`.


## File manager validation checkpoint 12 · 23 December 2026

Registered W06, a deterministic test of pinned rsync internal rename under stage interference. The actual rename replaced an independently injected foreign file, and the coordinator subsequently reported Copied. Confirmed three times. Full 70-case quick suite stopped after 59 passes and one W06 failure; history audit not run. Strict Clippy and locked build passed. Worker namespace authority remains a critical G0/G1 blocker. Evidence in `file-manager/TEST-LEDGER.md`.


## File manager validation checkpoint 11 · 23 December 2026

W04/05 reproduced and corrected foreign staging-file loss at the registered-worker pre-release boundary. Require an empty identity-verified stage before gate release and durable verified-object stamps before unlinking staged files. Unverified partial and complete residue now stays with RecoveryRequired (K08/K08b/K09/K10). Final 69/69 quick and history audit passed, 71 checker controls, 12 confirmed I/O schedules and 126 repeat recoveries. Separate AR16 passed again. Strict Clippy, locked offline build and formatting check passed. Worker-internal namespace authority and G0/G1 remain open. Evidence in `file-manager/TEST-LEDGER.md`.


## File manager validation checkpoint 10 · 23 December 2026

Fixed loss of the pre-publication cancellation disposition during interrupted cleanup (AR12/13). Added durable disposition checks and refusal of unfinished legacy intents with unknown disposition. AR16 passed separately on two distinct private tmpfs volumes switched at the same path, including reused mount IDs, two recovery refusals and both-volume read-back. All 67 quick cases and history audits passed, with 71 checker controls, 12 confirmed I/O schedules and 122 repeat recoveries. Locked offline build and strict Clippy passed. All AR01–16 have preliminary local evidence; G0/G1, physical-drive and broader ownership qualification remain open. Evidence in `file-manager/TEST-LEDGER.md`.


## File manager validation checkpoint 9 · 23 December 2026

Registered AR14 destination inode replacement before durable acknowledgement and AR15 duplicate copy request after lost result. AR14 passed. AR15 initially refused valid retry, then passed after routing matching finalized copy requests through existing receipt recovery. Changed requests were refused. The final 65/65 quick and 65/65 history audit passed with 67 checker controls, 12 confirmed I/O schedules and 118 repeat recoveries. Strict Clippy and offline locked build passed. AR12/13, AR16 and further gate requirements stay open. Evidence in `file-manager/TEST-LEDGER.md`.


## Mandatory file-manager preview security · 23 December 2026

Recorded the user-approved passive-preview rule in AGENTS.md, the file-manager design, risk assessment and G10 validation plan. Require default-deny format qualification, literal text, isolated passive decoders, bounded resources, no content execution or external handlers, and safe refusal on failure. This is a documentation and release-gate change. Preview implementation and security testing remain pending. No build or runtime tests performed.

## File manager validation checkpoint 8 · 22 December 2026

Added cleanup inventory and identity revalidation, and registered AR09/10 interference cases. Both passed at the specified barrier, with 63/63 quick and history audit cases, 67 checker controls, 12 confirmed I/O schedules and 114 repeat recoveries. Strict Clippy and offline build passed. AR12–16 and remaining ownership and qualification requirements stay open. Evidence in `file-manager/TEST-LEDGER.md`.

## File manager validation checkpoint 7 · 22 December 2026

Separated historical copy receipts from timestamped current destination observations. AR04/05 and AR07/08 passed, along with 61 quick cases and history audits, 67 checker controls and 110 repeat recoveries. Locked offline build and strict Clippy passed. AR09/10 and AR12–16 and further gate requirements remain open. Evidence in `file-manager/TEST-LEDGER.md`.

## File manager validation checkpoint 6 · 22 December 2026

User independently passed five checkpoint-5 batches. Implemented and verified AR01/02/03/11 preservation variants, including source recheck and pre-transfer foreign stage refusal, plus published destination revalidation before durable acknowledgement. Strict Clippy and offline build passed, as did 57 quick and history audit cases, 67 checker controls and 102 repeat recoveries. Remaining worker ownership and AR cases stay open. Evidence in `file-manager/TEST-LEDGER.md`.

## File manager G0 checkpoint 5 · 22 December 2026

Enforced copy-journal semantic history, request and identity bindings in the Rust reader. AR06 and W03 passed local regressions. Added the independent local qualification batch helper. Corrected strict Clippy finding and reran 53/53 quick cases and history audits, 67 checker controls and 94 repeat recoveries. See `file-manager/TEST-LEDGER.md`. G0/G1 remain open.

## File manager G0 checkpoint 4 · 22 December 2026

Added journal pending-record sync EIO, coordinator staged-file sync EIO and actual short worker write qualification (E08–10). Local 52/52 preliminary regression and history audit cases passed, 67 checker controls, ten confirmed I/O schedules and 92 repeat recoveries. G0 remains open. Evidence in `file-manager/TEST-LEDGER.md`.

## File manager G0 checkpoint 3 · 22 December 2026

Added independent journal-history controls and audit, detected and corrected repeated durable transitions on recovery (K16–18), confirmed direct owned-group interruption for K08, and registered separate committed-record truncation J04. The 49-case preliminary suite and history audit passed with 60 checker controls and 86 repeat recoveries. G0 remains open; runtime semantic history enforcement and outstanding AR/adapter cases remain required. Evidence in `file-manager/TEST-LEDGER.md`.

## File manager G0 checkpoint 2 · 22 December 2026

Extended exact evidence matching to E01–04 worker and coordinator I/O faults, and reject unexpected injection markers during clean invocations. Local 48/48 preliminary quick cases and 44 checker controls passed, with confirmed actual faults for E01–07. Live wrong-operation/errno negative control returned INVALID. G0 remains open. Run evidence in `file-manager/TEST-LEDGER.md`.

## File manager G0 checkpoint 1 · 22 December 2026

Started repository-local G0 qualification. Reproduced the invalid legacy E05 fault, corrected journal write injection and strict evidence matching for E05–07, and moved K18 to its intended pre-sync boundary. Offline locked build and all 48 preliminary quick regressions passed; 30 checker controls and two live invalid-fault negative controls produced the expected results. G0 remains open. See `file-manager/TEST-LEDGER.md` for run IDs and hashes.

## Yazi research follow-up · 22 December 2026

Three additional selected public patches inspected. Eight finding groups across eight patches, including cancellation, rename planning and link metadata. No tests executed.

## COSMIC Files research follow-up · 22 December 2026

Five additional public patches inspected, ten finding groups across thirteen selected patches. Added Trash and provider lifecycle requirements. No tests executed.

## Upstream research index · 22 December 2026

All 18 pinned repositories have initial selected-patch checkpoints. Verified 247 unique finding IDs and cataloged them in `file-manager/upstream-defects/FINDING-INDEX.md`. Broader review and executable fixture qualification remain open. No tests executed.

## Ark initial review · 22 December 2026

Recorded 5 defensive findings across 6 selected pinned public patches. No local tests or implementation changes. Continue cross-component consolidation.

## Solid initial review · 22 December 2026

Recorded 5 defensive findings across 6 selected pinned public patches. No local tests or implementation changes. Continue Ark.

## Yazi initial review · 22 December 2026

Recorded 5 defensive findings across 5 selected pinned public patches. No local tests or implementation changes. Continue Solid.

## COSMIC Files initial review · 22 December 2026

Recorded 7 defensive findings across 8 selected pinned public patches. No local tests or implementation changes. Continue Yazi.

## libfm-qt initial review · 22 December 2026

Inspected eight pinned libfm-qt patches, including the dependent mount-interaction fix. Recorded eight defensive requirements for fallback and conflict authority, removal scope, clipboard, job lifetime, hidden-cache reconciliation and service responsiveness. No tests executed.

## PCManFM-Qt initial review · 22 December 2026

Inspected six pinned public application patches, forming five pending fixture families for mount/view lifetime, rename state, transient selection, dependency-pair interactions and drop hit routing. Qt remains a reference only; no tests executed.

## libarchive research follow-up · 22 December 2026

Inspected eight additional published libarchive patches/test sources, including both independent-audit candidates. Nine findings across 12 patches, covering incomplete archives, final close, omitted entries, actual stream outcome and sparse metadata. No tests executed or dependency changes.

## UDisks2 research follow-up · 22 December 2026

Inspected eleven additional pinned UDisks patches, bringing the total to ten findings across 15 selected patches. Added device-identity, mount completion, busy cleanup, cache persistence and discovery/accounting requirements. No device actions, tests or builds.

## libfm research follow-up · 22 December 2026

Inspected eight additional pinned libfm patches, adding six finding groups for restore paths, recursive error propagation, Trash capabilities, cancellation, model updates and explicit deletion policy. Twelve findings across 14 selected patches. No tests executed.

## Caja research follow-up · 22 December 2026

Inspected ten additional pinned Caja patches, bringing the total to ten findings across 14 patches. Recorded shared creation errors, removable-mount reconciliation, fallback name scope, queue/zero-rate estimates, self-move and original Trash metadata requirements. No tests executed.

## Nemo research follow-up · 22 December 2026

Inspected all nine named Nemo candidates, adding seven mechanism groups for fallback decisions, Trash restore names, mount identity, filename conversion, missing Wayland handler, capacity and conflict metadata. Twelve findings recorded across 15 selected patches. No local tests.

## Thunar research follow-up · 22 December 2026

Inspected 11 Thunar patches (one previously cited) at its pinned history; 13 findings across 16 distinct inspected patches. New requirements cover independent digest failure, precise per-item transfer/removal diagnostics, optional undo versus required journals, nonempty Trash restore, status snapshot cancellation, stage ownership/replacement and contradictory metadata outcomes. No tests executed.

## Nautilus research checkpoints · 22 December 2026

Restored all 18 pinned upstream histories and verified their 144,483-commit inventory. Inspected 17 additional Nautilus patches, including all named handoff and audit candidates and relevant follow-ups, for 21 total findings across 27 patches. Added defensive requirements for naming, permission preservation, busy unmount, archive failure and worker lifetime, fallback authorization, clipboard and selection. No local tests.

## GVfs audit follow-up · 22 December 2026

Reviewed three recorded follow-up patches at the pinned GVfs revision. UP-GVFS022–24 cover omitted output close, signed write failure accounting and the watcher-thread change preceding a subscriber race. All 24 findings now map to existing or pending coverage; no tests executed.

## File-manager research continuation · 22 December 2026

Consolidated all 28 GLib/GIO findings from 39 previously reviewed patches into shared gate and regression families. Restored the pinned public GVfs history on the home PC (6,834 reachable commits), inspected 21 additional ancestor patches from the named handoff queue and related job/refusal candidates, and consolidated all 21 GVfs findings. New findings cover Trash policy/metadata/count reconciliation, subscription and cancellation lifecycle, incomplete replies, stale queued requests, backup fallback, complete byte accounting and mount identity. No local tests or upstream builds executed. The [handoff](file-manager/upstream-defects/README.md) now resumes with Nautilus, and [master validation](file-manager/MASTER-VALIDATION.md) retains G0/G1 blockers.

## File-manager bulk tree workload completion · 22 December 2026

The experimental home tree candidate passed 12/12 seeded trees (483,000 source files, 14,324,872,938 logical payload bytes) in 7,362.736 s, with 28,649,746,248 independently terminal-verified bytes and a complete same-mount rehash of the same byte count. No unexpected failures or remaining workers reported. SSD wear 4%, media errors 0, error-log counter unchanged, ext4 errors 0. Post-remount tree rehash remains pending. The work master review was synchronized with the home source and evidence. Both locked offline all-target Cargo checks (shell and standalone backend) passed after synchronization; no live rebuild or new endurance run was performed. Existing G0/G1 recovery and verification blockers, G2/G3 and automatic tree recovery remain open; the experiment stays isolated. See [test ledger](file-manager/TEST-LEDGER.md#round-3-completion-and-master-plan-reconciliation--22-december-2026).

## File-manager copy-v1 endurance completion · 22 December 2026

The authorized 970 EVO eight-hour retain-all workload returned PASS after 28,881.489 s including final batch rehash. All 22,747 copies passed, with 26,147,370,837 logical bytes attempted, 52,295,446,831 terminal bytes independently verified and 104,557,444,849 batch-rehashed bytes. No residual transfer worker or nonzero coordinator exit was reported. The SSD SMART snapshot remained at 4% wear, 100% spare, zero media errors and unchanged lifetime error-log count; ext4 error count was zero. Clean unmount and remount succeeded, and all retained cases passed independent 52,295,446,831-byte post-remount read-back with changed mount identity. All five tree quick cases passed on the drive. The subsequent bulk run started at this checkpoint; its completed result is recorded above. [Test ledger](file-manager/TEST-LEDGER.md#round-2-completion-and-remount--22-december-2026).

## Preliminary file-manager tree qualification · 22 December 2026

The isolated new-name tree engine passed strict Clippy, locked release compilation, all 48 existing single-file regressions, five local tree quick cases and a 1,000-file local synthetic tree with independent terminal and retained-corpus verification. The initial fixture-mode failure was corrected and retained in the ledger. The tree path uses the gated rsync worker, checksummed journal, complete manifest, stage sync and atomic no-replace directory publication. Automatic tree recovery and broader file/metadata profiles remain pending. The user-authorized copy-v1 clean-remount read-back and drive tree quick qualification passed; the subsequent 483,000-file drive workload started, with the completed result recorded above. [Test ledger](file-manager/TEST-LEDGER.md#round-3-preparation--22-december-2026).

## File-manager drive-health tracking · 21 December 2026

Recorded the first 970 EVO SMART snapshot during the active overnight run through UDisks, with 4% used, 100% available spare, zero media errors, zero critical warning flags and zero ext4 errors. The existing 21,078 lifetime NVMe error-log entries are recorded for future delta comparison. Direct smartctl access required privileges and was unavailable. The [test ledger](file-manager/TEST-LEDGER.md#970-evo-hardware-health-baseline--21-december-2026) records exact counters, snapshot timing and collection commands. Future physical-drive rounds include before/after health checks, remount and failure correlation.

## Standalone file-manager testing rounds · 21 December 2026

The user prioritized reliable transfers of thousands of files and comprehensive test records. The [validation plan](file-manager/BACKEND-VALIDATION.md#development-and-endurance-sequence) now sets progressive bulk-copy, metadata/conflict, move, recovery, extended endurance and GUI acceptance rounds, with proposed synthetic trees up to 100,000 files. [TEST-LEDGER.md](file-manager/TEST-LEDGER.md) indexes prior evidence and the active eight-hour 970 EVO run `20261221-220909-993c46e8`. Initial qualification passed; overall result and clean-remount read-back remain pending. No new backend change or completed endurance result.

## Standalone file-manager home-PC quick qualification · 21 December 2026

The user designated the empty Samsung SSD 970 EVO 1 TB for synthetic file-manager testing. On the AMD Ryzen 7 7800X3D home PC (kernel 7.3.8-arch1-1), the locked offline release build and strict Clippy passed. Installed rsync 3.5.2-g41bbd895 matched the pinned executable SHA-256 and all shared-library dependencies resolved. The independent verifier passed its 16 sabotage cases, clean controls, expected-failure control, two additional journal-oracle sabotage checks and capability-probe sabotage. All 48 deterministic copy-v1 cases passed on both repository-local ext4 and the designated ext4 drive, with 1,760 terminal bytes independently checked per suite, including guards. Both filesystems passed absent-name and occupied-name no-replace and directory-sync capability probes. The 970 EVO run retained 1.3 MiB of fixtures. No unexpected failure or remaining transfer process was observed. Overnight endurance and clean-remount read-back remain pending. See [home test evidence](file-manager/HOME-TEST-RUNBOOK.md#home-pc-quick-qualification--21-december-2026).

## Copy-v1 review · 22 December 2026

Added a deferred public CLI design proposal for verified operations and structured results. Original backend and GUI qualification retain priority. No implementation or tests.

Recorded user-directed Codex technical readiness authority and future GUI capability-dispatch requirements. Isolated native GUI development may overlap later backend testing. G0/G1 remain open; no implementation or tests in this documentation change.

Updated upstream research progress, source inventory and session handoff after GIO checkpoint 6. GIO consolidation and deeper GVfs review remain pending. No additional tests.

Reviewed six GLib/GIO Trash and local error-handling changes. UP-GIO025–28 cover later removal feasibility, restore metadata ordering, containing-mount routing and failed replacement staging. No local tests.

Reviewed seven GLib/GIO monitor changes and retrieved event/monitor-selection source. UP-GIO020–24 cover overflow visibility, unpaired rename notifications, monitor teardown, idle dispatch and remote polling fallback. No local monitor tests.

Reviewed six GLib/GIO cancellation and asynchronous stream changes. UP-GIO016–19 cover bounded copy calls, both stream-close completions, cancellation state and callback lifetime. No local tests.

Continued GLib/GIO review with six historical durability patches and retrieved source inspection. UP-GIO013–15 cover synchronization policy, reverted filesystem shortcuts and directory-sync error reporting. No local durability tests.

Resumed GLib/GIO review with six additional patches and current source inspection. UP-GIO009–12 cover asynchronous close/completion, descriptor cleanup, whole-file length conversion and truncation. The retrieved async replacement close result concern is static, with no observed local runtime failure or test execution.

Consolidated 38 KIO/Dolphin findings into 13 shared gate-mapped mechanism families, checked that every finding ID is represented, and recorded current copy-v1 priorities and future application integration. No tests executed.

Continued Dolphin review with six preview, queue and selection patches. UP-DOL015–18 address preview lifetime, deduplicated scheduling, cached count invalidation and pending selection reconciliation. No local tests.

Continued Dolphin review with six background-job and test-reliability changes. UP-DOL010–14 cover scan ownership, working-directory independence, count/size completeness, event refresh and isolated asynchronous observation. No local tests.

Continued Dolphin review with six additional historical patches. UP-DOL006–09 cover clipboard validity, actual paste/drop outputs, pane activation and repeated inline rename. No local tests.

Started Dolphin application history review (9,705 reachable commits at recorded HEAD), examining six selected patches. UP-DOL001–05 cover clipboard latency, model refresh, view/selection binding, information job lifetime and repeat Empty Trash activation. No local tests.

Reviewed six additional KIO changes and revisited batch progress worker portions. UP-KIO017–20 cover batch execution ordering, mount lookup latency, filesystem replacement policy and fault-observation timing. No local tests.

Reviewed four additional KIO batch coordinator changes and selected tests. UP-KIO013–16 cover fallback, partial completion, cancellation, empty-file progress and batch replacement contracts. Full worker implementation review pending. No local tests.

Resumed KIO deeper review. Examined five additional patches with selected regression additions; UP-KIO008–12 cover name conversion, apply-all decisions, listing-root cache, skip scope and case-only rename. No local tests.

Completed the ten-topic initial rsync review sequence with a 35-finding gate index and eight current qualification mechanism families. Verified all finding IDs are represented. Existing and proposed fixture coverage remains distinct; no local tests executed.

Completed initial upstream regression source review (item 9), enumerating 376 pinned test paths and inspecting six selected scripts. UP-RS035 records applicability and local oracle requirements. No test execution.

Completed initial mount identity review (item 8). Inspected three historical rsync patches, pinned source/manual and local identity/readback code. UP-RS033–34 cover filesystem versus mount boundaries and recovery evidence across remount. No local tests.

Completed initial directory lifecycle review (item 7). Examined three rsync changes, including selected backup patch portions, and added UP-RS031–32 for deletion queue/accounting and directory backup preservation. No local tests.

Completed initial permission and metadata review (item 6). Inspected four historical rsync patches and current metadata verifier, adding UP-RS027–30 for timestamp precision, attribute preservation and destination group inheritance. No local tests.

Completed initial temporary-file cleanup review (item 5). Reviewed three pinned-history patches; UP-RS024–26 cover partial retry classification, original error provenance and partial-storage failure. Existing AR and worker cleanup requirements remain pending. No local tests.

Completed initial symlink and recursive traversal review (item 4). Three patches are included in the pinned rsync history; UP-RS021–23 cover invalid link values, empty-directory hierarchy scheduling and link timestamp policy. No local tests.

Completed initial destination containment review (item 3), examining two historical rsync patches included in the pin. UP-RS019–20 cover failed final placement and occupied unreadable destinations. No local tests.

Completed initial source validation review (item 2), inspecting three historical rsync patches. UP-RS018 consolidates source mutation coverage and defines source-selection identity and later move-removal requirements. No local tests.

Recorded the ten-item rsync review sequence and completed initial descriptor lifetime review, including two historical descriptor leak patches present in the pin. UP-RS017 proposes resource-limit and failure accounting cases. No tests executed.

Reviewed five additional rsync patches, pinned source paths and three upstream symlink regression sources. Added UP-RS012–16 and identified source-level worker temporary-name cleanup/placement and FIFO substitution concerns. Master G1 checklist now requires worker-boundary qualification. See [checkpoint 3](file-manager/upstream-defects/RSYNC.md#checkpoint-3--pinned-worker-io-and-namespace-authority). No runtime tests or changes.

Retrieved seven additional public histories (Dolphin, PCManFM-Qt, libfm-qt, COSMIC Files, Yazi, Solid and Ark). Verified all 18 clones are non-shallow and record blob:none filters, with 144,483 reachable commits in total. See the [source inventory](file-manager/upstream-defects/INVENTORY.md). New histories await review. No local tests or runtime changes.

Resumed rsync source review, listing 39 post-pin commits across seven core transfer source paths and examining selected portions of ten pre-pin/post-pin changes. Added UP-RS005–11, including worker-internal cleanup ownership, required metadata, cancellation timing, hardlink failures and quota admission. [Checkpoint 2](file-manager/upstream-defects/RSYNC.md#checkpoint-2--deeper-transfer-review). No local qualification tests.

Independently audited the initial upstream collection. All 62 original commit references and eleven HEAD/count records matched local histories. Reviewed additional rsync and Nemo patches, corrected a move gate assignment, and recorded outstanding source and issue coverage in [the audit](file-manager/upstream-defects/AUDIT.md). No local qualification tests.

Retrieved libarchive history (9,014 commits reachable from retrieved HEAD) and examined four patches. Recorded proposed G8 cases for secure extraction options and error propagation, conflicting link metadata, entry-count overflow and sparse extraction. No dependency is currently implied. See [libarchive checkpoint](file-manager/upstream-defects/LIBARCHIVE.md). No local tests or implementation changes.

Retrieved UDisks2 history (4,437 commits reachable from retrieved HEAD) and examined four patches. Recorded mount-point reservation and failure cleanup, cancellation-result and private-mount security review prompts. Formatting is explicitly out of product scope. See [UDisks2 checkpoint](file-manager/upstream-defects/UDISKS2.md). No local tests or implementation changes.

Retrieved libfm history (3,273 commits reachable from retrieved HEAD) and examined six patches. Recorded six proposed regression families for partial cross-device source deletion, failed cut/paste, active-file cancellation, progress accounting, Trash drag/drop and uncertain filesystem identity. See [PCManFM/libfm checkpoint](file-manager/upstream-defects/LIBFM.md). No local tests or implementation changes.

Retrieved Caja history (1,843 commits reachable from retrieved HEAD) and examined four changes. Recorded Trash restore name and encoding cases, shared eject failure behavior and a deferred undo finding. See [Caja checkpoint](file-manager/upstream-defects/CAJA.md). No local tests or implementation changes.

Retrieved Nemo history (2,700 commits reachable from retrieved HEAD) and examined five patches grouped into four proposed fixture families, including conflict-dialog readiness and removable-device eject/progress state. See [Nemo checkpoint](file-manager/upstream-defects/NEMO.md). No local tests or runtime changes.

Retrieved Thunar history (13,388 commits reachable from retrieved HEAD) and examined six patches grouped into five proposed fixture families. Documented its byte comparison and direct-I/O verification approach and relevant limits, with local evaluation pending. See [Thunar checkpoint](file-manager/upstream-defects/THUNAR.md).

Retrieved Nautilus history (27,804 commits reachable from retrieved HEAD) and examined ten patches grouped into nine proposed fixture families. Includes a cancellation fix/revert pair and unsafe Trash traversal fix. See [Nautilus checkpoint](file-manager/upstream-defects/NAUTILUS.md). No local tests or implementation changes.

Retrieved GVfs history (6,834 commits reachable from retrieved HEAD) and examined six fixes involving mount registration, Trash restore, safe-eject notifications, callback lifetime and journal corruption. See [GVfs checkpoint](file-manager/upstream-defects/GVFS.md) for proposed gate-specific fixtures. No local tests or runtime changes.

Retrieved GLib history (33,905 commits reachable from retrieved HEAD) and examined eight fixes, recording seven applicable proposed regression families and one Windows-specific exclusion. Includes a recent replacement data-loss fix and shared inotify watch cancellation. See [GLib/GIO checkpoint](file-manager/upstream-defects/GLIB-GIO.md). No runtime-version or local regression result established.

Retrieved KIO history (9,159 commits reachable from retrieved HEAD) and examined seven changes involving removable-drive error/cancellation flushing, directory-relative copy, no-replace rename, partial deletion notifications, merge batching, progress accounting and cancellation cleanup. Recorded UP-KIO001–07 as proposed coverage refinements with two resume checkpoints. No local regression run or dependency change.

Documented the [maintenance plan](file-manager/MAINTENANCE.md) covering periodic upstream review, controlled dependency qualification, recovery compatibility, diagnostics and shell maintenance. Planning update only.

Upstream research checkpoint 1 retrieved rsync history (8,157 commits reachable from retrieved HEAD) and examined two upstream patches. UP-RS001 and UP-RS002 identify proposed refinements to mixed transfer-error and source-change scenarios. No new backend tests or dependency changes. See [rsync checkpoint](file-manager/upstream-defects/RSYNC.md).

Document the user-requested incremental folder copy feature, including missing-only copy, verified comparison, changed-file conflict decisions and a separately gated mirror proposal. Added 14 proposed regression families IC01–14. Implementation and test results remain pending.

Planned a historical upstream defect survey covering file managers and dependencies, with source checkpoints, mechanism-based deduplication, gate mapping, executable regression requirements and continuing maintenance review. Collection and fixture expansion remain pending. See [historical defect review](file-manager/UPSTREAM-RESEARCH.md#historical-defect-review).

Documented public upstream testing practices and a proposed extended home-PC qualification schedule. See [upstream testing practices](file-manager/UPSTREAM-RESEARCH.md#public-upstream-testing-practices) and [endurance schedule](file-manager/BACKEND-VALIDATION.md#extended-qualification-schedule). Source survey and planning evidence only.

**Qualification still open.** The [G1 checklist](file-manager/MASTER-VALIDATION.md#g1-exit-checklist) now requires executable AR01–16 cases and confirmation on both machines. AR09–16 are proposals. The new runner outcomes and cleanup rules are requirements awaiting implementation. No additional tests ran for this documentation update.

The [master plan](file-manager/MASTER-VALIDATION.md) records AR01–08 and maps 272 review scenarios. Five additional synthetic laptop probes used the same release engine and fixture layout described below. Each included two recovery attempts. At `after_cleanup_intent_before_rmdir`, deleting dst/f or moving it aside and installing an identical copy under a different inode left a historical Copied result (AR04–05). At `after_sync_and_publish_intent_before_rename`, killing the coordinator and appending a checksummed sequence 7 derived from the prior record with state Finalized, verdict Copied and reason removed produced Copied twice with no destination and intact staging (AR06). This deliberately invalid transition needs rejection. Continuing with a rival destination and missing source preserved both the rival and staged original under RecoveryRequired (AR07). An unchanged control copied and replayed successfully (AR08).

**Small local endurance check.** The existing runner rejected a one-byte live budget with zero attempts. With `soak --operations 32 --max-file-bytes 4096 --interval 0 --retain-all`, 32 copies passed in 4.266 seconds including harness work. Logical payload was 81,940 bytes. Sources, destinations and guards totaled 164,872 bytes. The 329,744 bytes of batch rehashing count that inventory twice at boundary and final verification. Separate readback passed all 32 and 164,872 bytes on the same mount. This measures a local harness run. No remount, power interruption or home-PC result was verified here.

**Open findings from synthetic laptop tests.** At checkout `7f300d3`, used the existing release engine (SHA-256 `6eeed1f1a2fb8a66da7be0e472942fee0c9edbf04e9bf6c3c4047c59eb25c2ce`) directly with fresh repository-local fixtures from `make_fixture`, source bytes `new\n`, absent destination and both guards. Each row used one run of `copy JOURNAL BARRIER`. The test driver waited for the named barrier, applied the indicated change, then sent the indicated response. All guards survived. These four probes are additional to the 48 registered cases.

| Barrier | External action and response | Observed terminal journal and inventory | Proposed regression expectation |
|---|---|---|---|
| `after_sync_and_publish_intent_before_rename` | Confirm staged bytes, remove src/f, send cancel | Finalized CancelledBeforeCommit. Source, destination and stage all absent | RecoveryRequired with SourceMissing. Preserve verified stage and journal across repeated recovery |
| `after_stage_identity_record_before_spawn` | Create an unrelated regular file named `.f.unrelated` inside the stage, send cancel | Finalized CancelledBeforeCommit. Cleanup removed the unrelated file and stage. Source intact | RecoveryRequired. Preserve unknown entries and inspect the entire inventory before cleanup |
| `after_published_record_before_parent_sync` | Write `bad\n` in place to dst/f, send continue | Finalized Copied. Source intact. Independent destination check detected SHA-256 and mtime mismatches | Detect interference before durable commit, retain both files and report RecoveryRequired |
| Same publication barrier | Send continue with no edit | Finalized Copied. Both files contained `new\n` and the destination check matched | Clean control |

**Prior evidence correction.** E05 and E07 declare journal write ENOSPC. Retained laptop markers show errno 5 (EIO) at pending-record fsync for sequences 1 and 8. E06 also exercises fsync in place of the declared write. Require the exact operation, record and errno in separate write and sync tests. Requalify these boundaries before extending copy-v1. This review used the existing laptop binary and local fixtures only. Home endurance results require separate review.

## Shell robustness review and overnight laptop memory · 22 December 2026

Addressed the external review of the Rev 0.2-dev16 shell. The playback-helper parent-death test accepts the PID marker in serial libtest output. SQLite state and explicit bookmark reads share a 30-second process deadline with GNU timeout and a two-second termination grace period. Streaming large SQL input now drains both output pipes concurrently. Launch failures identify the missing helper. Music import reports unavailable ffprobe/timeout in its status and terminal, and a failed live bar utility sends a desktop notification from its existing worker. Tray item lookup uses the resolved entry without a second unchecked lookup. The wallpaper helper's existing on-demand 20 ms completion checks remain acceptable to the user and produce no idle daemon queries. Synchronous playback save transactions retain their existing ordering and rollback behavior. Moving them to a persistence worker remains open.

**Compile and synthetic checks** — Pinned Rust 1.90.0, locked offline all-target check, formatting and strict Clippy passed. The release suite passed all 183 ordinary tests with `RUST_TEST_THREADS=1` (14 ignored). A new SQLite helper regression verified concurrent input/output of 128 KiB, a short execution timeout and a missing executable with a named error. The private D-Bus notification protocol verified the existing timer notification and the new utility error notification, including app name, summary and body.

**Live laptop observation before rebuilding** — System uptime was approximately 24 hours 5 minutes. The notification daemon (PID 14814) had run for 23 hours 43 minutes 37 seconds with 33,640 KiB RSS and 16,795 KiB PSS. The bar (PID 48784) had run for 21 hours 53 minutes 59 seconds with 30,484 KiB RSS and 13,291 KiB PSS. The existing external awww daemon had 2,636 KiB RSS and 246 KiB PSS. This was one read-only `/proc` snapshot, with no resident Shell Lab music process observed. No historical memory trajectory or leak rate was inferred. The approved Rev 0.1 GUI checklist remains the signed-off baseline.

**Deployment** — Stopped both resident shell processes before the locked offline release build. Configuration validation passed. The repository restart helper launched the new bar (PID 138416) and notification daemon (PID 138425). Both processes resolved to the new release executable, Hyprland listed their layer surfaces and the logs confirmed Intel UHD/OpenGL ES 3.2 rendering, StatusNotifier ownership and notification service registration. Interactive utility failure feedback was verified on the private bus only. Long-run memory observation of this new build remains open.

## Standalone file-manager implementation review · 21 December 2026

Addressed the user's independent review of copy-v1. Journal state reasons and terminal verdicts are checked exactly, including interrupted states and recovery. Expected inventories come from the declared JSON fixture for pre-operation, interrupted and terminal verification, rather than hand-coded case-specific post-states. Removed unchecked staged-file lookup, added boot-scoped worker identity and refusal of unvalidated cross-boot recovery, and documented the rsync temporary-name cleanup assumption. Added journal reason/verdict sabotage and foreign-boot worker refusal checks. Locked offline release build and strict Clippy passed. All 48 laptop quick cases passed after the changes, plus a 64-copy retain-all run and separate read-back. No actual remount or home-drive run performed.

## Standalone file-manager copy milestone · 21 December 2026

Built the independent verifier and standalone copy-only Rust backend with existing locked dependencies. The test runner provides deterministic case selection, seed-based replay, bounded drive soak, per-case content/metadata checks, checksummed operation journals, process-group ownership, read-back and structured logs. Rust 1.90.0 locked offline build and strict Clippy passed. Laptop repository-local quick tests passed all 48 oracle case IDs, 16 verifier sabotage cases with clean controls, one expected-failure control and a separate false-capability-claim test. Cases included worker/coordinator and nested supervisor death, interrupted recovery, competing coordinators, concurrent source changes, no-replace conflicts and injected write/rename/file/directory/journal failures. Seven principal seeded runs passed (978 copies, 797,549,155 payload bytes), including inputs up to 64 MiB in the final run. Each retained batch was independently rehashed. Retain-all read-back and seed-recipe replay passed locally. These are synthetic local filesystem and process-fault observations on Intel laptop Btrfs with rsync 3.5.2, not desktop GUI or physical-media durability verification. Home drive identity, actual remount, prolonged endurance, other filesystem profiles, production UI, overwrite, moves and destructive features remain open. See [runbook](file-manager/HOME-TEST-RUNBOOK.md) and [validation plan](file-manager/BACKEND-VALIDATION.md). No packages were installed or resident shell processes changed.

## Media playback vertical alignment · 21 December 2026

The user observed that the Material play and pause icons were vertically high relative to the title. At the laptop’s scale-1 resolution, the captured play glyph’s weighted visible-pixel center was y=23.91 versus y=25.99 for the title, and the paused screenshot showed y=24.00 versus y=26.07. The bar now lowers the status glyph by two logical pixels at an 18-pixel media font size, scaling the offset with the font size. The title offset, measured horizontal separation and menu hit regions are preserved. The scene regression verifies the independent two-pixel offset for both playback states. Rust 1.90.0 formatting, locked offline all-target check, strict Clippy, all 182 ordinary tests (14 ignored), release build and configuration validation passed. The bar was stopped and restarted while the resident music player stayed running. The new live paused capture measured a weighted glyph center of y=25.50 versus y=25.99 for the unchanged title, within half a pixel. The playing state shares the tested vertical correction; interactive play-state visual confirmation remains open.

## Media playback icon refinement · 21 December 2026

After visual review of the first playback glyphs, the user chose the Material play (U+F040A) and rectangular pause (U+F03E4) pair from the comparison sample. The bar uses the proportional Nerd Font at 115% of the media size with two measured spaces between the song title and status slot. The measured gap shrinks when a constrained fixed width would otherwise consume the glyph slot. The updated scene regression checks the requested gap, both glyphs, unchanged title font and stable slot/hit geometry. Rust 1.90.0 formatting, locked offline all-target check, strict Clippy, all 182 ordinary tests (14 ignored), release build and configuration validation passed. The bar was stopped before rebuilding and restarted with its repository helper. A live Intel Hyprland capture while Shell Lab Music was playing showed the Material play glyph separated from the title by the new gap. The paused-state paint regression passed; interactive pause visual review remains open.

## MPRIS bar playback glyphs · 21 December 2026

The user requested a clearer pause indicator beside the live song metadata. The bar now measures and paints the Font Awesome play (U+F04B) and pause (U+F04C) glyphs using JetBrainsMono Nerd Font Propo at 90% of the media text size. Both states reserve the larger glyph width plus the existing spacing. The media label keeps its configured font and title clipping behavior. A scene regression checks both glyphs, their font and size, unchanged title font and the same hit bounds and status slot during a playback-state change. The initial regression run caught the status label using the title font during painting and a fractional-width title truncation. Both were corrected. Rust 1.90.0 formatting, locked offline all-target check, strict Clippy, all 182 ordinary tests (14 ignored), release build and configuration validation passed on the rerun. The live bar was stopped before rebuilding and restarted successfully on Intel Hyprland. No MPRIS player was registered at the live check, so visual confirmation of the current playback glyphs remains open.

## Calculator expression and result layout · 21 December 2026

The user requested a right-aligned result and a clearer record of the input. The calculator retains the entered expression, including operands while typing and the complete chain after equals. An accumulated sum or difference is grouped when followed by multiplication or division to reflect the existing left-to-right arithmetic. The top history is left aligned. The result uses a measured, width-fitting right-aligned label in the shared renderer. The keypad geometry and arithmetic operations are unchanged. Native calculator tests verify chained input, operator replacement, backspace, percent, error recovery and starting a new calculation. Rust 1.90.0 formatting, locked offline all-target check, strict Clippy, release build and configuration validation passed. All 182 ordinary tests and four separate surfaceless GLES rendering checks passed on Mesa Intel UHD. The new scene regression confirms the complete expression and the right-aligned result occupy separate rows with 20 keypad hit regions. The pixel readback confirms the right-aligned digit paints in the right half of its bounds. No calculator process was resident while rebuilding. Interactive review remains open.

## Calculator cancellation precision · 21 December 2026

The user requested correction of the continuous calculation 0.1 + 0.2 − 0.3 after the calculator showed 5.551115e-17. The model now normalizes addition and subtraction residuals within floating-point precision relative to the operand magnitude. The calculator retains its existing f64 representation and scientific-notation display. The tolerance is relative, so subtraction of two small distinct values and division producing small values remain meaningful. The existing calculator regression now covers the original sequence, positive and negative cancellation, tiny nonzero results and chained division and multiplication. Native standalone Rust calculator model tests passed. Rust 1.90.0 formatting, locked offline all-target check, strict Clippy, all 180 ordinary regression tests (14 ignored), release build and configuration validation passed. No calculator process was resident when rebuilding. The rebuilt standalone calculator is available on its next launch. Interactive compositor verification remains open.

## Charcoal custom theme · 21 December 2026

Added config/themes/charcoal.toml at the user’s request, using a near-black background, charcoal panel, neutral gray accents and bright foreground inspired by the calculator reference. The complete preset uses JetBrainsMono Nerd Font and subtle gray border endpoints. Source inspection confirms the editor enumerates valid TOML filenames from config/themes on each open, including custom files. It can preview and apply the preset without rebuilding. The current release binary validated an isolated copy with Charcoal active. The live working theme matched its original checksum. Visual review remains with the user.

## Utility glyph hover and bar menu dismissal · 21 December 2026

The user accepted the Bluetooth and volume glyphs, but reported that the Wi-Fi glyph was clipped when enlarged and bracketed. The installed regular Nerd Font reports a 14.4-pixel advance for the Wi-Fi symbol at 24 pixels with a visible width of 28 pixels. The proportional face measures 27.7 pixels for the same outline, so the utility font now uses JetBrainsMono Nerd Font Propo for both measurement and painting. The user also asked to preserve menus on pointer departure while dismissing on an outside click. Anchored clock, media, tray, and sound menus use temporary transparent input layers on the outputs; outside presses dismiss menus and release the layers. Bar presses preserve the menu being activated so clicking its module still toggles it, while other modules retain normal actions. The first desktop outside click is consumed.

**Verification** — Rust 1.90.0 formatting, locked offline all-target check, strict Clippy, release build and config validation passed. All 180 ordinary tests passed, including the outside-bar-click action routing regression (14 ignored). On the 1920×1080 scale-1 Intel Hyprland output, the restarted bar was captured with Wi-Fi hovered. The complete enlarged symbol and both brackets are visible. A virtual pointer opened the clock menu, moved to an outside desktop position, and confirmed both the clock and dismissal layer remained mapped. Clicking that position removed both layers. A subsequent clock-to-volume switching attempt did not produce the volume layer during the automated check. The user then confirmed they were trying the menus and reported that the result looked good. Individual live media/tray dismissal and multiple-output behavior remain unverified.

## Dedicated bar font glyphs · 21 December 2026

The user reported that the service icons looked blurred next to the crisp clock text and chose Font Awesome Wi-Fi (U+F1EB), Material Bluetooth (U+F00AF) and Font Awesome volume (U+F028) from locally rendered samples of the installed JetBrainsMono Nerd Font. The bar now renders those symbols through its existing styled text path. Native dedicated menu action IDs, tooltips and fallback launch commands are preserved. The volume label switches at the same levels as the existing artwork and uses a distinct mute glyph. Wi-Fi and Bluetooth use fixed symbols in glyph mode. Live-reloading utility_glyphs = false restores the service artwork, including connection status imagery. The general tray and permanent demo remain available.

**Verification** — Rust 1.90.0 formatting, locked offline all-target check, strict Clippy, release build and configuration validation passed. Five ordinary IPC/worker tests failed in the restricted sandbox; the unrestricted offline rerun passed all 179 ordinary tests (14 ignored), including glyph selection, volume thresholds, dedicated tray actions, artwork fallback and hover geometry. The locally rendered sample confirmed the selected codepoints in the installed font. The affected bar was stopped before building and restarted with the repository helper. The older still-running notification daemon briefly rejected the new configuration field, so it was also restarted with the new release binary and reclaimed its D-Bus name. A cropped live Intel Hyprland capture at 1920×1080, scale 1, shows the three glyphs beside the clock. Interactive menu, volume and live mode-switch verification remain open.

## Intel laptop current-source build and restart · 21 December 2026

The laptop source is at commit `016156c` (Rev 0.2-dev16), including per-application scaling and the latest music player changes. The user confirmed they tried launching the updated checkout before rebuilding. Both service logs recorded rejection of the new bar.toml `scale` field by the older binary. The user confirmed the current source was built and the shell was up and running. The subsequent bar log shows successful StatusNotifier watcher ownership and a rendered frame. The notification log shows ownership of `org.freedesktop.Notifications`. Both report Mesa Intel UHD Graphics (ICL GT1), OpenGL ES 3.2, Mesa 26.3.2-arch1.1. This is build and live startup evidence. The full regression suite, fresh-login startup with the delayed callback, and physical monitor hotplug were not reverified on this laptop during this checkpoint.

## Intel laptop next-login startup failure · 21 December 2026

The user reported that the Rust shell did not appear on boot. Both resident service logs contain a dev16 launch followed by a fatal Wayland registry error (`global wl_output (73) is unavailable`), then a successful subsequent launch. The compositor log confirms that eDP-1 was disabled during login with HDMI connected. The startup callback launched both services immediately, while the monitor policy applied after a 400 ms one-shot timer. The evidence indicates an output removal race during startup. With the user's permission, edited the laptop's local conf/startup.lua to invoke the repository script by its absolute path after a 1500 ms one-shot timer. Lua and shell syntax validation passed. An isolated Lua callback simulation of the edited file verified that all five original commands execute immediately and the timer invokes the desired script. The user reported that direct script startup at home works well. A fresh-login verification on the laptop remains open.

## Music notification artwork and matching metadata typography · 18 December 2026

The user confirmed native song notifications appeared and requested embedded album artwork along with matching artist and title font, size and color in the notifications and media dropdown. Music notices now wait for the existing bounded artwork extraction to complete and send its local file URI using the standard image-path hint, with the existing themed icon as fallback. The native notification provider retains the originating application name and renders music metadata as two equally styled foreground lines. The live media panel also uses equal single-line artist/title styling.

**Verification** — Offline locked formatting, all-target check, strict Clippy, release build and configuration validation passed. All 191 combined checks passed (179 ordinary, four AMD offscreen, seven existing private service tests and one private music playback test). The private test confirmed the first song's notification received the same existing album-art path as MPRIS, and the subsequent untagged-art song did not reuse the preceding image. It also confirmed no duplicate notices on playback controls or repeat. Scene regressions verified equal typography and distinct metadata rows, plus the native artwork paint. Following the user's restart workflow, the updated bar returned on both home displays and the native notification daemon reclaimed its session-bus name. The previously hidden player was restarted, resumed its saved song from 105.84 seconds and closed its window while retaining playback. Its current MPRIS artwork URI points to an extracted cover. The user confirmed both updated views look good. They briefly reported disabled Next and Previous controls in both views, then confirmed that restarting the player restored them. A read-only session-bus check immediately afterward reported CanGoNext=true, CanGoPrevious=true and Playing. The transient cause remains unverified and is recorded for the soak.

## Song-change desktop notifications · 18 December 2026

The user asked for song-change notices while using the music player on a second display and gaming on the main display. The resident native music worker now sends an asynchronous standard Notify request with artist, title and a themed music icon when playback begins or a different song starts. The active desktop notification service determines placement and its default expiration. The worker reuses its existing session connection, coalesces rapid playback commands to the final playing track, and suppresses duplicate requests for pause, resume, seek, volume changes and same-song repeat.

**Verification** — Formatting, offline locked all-target check, strict Clippy, release build and configuration validation passed. All 191 combined checks passed (179 ordinary, four AMD offscreen, seven existing private service checks and one private music playback check). The isolated music fixture ran the actual native notification service alongside the playback worker and checked the artist and song text on initial playback, manual previous/next and automatic EOF advancement. It confirmed no new notice after dismissing the first card and changing volume, pausing, seeking and resuming, and no duplicate on repeating the same track. The existing timer notification protocol passed. A read-only production bus check identified Dunst as the currently active notification service. The production service and configuration were left intact.

## Mid-playback shuffle correction · 18 December 2026

The user approved the redesigned music footer and reported that shuffle appeared ineffective. Previously the library randomized paths only when a new selection started; toggling shuffle during playback updated the preference but left navigation sequential. The playback worker now owns a separate randomized permutation of the active collection, keeps the playing track and position, uses the permutation for Next, Previous and EOF, and restores sequential library traversal from the current track when shuffle is disabled. The permutation persists across reopening and import refreshes. Older shuffled path lists migrate to library order while preserving the resumed track and position. Named playlist records remain stored.

**Verification** — Formatting, offline locked all-target check, strict Clippy, release build and configuration validation passed. All 191 combined checks passed (179 ordinary, four AMD offscreen, seven existing private service checks and one private music playback check). The library regression verified persisted traversal, incremental volume saves and migration of a legacy shuffled queue. The private fixture enabled shuffle during silent playback at library index 3 and observed the randomized traversal [3, 4, 2, 0, 1, 5]. It verified unchanged track identity and playback start timestamp, Next/Previous, EOF advancement, restoration of sequential navigation without an audio restart, and the same saved permutation and next track in a newly started worker. No real music files were modified or played during the test.

## Music footer controls and animated title · 18 December 2026

The user approved the two-row footer mockup and requested track-title animation like the MPRIS bar and notifications. The native footer groups independent play, pause, stop, previous and next icons above repeat-current-track, shuffle and live volume on the left. Artist and title appear above the wide seekable timeline on the right, with elapsed time at the far end. Repeat and shuffle use the active theme accent. The player persists repeat-current-track, exposes it through MPRIS LoopStatus and restarts the track at EOF. The shared Unicode character replacement supplies 10 ms title steps, retargets from the current visible text, settles when hidden or animation is disabled, and schedules no idle updates.

**Verification** — Offline locked formatting, all-target check, strict Clippy, release build and configuration validation passed. All 191 combined checks passed (179 ordinary, four AMD offscreen, seven private service checks and one private music playback check). The library regression verifies footer hit geometry, active repeat color, persistence, title replacement deadlines, interrupted replacement and immediate settlement. The silent playback fixture verified repeating the first track with a new track ID and normal next-track advancement after disabling repeat. The isolated AMD window rendered the footer and retained normal close, pause, reopen, Quit and abrupt-exit behavior.

## Music helper lifetime on abrupt exit · 18 December 2026

The user killed the shell process during playback and reported continuing audio. The live process and PulseAudio inspection found orphaned FFmpeg PID 66716, parent PID 1, with the Shell Lab Music stream still playing Callie's Song and no resident MPRIS player. FFmpeg had previously relied on the player's normal drop/reap path. Every playback and artwork helper now starts through the GIO subprocess launcher with Linux parent-death SIGKILL established before exec, including a parent identity check to close the fork/setup race. Normal cancellation still stops and reaps the helper.

**Verification** — Offline locked formatting, all-target check, strict Clippy, release build and configuration validation passed. All 191 combined checks passed (179 ordinary, four AMD offscreen, seven private service checks and one private music playback check). The new helper regression used pidfds to verify exit after SIGTERM and SIGKILL of its spawning process. The isolated AMD live fixture then killed an actual music player during silent playback twice; FFmpeg PID 69335 exited and its PulseAudio stream disappeared after SIGTERM, and PID 69423 and its stream exited after SIGKILL. It also verified close, pause, reopen and normal Quit. The original orphan had already ended before testing the fix.

## Single music library and live volume dragging · 18 December 2026

The user chose a single library view without queue and named-playlist tabs. Double-click, Enter or the track context menu starts playback from the entire library or current search results. Later browsing leaves the active playback order intact. Track publications select and reveal the playing row when it is present in the visible results. The footer displays artist and title, progress, transport, shuffle and volume in two compact rows. Music volume sliders in the player and media dropdown apply on press and motion, and the latest requested value is retained when intermediate requests merge. Playback-state writes update the small cursor/volume records rather than rewriting the playback order on every volume change. Existing named playlist records remain stored for compatibility.

**Verification** — Formatting, offline locked all-target check, strict Clippy, release build and configuration validation passed. All 190 combined checks passed (178 ordinary, four AMD offscreen, seven existing private service checks and one private music playback check). The updated library regression checks filtered and full-library playback orders, shuffle, track selection, scrolling, footer artist/title and volume geometry, and legacy data persistence. The silent playback fixture verified rapid media dropdown requests ending at 76% and player requests ending at 58%, on the same native stream. An additional run exposed the session manager restoring 61% over the player's initial 100%; the final implementation reapplies the chosen volume on stream events during a bounded initialization window. The combined suite and repeated silent-audio fixture passed after the fix, including the subsequent external mixer edit at 61% and resume/track change retention. The isolated AMD live window imported two tracks, closed while playing, paused through MPRIS and reopened in the same process. Interactive slider dragging and visual review with the user's real library remain open.

## Music volume, resident Quit and paused title · 18 December 2026

The music player and media dropdown now offer individual volume controls. The native volume worker subscribes to PulseAudio stream events, identifies the active Shell Lab Music stream by its playback process ID and application name, and synchronizes changes made through pavucontrol with the player and MPRIS. The player persists its volume across pause, track changes and reopening. The dropdown provides a Quit button for the resident music process, and the bar retains artist and track title while paused, with a small status icon on the right.

**Verification** — Offline locked formatting, all-target check, strict Clippy, release build and configuration validation passed. All 191 combined checks passed (179 ordinary, four AMD offscreen, seven existing private service tests and one private music playback test). The private music fixture verified the same 44.1 kHz silent audio stream changed from 100% to 37% through the bar's MPRIS action, then to 61% through pactl with the MPRIS reading updated. Resume and the 48 kHz next track retained 61%. The fixture also verified Spotify selection and fallback, queue advancement and Quit through the media feed. Interactive review of the updated player and dropdown on the running desktop remains open. The user's read-only PulseAudio snapshot identified the WebRTC stream as Discord; the local music player was paused at the time.

## Native music playback and media dropdown · 18 December 2026

The user asked to connect the music player to the existing media dropdown and preferred Spotify takeover when it is active. The music player now starts the existing FFmpeg with PulseAudio output in a resident playback worker. It supports play/pause, stop, previous/next, seeking, automatic queue advancement, persisted cursor and resume position, and a compact local transport. The worker publishes MPRIS metadata, position, capabilities and embedded artwork as a local cached image. Closing a playing or paused window preserves playback; reopening restores the same resident process. The bar automatically selects a playing Spotify MPRIS service ahead of another playing player and returns to the usual player selection when Spotify pauses or stops.

**Build** — Rust 1.90.0 offline locked Cargo, formatting, all-target checks, strict Clippy, release build and configuration validation passed. The existing FFmpeg and GIO/PulseAudio libraries are used; no installation or Cargo dependency changes.

**Simulated and isolated tests** — All 191 combined checks passed (179 ordinary, four AMD offscreen, seven existing private D-Bus checks and one new music playback check). Generated silent tracks played through the actual default PulseAudio-compatible output, with pactl reporting float32le two-channel streams at the original 44.1 kHz and 48 kHz rates. The private MPRIS client verified embedded artwork, metadata, pause/resume, explicit seek, next/previous, natural queue advancement, and Spotify selection and fallback using a simulated Spotify service. The new fixture also verified the actual music GUI on AMD: closing the window left playback operating, MPRIS paused the hidden player, reopening returned to the same process, and Quit shut it down normally. No actual music collection files were changed.

**Remaining live review** — Actual listening, the user’s actual Spotify application (the Spotify test used a private fixture), remote artwork, audio position accuracy over a long stream, and measured end-to-end audio fidelity still require separate verification. The displayed position uses the local playback clock and the output buffer may introduce a small offset.

## Per-application proportional scaling · 18 December 2026

The user wanted individual scaling controls because the utilities look small on the home 28-inch 1440p display. Every application TOML, including the bar, now has a top-level scale multiplier (default 1.0, range 0.5–2.0). The existing playground TOML also has independent music_scale and editor_scale values. Window and layer dimensions, typography, artwork, spacing, margins, borders, hit regions and slider tracks zoom together. Clock, media, tray and tooltip placement accounts for independent bar and popup scales. The compositor's output scale remains a separate rendering operation. The original configuration values and default appearance are preserved.

**Build and simulated tests** — Formatting, locked all-target check, strict Clippy, release build and configuration validation passed. All 190 combined checks passed (179 ordinary, four AMD offscreen renderer checks and seven private service checks). New regressions verify independent settings and invalid factors, unchanged base layout measurements, aligned scaled buttons and sliders, and popup placement with independently scaled bar and menu.

**Live AMD observation** — In the isolated non-reserving dual-output mock bar and floating wallpaper window, scale 1.25 yielded bar heights of 48 logical pixels and a 1000×875 wallpaper window. Live reload to 1.5 increased those to 57 and 1200×1050, and restoring 1.0 returned them to 38 and 800×700. Both bar layer identities and the wallpaper window identity remained stable. An initial test exposed that Hyprland kept its floating window size when the client changed buffer geometry; the final implementation uses a coalesced, process-owned floating-window resize request. Live interactive testing of every independently scaled utility remains open.

## Full wallpaper preview cache · 18 December 2026

The user corrected the preview directory to `~/Pictures/Wallpapers/Thumbs` and reported repeat decodes when revisiting rows. The previous shared 64-entry texture cache and visible-only requests explained the behavior. The live picker now sizes its texture cache to its distinct catalog and loads all remaining previews asynchronously after visible tiles request their slots. At most eight decode requests remain outstanding. Every preview and failed-image entry remains cached while the picker is open. The wallpaper count and its empty footer are removed. At the user’s subsequent request, normal applying and success messages are also suppressed. Failure and empty-library statuses remain visible. The follow-up passed formatting, locked check, strict Clippy, all 176 ordinary release tests, release build and configuration validation.

**Verification** — Formatting, locked all-target check, strict Clippy, release build and configuration validation passed. All 187 combined checks passed (176 ordinary, four AMD offscreen and seven private service checks). The renderer regression preloads 72 distinct images plus a missing entry while drawing only the first image, then traverses the complete collection in both directions and verifies that texture handles are reused and no further decode is pending. Catalog and scene tests verify the corrected folder, thumbnail matching, missing-preview fallback and status rendering.

**Live AMD observation** — The home collection contains 436 originals and 436 files in Thumbs. An isolated read-only picker on the AMD Radeon RX 9070 XT reported all 436 preview entries cached approximately 0.50 seconds after launch, with no image decode failure reported. The test closed its own picker without selecting a wallpaper. The user subsequently confirmed that the picker now responds instantly. The exact footer layout was not separately discussed.

## Home desktop soak baseline · 18 December 2026

The user requested extended daily-use stability testing. Read-only home desktop baseline shortly after the new Super+B build started: live bar PID 21146, notification daemon PID 21157, both approximately one minute old at the process snapshot and with CPU time rounded to zero elapsed CPU seconds by ps. The subsequent /proc/smaps_rollup sample showed bar RSS 174,164 KiB and PSS 48,200 KiB, notification daemon RSS 166,452 KiB and PSS 43,486 KiB, with zero swap for both. These are point-in-time values with shared libraries and GPU mappings; they are not idle benchmarks. The notification service was owned by the Rust daemon, and the two registered tray items were NetworkManager and Blueman. The logs record multiple successful hide/restore operations on DP-1 and DP-2. An earlier notification daemon startup failed because the service name was occupied; later startups acquired the name successfully. No panic or graphics failure appeared in the latest startup log segment. Extended observation is pending.

A later home desktop check after the scaling build found NetworkManager and Bluetooth system services still active, with both tray applets absent and only Discord registered. Blueman's D-Bus-activated user unit had repeatedly started and returned to inactive with Result=success and no restart policy. Journal searches found plugin warnings and no coredump or memory-related termination. The direct compositor-launched applets subsequently ran and the watcher reported all three registered items, including NetworkManager and Blueman. The original applet exit trigger remains unconfirmed; include tray applet persistence across a bar restart in the soak checks.

## Focused monitor bar visibility · 18 December 2026

The `--toggle-bar` command resolves the focused Hyprland output at invocation and sends its name to the resident bar. The GUI destroys that output's layer surface and closes its anchored menus, releasing its exclusive zone. The next toggle recreates the bar with current settings. Visibility is independent per connected output and resets on bar restart or output disconnection.

**Verification** — Formatting, locked check, strict Clippy, release build and configuration validation passed. All 186 combined regression checks passed (176 ordinary, three AMD offscreen and seven private service checks). The isolated live AMD dual-output fixture verified that the DP-2 layer disappeared and returned on consecutive commands, with the DP-1 layer retaining its original identity and the resident process continuing to render subsequent tray updates. The fixture used non-reserving layers, so actual window resizing when reserved space is released remains a desktop check. The user subsequently confirmed that Super+B appears to be working on the home PC. Window resizing and exclusive-zone geometry were not individually confirmed.

## Reliability round 3 — helper and worker failures · 18 December 2026

The wallpaper client has a 30-second submission deadline. Closing the picker cancels a running client, reaps it and discards queued requests. Bounded stderr capture preserves failure messages. The awww daemon continues transitions it has already accepted. The image worker now uses a wake socket whose EOF reports worker disconnection, resolves outstanding requests and removes the dead descriptor from the event loop. Renderer initialization of the image worker is fallible; cached textures and inline pixels remain usable and missing images use placeholders until renderer reconstruction. Owned snapshot and intent exchanges clear poison and discard uncertain pending values. The native ABI and lifetime contracts are recorded in ARCHITECTURE.md at Git revision e4b27a8 using the previous Intel audit and the installed home PC headers.

**Build** — Rust 1.90.0, offline locked Cargo, formatting, all-target check, strict Clippy, release build and configuration validation passed. No dependencies changed.

**Simulated tests** — All 185 executed regression checks passed, comprising 175 ordinary release tests, three Mesa offscreen checks on AMD Radeon RX 9070 XT and seven private D-Bus checks. The stalled helper fixture verifies timeout, cancellation within one second after launch and direct child reaping, with a short injected timeout. Existing wallpaper selection and error reporting also passed. Injected image-worker disconnection clears pending work and the wake descriptor; a process-local file descriptor limit forces a real initialization error while the renderer continues drawing. Deliberate mutex poisoning drops the pending value and accepts a later publication. Private services still pass recovery, stale-action rejection and zero idle property polling. The initial sandboxed run hit Unix socket restrictions in five existing tests; the full suite subsequently passed with access to private sockets enabled, including the final rerun.

**Live desktop** — Real wallpaper application and production shell restart were outside today's tests. Physical GPU resets and long-running hardware validation remain open. The home startup and hotkey tasks are recorded in the [shell checklist](shell_refinement_and_hardening.md). The approved Rev 0.1 checklist remains the signed-off baseline.

## Reliability round 2 — EGL failure handling · 18 December 2026

EGL initialization, window creation, current-surface and buffer-swap errors now propagate as structured Results. Initial and partial resource failures release acquired resources and report a diagnostic. A failed surface is recreated independently with one-shot retry delays of 250 ms to five seconds. A standalone window exits after three consecutive surface failures. Shared-context loss discards the renderer and releases native windows before replacing the display/context and rebuilding GPU resources while retaining compositor roles and application state. Obsolete frame tokens and surface-specific events cannot affect replacement surfaces. Repeated context loss within five seconds, a failed rebuild or a fatal initialization error exits through resource cleanup. GL renderer initialization reports allocation, shader and driver failures through Results.

**Verification** — Formatting, locked all-target checks, strict Clippy, release build and configuration validation passed. The combined regression suite passed 181 checks (172 ordinary, two Intel Mesa offscreen, seven private D-Bus protocol/recovery checks). The new live mock Wayland fixture also passed nine fault-injection scenarios on the Intel UHD driver. Injected initialization, context creation and GL program allocation errors exited with diagnostics and partial-resource cleanup; EGL window-surface and make-current failures recovered. An injected BAD_SURFACE swap left a second surface rendering with the same renderer. In the strengthened CONTEXT_LOST scenario, two surfaces had already swapped successfully before the failure; all three acquired native windows were destroyed, the display terminated successfully, the renderer was recreated and the playground, burst overlay and mock bar all submitted successful replacement frames. Persistent standalone swap failure stopped after three attempts, and persistent context loss stopped after two attempts, both with normal error exits. Frame-token invalidation and bounded retry timing are covered by ordinary tests. The fixture used isolated defaults, a non-reserving mock bar and distinct namespace; it did not restart the production service. The errors were injected at native API boundaries, and a physical GPU reset and AMD retest remain open.

## Reliability round 1 — session-bus recovery · 18 December 2026

MPRIS, tray and notification workers now use private session-bus connections with exit-on-close disabled. Lost connections clear their published state and retry once per second until a new connection can be established. Healthy connections remain event-driven. On reconnect, MPRIS binds requests to a connection generation, tray item/menu IDs continue increasing, and notification IDs and generations survive the reset. Timer notifications use a private connection as well. Worker shutdown wakes the GLib context and interrupts the retry wait. Initial notification name contention still reports an error without replacing its owner.

**Verification** — Formatting, locked all-target checks, strict Clippy, release build and configuration validation passed. All 180 executed regression checks passed (171 ordinary, two Intel offscreen, six existing private protocol checks and one new private bus recovery test). The new fixture stopped a private bus with active player, tray menu and notification, waited for stale state removal, left it down for multiple retry intervals, restarted at the same address and verified actual player, tray menu and notification actions, including timer delivery. It deliberately reused the player's unique D-Bus name and verified that stale media, tray and notification intents had no effect. Initial name contention was rejected. Both new-bus property caches had exactly one initial GetAll read each and zero idle reads, and all three workers shut down within one second during a second outage. The production bus and running shell were not interrupted; live desktop cutover to the new build remains to be checked.

## Reliability audit validation · 18 December 2026

The user requested confirmation of the six candidates from the earlier Grok audit before implementation. Isolated failure probes on the Intel laptop reproduced a swap-error panic, image-worker initialization panic under a real file descriptor limit, conditional poisoned-snapshot panic, and a 2.002-second picker shutdown wait for a two-second fake wallpaper helper. A disconnected image request yielded no result. Interrupting and restoring isolated D-Bus instances left MPRIS disconnected and terminated the tray and notification probe processes with SIGTERM. C and Rust PulseAudio/GDBus layout probes agreed, and the scanned native symbols resolved. No natural EGL failure, ordinary mutex-poison trigger or FFI ABI mismatch was reproduced. The original validation results are in ROADMAP.md at Git revision e4b27a8. No production source changes or fixes were made.

**Baseline verification** — The unchanged production source subsequently passed formatting, locked all-target checks, strict Clippy, release build, configuration validation, 171 ordinary tests, two Intel Mesa offscreen tests and six private service tests. The existing fixtures verified normal player lifecycle, notifications, tray ownership/attachment and zero idle property polling.

## Launcher name alignment and icon spacing · 18 December 2026

Application names are left-aligned with single-line fitting and adjustable `icon_text_padding` (0–96 logical pixels, default 12). The existing description preference is preserved. The launcher scene regression verifies left-label rendering, increased padding, expanded name width with descriptions hidden and unchanged click targets. Formatting, locked all-target checks, strict Clippy and all 171 ordinary release tests passed. Live visual feedback is pending.

## Optional launcher descriptions · 18 December 2026

The user requested a live-reloading launcher description toggle to try a simpler layout. `show_descriptions = false` in launcher.toml hides application descriptions and expands the app name area. The default is true, existing descriptions remain searchable, and the window switcher retains its workspace and class details.

**Verification** — Formatting, locked all-target checks, strict Clippy and all 171 ordinary release tests passed. The launcher scene regression checks that hiding descriptions expands the name area while preserving row hit targets. Live visual feedback is pending.

## Filtered music queues, shuffle and scrolling · 18 December 2026

Double-click a track, press Enter or use Play to prepare the playback queue from the current filtered track list, beginning at the selected track. Shuffle persists across sessions and randomizes newly prepared queues with the selected track first. Queue edits preserve the playback cursor. The library and playlist lists have a draggable scrollbar with click-to-jump navigation. The user confirmed that album artwork belongs in the bar's media dropdown; the music player keeps its compact text layout. Audio output and the player's MPRIS service are deferred.

**Verification** — Formatting, locked all-target checks, strict Clippy and the combined release regression suite passed. All 171 ordinary tests, two offscreen render checks and six private service tests passed. The new regression verifies filtered queue membership and order, shuffle, persisted cursor, queue edits and scrollbar endpoints across 10,000 rows. Live pointer interaction and audio playback remain unverified.

## Compact music player and persistent library index · 18 December 2026

The user liked the first player but requested a simpler track-list layout, right-click playlist and queue actions, and an import-once cache like their existing workflow. Replaced the right-hand detail/artwork pane and large sidebar with compact playlist tabs, a full-width artist/title/duration table, subdued album dividers, and a small transport area reserved for future playback. Right-click a track for queue and playlist actions, including creating a playlist directly from the destination menu, or move/remove entries from an ordered list. Playlist tab context menus provide rename and delete. Selection no longer invokes ffprobe or extracts artwork. A background import reads metadata into a separate SQLite index with file stamps, preserving the previous complete snapshot until atomic replacement. Refresh checks the collection, reuses unchanged successfully probed tracks, retries unavailable metadata and removes missing files from the library index while preserving playlist references. Reopen loads the index directly. Artwork will belong to the actual playing-track view in the audio phase.

**Verification** — Formatting, locked all-target checks, strict Clippy, release build and configuration validation passed. All 170 ordinary tests, two Intel Mesa surfaceless checks and six private desktop service tests passed. Music scene tests verified right-click menu actions and persisted playlist order; a cache regression checked unchanged-file reuse, new and missing files, and cached reopen. The real laptop collection imported 2,743 tracks in 88.87 s; cached reopen took 17 ms. A second full directory refresh took 2.45 s, reused 2,671 entries and retried 72 unavailable metadata records. Eight sampled retry failures reported invalid media data; those paths remain listed with filename/folder fallbacks. The verified 1.6 MiB cache was placed in the normal repository-local music index location without modifying playlist state. An isolated Intel window opened directly from the cache at 945×950 logical pixels and visibly rendered the compact full-width list with cached durations and no artwork pane. Audio output remains deferred.

## Laptop shell approval and first native music player phase · 18 December 2026

The user is happy with the current laptop shell and will tune TOML settings separately. Clipboard text entry, home PC cutover, additional live service/hardware verification and soak testing remain open. The user invited either single-process consolidation or starting the music player and supplied the same Music folder structure on the laptop as at home. Chose to keep the independent shell modes stable and start the standalone music GUI, library and ordered playlist management while audio testing is unavailable at work.

The new `--app music` mode and installed-launcher entry render a native music library grouped by artist/album directories, with filtering, a playlist sidebar, editable named playlists and independent ordered queue, track details and cover artwork on the right, and disabled playback controls at the bottom. The scan reads supported regular audio files from `~/Music`; an alternate root gets a separate state database. Selected-track metadata and attached artwork are read on demand through the existing optional ffprobe/ffmpeg tools, with no audio output. Ordered lists, queue and last selected track are saved transactionally in project-local SQLite. Missing paths remain in saved lists. The first phase uses directory grouping and filename sorting; full tag indexing, filesystem event updates and audio/MPRIS playback are still planned. No Rust dependency changes or system installations were needed.

**Verification** — Locked formatting, all-target checks, strict Clippy, release build and configuration validation passed. All 169 ordinary tests, two Intel Mesa offscreen checks and six private desktop service checks passed. A music regression used a three-track isolated collection to exercise actual GUI hit rectangles for create, add, reorder, rename, queue remove, restore and delete, and confirmed SQLite order after reopening. The live Intel window discovered 2,743 eligible tracks, rendered at 1180×700 and showed selected embedded artwork, title, artist, album and duration. The player was opened using an isolated config/state directory and closed after checking. Another desktop overlay partly obscured the live capture, which was discarded; complete interactive layout feedback remains open. Audio output was intentionally deferred.

## Configurable tray tooltip offsets · 18 December 2026

Added independent signed `tooltip_x_offset` and `tooltip_y_offset` settings in tray.toml. The shipped values retain centered X and a six-pixel gap below the bar, including for older configurations without the optional keys. X is relative to the hovered icon and clamped to the bar bounds. Y follows the existing reserving/non-reserving bar placement. Config reload clears the transient tooltip and uses the new positioning on its next hover. Existing direct menu centering and menu offsets retain their behavior.

**Verification** — Formatting, locked all-target check, strict Clippy, release build, configuration validation, 168 ordinary tests, two Intel Mesa offscreen rendering checks and six private service tests passed. Tests exercised both offset directions, horizontal clamping, non-reserving placement, configuration scope and legacy defaults. Interactive adjustment of the new offsets awaits desktop feedback.

## Native tray tooltips and overlay artwork · 18 December 2026

The user confirmed the Discord tray menu works as expected and requested continued tray compatibility work. StatusNotifier overlay icon names and pixmaps are now decoded with the existing icon resolver and premultiplied ARGB path, rendered as lower-right badges with the existing tray tint and unchanged pointer targets. The native ToolTip tuple supplies a title, descriptive text and optional icon. Bounded text strips markup, with the app title available as a fallback. General and dedicated tray icons schedule a single 600 ms hover deadline for a small input-transparent tooltip on the hovered output. The tooltip updates in place when its item changes and closes on pointer departure or while a tray menu is open. No recurring service query is introduced. Protocol reference: [StatusNotifierItem](https://specifications.freedesktop.org/status-notifier-item/latest/status-notifier-item.html).

**Verification** — Locked format, all-target checks, strict Clippy, release build and configuration validation passed. All 166 ordinary tests, two Intel Mesa surfaceless tests and six private service tests passed. Scene tests verified overlay corner geometry, matching tint and unchanged hit targets; hover-state tests verified deadline retention, retargeting across outputs and cancellation. Both private tray scenarios verified initial icons, overlay and tooltip data, markup filtering, event-triggered overlay and tooltip updates, attention and passive states, native menu interactions, and zero idle property reads. Six reads occurred across initial discovery and the five relevant changes, with one additional custom-item discovery. An isolated Intel bar rendered a registered mock item, opened the tooltip below the bar after hover, refreshed it on NewToolTip while retaining the same layer address, and dismissed it on departure. The test restored the pointer and stopped its isolated process. An initial live test timed out and a retry exposed a race between frame submission and compositor mapping; the fixture now waits for mapping and uses a bounded hover check. Actual installed-client tooltip and overlay appearance, additional hardware coverage, menu artwork and legacy XEmbed remain open.

## Launcher and tray user feedback · 18 December 2026

The user approved the cleaned-up live launcher and confirmed normal application, terminal and website launches. All agreed launcher discovery and activation features are implemented. Clipboard text entry remains an open enhancement, particularly URL paste. The user also confirmed that the Discord tray menu works as expected. The user has relatively few tray applications, so additional compatibility checks should use isolated protocol fixtures and broader hardware testing.

## Installed launcher layout parity · 18 December 2026

The user requested the sample launcher's larger rows and reduced clutter in the live launcher. Isolated Intel captures showed both windows at 460×400 logical pixels, with the permanent 40-pixel shortcut footer reducing the installed launcher's content scale to about 92%. Removed that footer and shortened the empty search prompt to Search apps (Search hidden apps in hidden mode). The installed launcher now uses the full sample row and icon geometry. App names, descriptions and website results use measured single-line ellipses while complete descriptions remain searchable. Actual launcher error/status messages still have a conditional footer. Shortcut documentation is in docs/LAUNCHER.md.

**Verification** — Locked formatting, all-target checks, strict Clippy, release build, configuration validation, 164 ordinary tests, two Intel Mesa surfaceless tests and six private service tests passed. The new scene regression verified identical sample/installed hit rectangles, single-line name and description paint, absence of permanent shortcut text and continued error display. The same isolated live Intel configuration was captured before and after the change; the updated 460×400 window displayed the six full-height rows and no shortcut footer or wrapped descriptions. Interactive desktop feedback remains open.

## Resident live time tools · 18 December 2026

The user chose to integrate the existing countdown, stopwatch and alarm GUI into the live bar. The bar owns their state and existing monotonic and wall-clock deadlines. The application launcher invokes `--app live-timer`, which uses a checkout- and compositor-session-scoped abstract Unix socket to open or focus the resident window. The same window can be reopened by clicking any active time status in the bar. Closing it preserves the countdown, paused state, stopwatch laps and armed alarm. When the resident bar is unavailable the launcher can still start the standalone timer. The separate notification daemon receives native persistent completion notices, with the bar's existing local visual card used if delivery fails. Restarting the bar clears the session-local time state.

**Verification** — Locked formatting, all-target checks, strict Clippy, release build and configuration validation passed. All 163 ordinary tests, two Intel Mesa surfaceless checks and six private service tests passed. New regressions checked live simultaneous status labels and reopen hit geometry, command coalescing and socket rebind after closure. The private notification protocol verified both missing-service failure and receipt of a real native timer notification. Existing countdown, stopwatch and alarm state tests passed. An isolated non-reserving Intel live bar on a private D-Bus session rendered the Timer surface in the same PID; issuing the command again retained the same window address. The isolated test bar was stopped. Actual interactive countdown and alarm testing on the regular desktop and AMD remains open.

## Matching volume status artwork · 18 December 2026

The user observed that the volume glyph looked out of place next to the installed Wi-Fi and Bluetooth tray images. The live laptop tray reported `nm-signal-100` and `blueman-tray`. Volume now resolves installed 22-pixel legacy status artwork at startup, with symbolic artwork and the original glyph as fallbacks. Muted, low, medium and high images follow the event-driven default-output snapshot. Dedicated utility images share the same centered square, hover sizing and tray color mode, independently of the user's -2 text offset. The existing sound menu remains accessible from the volume button.

**Verification** — Locked format, all-target check, strict Clippy, release build and configuration validation passed. All 161 ordinary tests, two Intel Mesa surfaceless tests and six private service tests passed. New tests verified audio level boundaries and mute selection, matching 20×20 utility image geometry and tint at both positive and negative text offsets, and the volume hit target. The installed status artwork was inspected; final live visual alignment awaits restarting the bar.

## Portable shell startup helper · 18 December 2026

Moved the existing startup helper into the repository as start-rust-shell.sh. It locates its own checkout, supports starting both services or an individual mode, and avoids duplicate services in the current Hyprland session. restart.sh and the laptop startup configuration now use that repository copy. The old configuration helper forwards to it for compatibility. Hyprland configuration verification passed, as did shell syntax and simulated restart commands. Running the repository helper from a different working directory retained both real service PIDs, and HDMI remained at 120 Hz with the internal panel disabled.

## Rust shell restart command · 18 December 2026

Added repository-local restart.sh for restarting both Rust shell services or only the bar or notification daemon after builds. Restricts termination to matching user, repository executable, selected application mode and compositor session. Waits for orderly exit and uses the existing Hyprland startup helper with explicit mode selection. Verified shell syntax, no-match simulated launch commands for both and individual services, and the live executable paths. The actual running services were left undisturbed.

## Intel laptop Hyprland and Rust shell cutover · 18 December 2026

The user authorized replacing the Quickshell-managed Hyprland configuration and moving the laptop to the Rust shell. Rebuilt the Lua configuration from the exact installed Hyprland 0.57.2 default, with user-owned modules for monitors, appearance, animations, input, environmental settings, window rules, programs, keybinds and startup. Preserved all 51 existing shortcuts and the current appearance/animations. Added Super+Tab for the Rust window switcher and Super+Escape for the Rust power menu. Super+M now invokes hyprshutdown directly. Preserved the user's existing HDMI-only policy whenever HDMI is connected, irrespective of lid position, and preferred internal mode when disconnected. Native Lua monitor events replace the old shell script with coalesced updates and guard against disabling the internal panel before HDMI is active. Removed the obsolete Quickshell idle hooks, retaining ten-minute display blanking via the existing hypridle service. The startup helper runs the Rust bar and notification daemon once per compositor session and keeps logs/cache inside the checkout.

**Verification** — All staged Lua files passed syntax validation, and the installed Hyprland verifier reported config ok. A verifier crash was isolated to its config.reloaded callback running without a compositor instance; guarding the timer callback resolved it. A Lua fixture verified monitor connect/disconnect, delayed activation and coalescing; another confirmed all 51 old shortcuts plus the two new ones. Live reload produced no configuration errors, HDMI-A-1 remained 1920×1080 at 120 Hz with eDP-1 disabled, and Hyprland reported 53 active bindings. The Rust bar rendered one 1904×38 layer on HDMI-A-1. Its PID owned the StatusNotifier watcher and the separate Rust daemon owned org.freedesktop.Notifications. Hypridle was active and no Quickshell process remained. Re-running the startup helper retained both existing process IDs. Original and retired files are backed up in the ignored repository-local cutover archive. Physical disconnect/reconnect and next-login autostart remain to be observed.

## Live four-option power menu · 18 December 2026

The user chose Shutdown, Reboot, Exit Hyprland and Screen Off, with the home PC as the shared baseline. Both machines use hyprshutdown for graceful exit; shutdown and reboot supply fixed systemctl post-exit commands. The power-menu mode and optional live bar power module share the four native controls. Screen Off uses the Hyprland Lua command socket to enable mouse/key wake for the running session and schedule a compositor one-shot DPMS timer. The configurable power.toml delay defaults to 3000 ms. All commands are submitted from a worker with completion wakeups; pending actions are disabled and errors stay visible. The six-choice demo remains available.

**Verification** — Locked formatting, all-target check, strict Clippy, release build and configuration validation passed. All 159 ordinary tests, two Mesa offscreen checks and six private service checks passed. New tests verified the exact graceful command arguments, timed DPMS script, configured delay validation, four live input targets, unchanged demo input targets and simulated worker success/failure. The first strict Clippy run rejected a nested conditional; the final version passed. The installed hyprshutdown version is 0.1.2, and a read-only assertion plus harmless one-shot timer confirmed the live compositor supports the required API and wake option names. Actual shutdown, reboot, exit and display blanking were deliberately left for desktop user testing.

## Bar text optical alignment · 18 December 2026

The user reported the wallpaper transition settings working and observed that bar text appeared slightly low in a screenshot. Pixel inspection found the outer horizontal bar border at Y=7 and 44 and the bright clock and workspace digit pixels at Y=20 through 33. Their centers differ by one pixel. Added top-level `text_y_offset` in bar.toml, a signed logical-pixel adjustment applied to ordinary and styled bar labels, including bracket marks and font-based utility glyphs. Shipped value is -1; older configurations default to zero. Button hits, backgrounds, image-based icons and panel layout retain their original geometry. The setting reloads with the normal configuration watcher.

**Verification** — Locked format, all-target check, strict Clippy, release build and configuration validation passed. All 155 ordinary tests, two offscreen render checks and six private service tests passed. New tests verified both positive and negative offsets on normal and styled text in live and simulated bars, with identical image paint and hit rectangles. Live visual feedback after restarting the bar remains open.

## Configurable awww transitions · 18 December 2026

The user reported that the live wallpaper picker looked great and appeared to work, with some expected original-image preview loading time on the laptop. The home thumbnail collection remains to be verified. Added the optional [awww] table in wallpaper.toml for transition type, duration, FPS, step, angle, position, Bézier, wave, invert Y, resize, crop gravity, fill color and filter. Defaults preserve the original random two-second transition at 60 fps. Configuration reload validates candidates and each selection copies the current settings into the worker request.

**Verification** — Full locked release build, configuration validation, strict Clippy, 153 ordinary tests, two offscreen render checks and six private D-Bus service checks passed. New tests verified scoped optional settings, integer/float TOML angle parsing, malformed fields and command argument conversion, including paths with spaces. The installed awww 0.12.1 parser was checked without supplying an image, and the FPS field was widened to its supported unsigned 16-bit range. A focused sandbox run interrupted the worker socket fixture; all four wallpaper tests then passed with local socket access, followed by a locked release build and configuration validation. No desktop wallpaper change was issued during this test.

## Live wallpaper picker · 18 December 2026

The user specified `~/Pictures/Wallpapers` on both machines, with `.thumbs` available on the home desktop and absent on the laptop. The live `--app wallpapers` mode scans the original PNG, JPEG and WebP files, matches exact or unambiguous thumbnail names, and falls back to originals. The existing bounded image worker loads previews as needed. The original path is always passed to awww. All displays is the default target, with individual Wayland output buttons when multiple displays are available. Click applies while keeping the gallery open; Enter closes only after success; failed commands report status. The existing picker window is reused and moved to the focused regular workspace. awww remains the existing background renderer and restoration service. The demo and singular `--app wallpaper` retain the simulated gallery.

**Automated verification** — Pinned Rust 1.90.0 formatting, locked checks, strict Clippy, release build and configuration validation passed. All 151 ordinary tests, two Intel Mesa offscreen renderer checks and six private D-Bus service tests passed. The wallpaper fixture used repository-local files and a private executable to verify original-file command arguments, exact and converted thumbnail matching, ambiguous-stem fallback, successful click and Enter completion, and failure leaving the picker open. Scene tests verified per-output hit targets and disabled apply controls while a request is pending.

**Live Intel observation** — The picker found 30 original wallpapers with no thumbnail folder. Hyprland mapped a 945×502 window using Intel UHD/OpenGL ES 3.2. An initial capture showed several previews still decoding at three seconds; a later settled capture showed all 15 visible thumbnails. Reopening confirmed one existing window and a successful focus on the same workspace. Read-only awww queries before and after the test confirmed the desktop image stayed the same. Actual live image application, the home thumbnail collection, cross-workspace move and multi-output restoration remain to be verified.

## Intel live feedback and checkpoint · 18 December 2026

Source commit d841351 includes the morning’s native tray, direct network and Bluetooth menus and event-driven audio dropdown. The user confirmed the direct tray layout looked great and chose to let the tray expand naturally with registered items. A collapsible overflow control is deferred until actual crowding warrants it. The user also accepted the notification text replacement appearance earlier in the session. The latest automated run passed 149 ordinary tests, two offscreen tests and six private service checks, including both watcher modes. Detailed live audio control changes, every installed tray client, broader output coverage and long-term soak checks remain open. The user asked how to bind the real launcher in Hyprland Lua; the README now records the application command and optional float/center dispatcher rules.

## Direct menus for every live tray item · 18 December 2026

All visible general StatusNotifier items are now individual targets in the bar. Both mouse buttons open the clicked item’s native menu using the same output-aware anchor and request acknowledgment as NetworkManager and Blueman. Clicking the selected icon again closes the menu. Clicking another switches the direct menu. The existing tray color, size, gap, passive filtering and dedicated item routing apply to the expanded group. A menu action or item disappearance dismisses the popup.

**Verification** — Locked formatting, all-target check, strict Clippy, release build and configuration validation passed. All 149 ordinary tests, two offscreen rendering tests and six private service tests passed. Extended scene checks cover four visible icons, a passive item, distinct center hit targets, absence of a general overview button, direct anchoring and dismissal after the acknowledged menu closes. The user subsequently approved the direct tray layout on the laptop. Individual menu actions and wider client compatibility remain open.

## Persistent native menus and sound dropdown · 18 December 2026

Following the user’s live confirmation of the NetworkManager and Blueman menus, removed focus-loss dismissal and the six-row page limit. Native menus grow to their natural row height within the clicked monitor’s logical usable height and scroll when necessary. Application-defined submenus are retained. The volume icon opens a native dropdown with output volume, mute and default output selection. Right-click or the mixer button launches pavucontrol. A native libpulse worker subscribes to sink and server events before discovery, caches state and wakes the GUI on changes.

**Verification** — Locked formatting, all-target check, strict Clippy, release build and configuration validation passed. All 149 ordinary tests, two offscreen rendering checks, three private MPRIS checks, one private notification check and both private tray checks passed outside the socket-restricting sandbox. The new tests verified a 17-row continuous list and sound popup survival across tray updates. A separate read-only live audio test discovered one output with default volume 100% and mute enabled. Actual pointer interaction and live audio control changes await the user’s desktop retest. No new Cargo dependencies.

## Dedicated NetworkManager and Bluetooth menus · 18 December 2026

The running Intel tray reported application IDs `nm-applet` and `blueman`, with DBusMenu paths provided by each application. The user chose to route those items to the existing Wi-Fi and Bluetooth positions. The live bar now retains the StatusNotifier application ID, routes eligible items by exact ID and excludes them from the general tray when their dedicated modules are present. Either mouse button opens the application's native menu centered below its icon and clamped on the clicked output. Closing, invoking an action or losing the item dismisses the dedicated popup. Disabling a module returns its item to the general tray; losing an item restores the original utility shortcut. The volume module remains the existing pavucontrol shortcut.

**Verification** — Offline locked formatting, all-target check, strict Clippy, release build and configuration validation passed. All 147 ordinary tests, two Mesa surfaceless tests, three private MPRIS tests, one private notification protocol test and both private tray scenarios passed. New scene and anchor tests verified routing without duplicates, fallback, menu acknowledgments, opening/closing behavior and output clamping. The existing private protocol fixture verified the direct-menu request acknowledgment. A separate non-reserving Intel bar rendered a registered `nm-applet` fixture through icon refresh, passive status and removal. The user subsequently confirmed the installed NetworkManager and Blueman menus looked good on the laptop.

## Native StatusNotifier tray · 18 December 2026

The live bar now starts a native StatusNotifier host and claims `org.kde.StatusNotifierWatcher` when free, or registers with the existing owner. Registration and removal, icon and attention changes, passive visibility and native DBusMenu rows are driven by D-Bus signals. Item identities resolve to a unique owner and object path. The bar displays the first two visible icons with the existing original/monochrome/accent modes and opens the full paged tray panel. Left-click in the panel activates the item, right-click in the bar or panel requests the item's menu, middle-click invokes secondary activation and scroll sends the standard item event. Native menu rows support enabled/visible states, separators, toggles, nested menus and paging. ContextMenu is the fallback for items without a readable DBusMenu. Demo tray data remains independent.

**Compile and private verification** — Formatting, locked all-target checks, strict Clippy, configuration validation and the release build passed. All 145 ordinary tests, two Mesa surfaceless checks, three private MPRIS tests, the notification protocol test and both private tray scenarios passed. The tray fixture exercised watcher ownership, attachment to an existing watcher without replacement, duplicate and custom-path registration, network-order ARGB decoding, attention and passive states, icon changes, menu/submenu discovery, activation, secondary activation, scroll and menu click delivery, and owner removal. It counted four event-triggered property reads for the first item and one for the second, with no added reads during the 1.1-second idle interval. The raw-pixmap tint regression verified alpha, color and texture reuse. An initial private fixture attempted registration synchronously on its exporting connection and caused property-call timeouts; switching the fixture to asynchronous registration resolved the failure.

**Live Intel private-bus observation** — An isolated non-reserving layer named `hyprshell-tray-private-test` rendered using Intel UHD/OpenGL ES 3.2 at 1800×38 logical pixels. Trace confirmed a visible registered item, the icon-change frame, hiding a passive item and removing the item from the list on name loss. The test stopped only its isolated bar. The real desktop service and current bar were preserved. Actual installed-client menus, pointer interactions, overlay-icon compositing, tooltip rendering, menu artwork, legacy XEmbed support, AMD and multi-output tests remain open.

## Live notification text replacement animation · 18 December 2026

Reused the media bar's 10 ms Unicode-character replacement engine for both visible notification text lines. The initial notification appears immediately. Replacements animate on an already-rendered card, and interruption starts from the currently sampled mixed text. The new notification ID, action targets, artwork and expiration take effect immediately. Closing a card clears both animation deadlines, and setting the notification style's `animation_ms` to zero settles the text. The demo remains independent.

**Verification** — Offline locked formatting, all-target check, strict Clippy, release build and configuration validation passed. All 144 ordinary tests, two Intel Mesa offscreen render tests, three private MPRIS tests and the private notification protocol test passed. A scene regression checked both changing lines, Unicode interruption, new action generation, summary-only transitions, immediate settlement and close/reopen. The isolated Intel Hyprland test sent a replacement and interrupted it during the transition. Trace showed active text steps, a final inactive step and frame submission on the same compositor layer. Closing removed that layer while the daemon continued listening. The running desktop daemon needs restarting to use this build. Actual visual feedback and updated-build long stress measurements remain open.

## Running Intel notification daemon stress test · 18 December 2026

The user started the native daemon on the laptop and authorized a live stress run. The session bus confirmed the Rust process (PID 31451) owned `org.freedesktop.Notifications`. The bounded `tests/notifications_stress.py` test submitted 1,083 Notify calls across three rounds of 200 independent notifications and 150 same-ID replacements, plus one initial notice per replacement round and 30 individually expiring notices. Replacement calls alternated RGB/RGBA artwork, malformed image hints and changing action rows. The daemon returned 633 distinct positive IDs and exactly 633 matching close signals, with no duplicate signals, stale-deadline closures, ownership loss or remaining notification layer. After each burst and replacement sequence, Hyprland reported exactly one notification overlay; after closure the layer disappeared. Close calls for invalid and already-closed IDs returned the expected error. Synchronous Notify call latency was 0.255 ms median, 0.795 ms p95 and 1.198 ms maximum. These are client-side D-Bus round-trip times, and the individual frame presentation latency was not measured.

| Process memory (MiB) | RSS | PSS | Private resident | Swap |
|---|---:|---:|---:|---:|
| Before stress | 58.37 | 24.04 | 20.88 | 0 |
| Round 1 complete | 61.93 | 27.41 | 24.08 | 0 |
| Round 2 complete | 62.27 | 27.74 | 24.42 | 0 |
| Round 3 and expiry complete | 62.29 | 27.77 | 24.44 | 0 |
| Five-second idle after stress | 62.29 | 27.77 | 24.44 | 0 |

Process CPU counters advanced by zero ticks during both the two-second pre-test idle sample and the five-second post-test idle sample. Total process CPU increased by 39 ticks across the test. PSS grew 3.73 MiB overall and changed by just 0.03 MiB from the second to third round. This live stress observation covers the Intel session and short-term memory behavior. Longer soak, physical pointer interaction with action buttons and AMD hardware verification remain open.

## Native notification daemon · 18 December 2026

Added the opt-in `--app notification-daemon` process. It registers the freedesktop notification interface on native GDBus, claims the session name without queuing or replacement, and listens on its own GLib context. A bounded wake-socket handoff carries the current notification and generation-bound action intents between the worker and the native GUI. The existing single-card design uses the current `notifications.toml` and theme. Positive timeouts use one-shot monotonic deadlines, the default is five seconds, zero and critical notices have no automatic expiration, and there is no polling. Replacement, supersession, dismissal, explicit closure, default and button actions, resident actions, RGB/RGBA image hints, local file paths and themed icons are implemented. The service advertises body text, static icons and actions. Body markup, sound, activation tokens and notification history remain optional future work.

**Compile and simulated verification** — Offline locked formatting, all-target check, strict Clippy, release build and configuration validation passed. All 143 ordinary tests, two Intel Mesa surfaceless render tests, three private MPRIS tests and the private notification protocol test passed. The private bus test exercised real D-Bus methods, positive IDs, stable replacement IDs, supersession, expiry, explicit close, dismissal and action signals, RGB and premultiplied RGBA pixels, stale dismissal rejection, canceled old deadlines, critical persistence and unknown-ID errors. The initial fixture configuration lacked its required listen entry and was corrected before the passing run.

**Live Intel observation on a private bus** — A second daemon was refused ownership. The isolated `hyprshell-notifications-private-test` overlay rendered through Intel UHD OpenGL ES 3.2 at 356×152 with an action row. Replacing its notification kept the same compositor layer and resized it to 356×118. Closing the notification removed the layer, and the daemon continued answering D-Bus capability calls. The test ended its own process. Production notification ownership and startup were preserved. Actual user clicks, AMD rendering, multi-output and zero-output recovery, and the production cutover remain open.

## Live utility shortcuts · 18 December 2026

Left-clicking the live bar's Wi-Fi, Bluetooth and volume buttons dispatches `kitty -e nmtui`, `blueman-manager` and `pavucontrol` respectively. An on-demand worker waits for each child outside the GUI loop and reports launch or exit failures. Demo button actions remain local. All four executables resolved in the Intel laptop's existing PATH.

**Verification** — Offline locked formatting, all-target check, strict Clippy, release build and configuration validation passed. All 142 ordinary tests passed, including the reference command mapping and existing utility-button scene tests. Both Intel Mesa surfaceless tests and all three private MPRIS tests passed. Live clicks and external application window presentation await desktop verification.

## Live media visibility and browser filtering · 18 December 2026

The live bar now omits the media module when its selected player closes or no eligible player is playing or paused. This removes the label, width and click target on every output. Stopped players retain event subscriptions and automatically become eligible when playback resumes. Paused music keeps its resume control. Discovery filters recognized Firefox, Chromium and other browser service names before allocating proxies or applying the eight-player limit. The simulated bar retains its existing empty-state label. The private MPRIS fixture now exports an independently playing Firefox instance alongside the music player, with lifecycle checks for stop, resume, disappearance and return.

**Verification** — Offline locked formatting, all-target check, strict Clippy, release build and configuration validation passed with the pinned toolchain. The initial sandbox run passed 139 ordinary tests and failed two existing Unix socket IPC tests. With local socket access, all 141 ordinary tests passed, along with both Intel Mesa surfaceless render tests and all three private MPRIS tests. Firefox received zero metadata and position requests in each private run, including when the music player disappeared. The round-trip and seek tests retained their expected property-call counts. The live desktop bar has not been restarted for visual verification.

## Intel live-bar memory spot check · 18 December 2026

Read-only inspection of the running `./target/release/shell-lab --app live-bar` process (PID 16332) on the Intel laptop found 64,320 KiB RSS (62.81 MiB), 28,231 KiB PSS (27.57 MiB), 24,152 KiB private resident memory (23.59 MiB), and zero swap. The largest library mappings were libLLVM.so.23.1 (15,564 KiB RSS) and libgallium-26.3.2-arch1.1.so (14,972 KiB RSS). Together they accounted for 30,536 KiB RSS (29.82 MiB), compared with 132,232 KiB (129.13 MiB) in yesterday's AMD mapping sample. Anonymous memory was 18,472 KiB, including a 10,460 KiB heap. This is a running-process spot check with unmatched display configurations and workloads. GPU allocations and long-term memory trends remain unmeasured.

## End-of-day memory spot check · Rev 0.2-dev16 · 17 December 2026

The user reported approximately 170 MB for the running live bar. Read-only /proc inspection of PID 72645 on the AMD dual-output desktop found 175,976 KiB RSS (171.85 MiB), 46,262 KiB PSS (45.18 MiB), 32,084 KiB private resident memory (31.33 MiB), and zero swap. The largest resident mappings were libLLVM.so.23.1 (96,168 KiB RSS) and libgallium-26.3.2-arch1.1.so (36,064 KiB RSS). Most of their pages were shared. Anonymous memory was 24,084 KiB, including 12,000 KiB heap. A subsequent three-sample, 20-second observation remained at 171.93 MiB RSS, 45.25 MiB PSS and 31.41 MiB private resident memory. This is a short process-memory spot check, not a matched benchmark or proof of leak absence. GPU allocations are outside this measurement.

The user asked to leave the media label blank when Tauon is closed. Defer to tomorrow as requested; no runtime change was made.

## End-of-day checkpoint · Rev 0.2-dev16 · 17 December 2026

The user supplied a screenshot of the Python and Rust bars stacked on the AMD desktop and confirmed the bars are now almost exact visual clones. Earlier user tests confirmed MPRIS song-change animation matches the Python bar, external track updates are faster, utility hover spacing looks good and tray color controls are accepted. The user chose to retain Tauon and complete the other desktop services before considering a native music player. The deferred design is in ROADMAP.md at Git revision e4b27a8.

**Final verification** — the corrected `./test.sh --offscreen --mpris` passed on pinned Rust 1.90.0 with project-local caches: formatting, locked all-target check, strict Clippy, locked release build, config validation, 140 ordinary tests, two separate offscreen pixel tests and three separate private MPRIS tests. The ignored control tests require the fixture marker and the test script no longer executes all ignored tests together. The earlier actual Tauon offscreen render is recorded under dev15. No live playback controls were sent by these end-of-day tests. Cargo dependency versions are unchanged.

**Remaining live verification** — interactive Tauon seeking and long-running position accuracy, cross-monitor workspace clicks, other player behavior, hotplug and zero-output recovery, matched performance measurements and soak tests. At that checkpoint the tray colors were functional, while actual tray items, notification daemon, Wi-Fi/Bluetooth/volume utility integration, wallpaper and power actions were pending. The 18 December entries record the later service integrations. Preserve the approved Rev 0.1 checklist as its historical sign-off record.

## Rev 0.2-dev16 · Monospaced media label · 17 December 2026

The user requested the more generous MPRIS character spacing visible in the Python bar. The Python CSS requests JetBrains Mono at 18 px, which Fontconfig resolves to Noto Sans Mono on this machine; the Rust label had been rendered with proportional fallback metrics. Added top-level media_font and media_font_size overrides in bar.toml, set to Noto Sans Mono and 18. Measurement, ellipsis and paint use the same resolved media font. Historical demo fixtures and the user's tray color choice remain intact.

Locked release build, strict Clippy, formatting, configuration validation, 140 ordinary tests and the three private MPRIS regression tests passed. The new scene test verifies the selected media font for sizing, truncation and paint. AMD dual-output live traces and cropped captures show the new monospaced title on both bars. No dependency changes.

The user chose a native Rust music-player backend direction with a simple album-grouped list, cover pane, bottom playback controls and resume state. The architecture and audio quality considerations are recorded in ROADMAP.md at Git revision e4b27a8; playback backend implementation remains separate from this font fix.

## Rev 0.2-dev15 · Live media artwork and position · 17 December 2026

Read-only inspection of the installed Tauon player's MPRIS interface found a local JPEG artwork URL, a typed track ID, duration, Position, Rate 1.0 and CanSeek true. The live media dropdown now displays local album art, elapsed time, duration and a progress/seek slider. Position is anchored on relevant service changes and explicit panel opening, then advanced locally while playing and corrected on Seeked signals. The playing, open media panel schedules local one-second redraws. There is no recurring service polling. Seeking uses the displayed track ID and revalidates the current owner/track, committing a pointer drag on release. The image worker handles local file artwork with a track-aware texture key, bounded read-only decode and a fallback glyph. Remote artwork is not fetched.

**Build and simulated evidence** — locked all-target check, strict Clippy, formatting, release build and configuration validation passed on Rust 1.90.0. 139 ordinary tests passed. All three private MPRIS tests passed. The playback round-trip counted one initial GetAll and seven Position reads for the explicit playback/track events, with no repeated reads while idle. The position fixture verified initial position, artwork changes, external Seeked, a successful SetPosition, and rejection of a stale-track seek. It counted one initial GetAll, five event-triggered Position reads and exactly one SetPosition. Both existing Mesa surfaceless pixel regressions and the new media panel render passed.

**Actual player data / offscreen evidence** — the media panel renderer consumed the real Tauon MPRIS reading and decoded its album cover read-only. The 460×224 capture shows the cover, title, artist, elapsed time, duration, seek slider and playback buttons. The private-player panel also rendered successfully, requiring one GetAll, one Position read and zero seeks. Captures are retained in ignored target/dev15-media-test. No actual playback control was sent to Tauon; live dropdown input, position drift and seeking still need user verification on the desktop.

**Proposed follow-up** — evaluate MPD or a separate native Rust music player for next-track and playlist ownership. No player backend or new dependencies were added.

## Rev 0.2-dev14 · Tray icon color modes · 17 December 2026

Added [tray] icon_color in config/bar.toml with original (default), monochrome (theme foreground) and accent (theme accent). The optional popup [tray] section may specify its own mode. Single-tone icons use the chosen color directly; multitone icons retain their light/dark detail against the theme background. The original image and alpha mask are preserved, and theme/config reloads reuse the cached texture. Actual system tray provider integration is still pending; the supplied icons are simulated.

**Build and simulated checks** — Rust 1.90.0 locked all-target check, strict Clippy, formatting, locked release build and config validation passed. 136 ordinary tests passed, including mode parsing, theme colors and unchanged hit geometry. Both private MPRIS tests and both Mesa surfaceless pixel tests passed. The tint pixel test verified alpha preservation, color and contrast, restoration of original pixels and texture reuse.

**Live AMD evidence** — isolated non-reserving dev14 bars on DP-1 and DP-2 reloaded original, monochrome, accent and original sequentially. Cropped compositor captures verified the Mail icon's three appearances, preserving the envelope pictogram. The test config was restored to original after the run and the shipped setting defaults to original. The user can choose their preferred mode during ordinary live reload.

## Rev 0.2-dev13 · Python song-title animation · 17 December 2026

Ported the active animation_step and update_mpris_labels behavior from ~/.config/hyprbar-building/mpris.py. The Python algorithm uses a 10 ms GLib timeout and replaces the old title with the growing prefix of the new title until the longer string is exhausted. Rust reproduces that character sequence using finite monotonic deadlines in the existing event loop. All output bars use one sampled title. An interrupted track change starts from the mixed string currently displayed. Startup, paused/resumed and absent-player states retain their immediate behavior, and the media panel reflects current metadata without the bar's transition. Theme animation_ms = 0 disables the animation. No periodic D-Bus reads are introduced.

**Build and simulated evidence** — Rust 1.90.0 locked all-target check, strict Clippy, formatting, locked release build and configuration validation passed. All 135 ordinary tests passed, including exact shorter/longer replacement sequences, Unicode, interruption, duplicate updates, common-prefix timing, title length limits, shared bar title and immediate panel metadata. Both private MPRIS regression tests passed. Mesa surfaceless EGL software-rendered pixel regression passed with llvmpipe. No new dependency versions.

**Live AMD evidence with private data** — the private test player exported a long original title, changed it to Café 月 - New song, then interrupted a later change with Final rapid-change title. Non-reserving dev13 bars rendered on DP-1 and DP-2. Cropped compositor captures on both outputs show the original title, identical mixed old/new text during the transition, the settled Unicode title and the settled interrupted change. Trace reported active=false at completion, with no further animated frame submissions during the final idle observation. The private fixture counted exactly one initial GetAll across the entire live GUI test. The user's real player was not controlled. Captures and the bounded visual-test script are inside the ignored target/dev13-animation-test directory. The user still needs to compare the visual timing with the Python bar during normal playback.

## Rev 0.2-dev12 · Utility hover spacing follow-up · 17 December 2026

The user confirmed visual parity with the Python bar and faster MPRIS updates than Python. They reported cramped utility icons and smaller hover brackets after experimenting with 25-pixel fixed widths. The fixed overrides compressed the 24-pixel hover glyph and brackets into the same width. Changed the three widths to auto and set their minimum to 30 logical pixels, matching the Python CSS. The existing hover growth and bracket size now have room to expand.

Configuration validation, strict Clippy and a focused scene test passed. The test confirms 30-pixel idle targets, larger hover targets, the configured 24-pixel glyph and brackets, and stable pointer hit testing. The user can confirm the appearance through live config reload.

## Rev 0.2-dev12 · Mirrored workspaces and utility icons · 17 December 2026

The user requested all live workspaces on both bars and the Python bar's Wi-Fi, Bluetooth and volume icons. The Python reference highlights the focused monitor's workspace on every bar. Dev12 mirrors the ordered regular workspace list, includes visible special indicators, and highlights the globally focused workspace. Cross-output labels use the existing validated workspace focus action. Live utility buttons use the same three private-use glyphs (U+F060A, U+F00AF and U+F057E) from the installed JetBrainsMono Nerd Font. Their measured bounds, hover styling and existing actions are preserved. The permanent demo retains its historical labels and target geometry.

**Build and simulated evidence** — formatting, strict Clippy, locked release build and configuration validation passed on Rust 1.90.0. 129 ordinary tests passed, including two-output workspace list, global focus, signed workspace IDs, special indicators, icon font measurement and hit targets. Both separate private MPRIS regression tests passed, including the single initial GetAll check. Offscreen test was not run.

**Live AMD evidence** — a 12-second non-reserving smoke test on the Radeon RX 9070 XT with DP-1 and DP-2 confirmed identical workspace snapshots containing 1, 2 and 3, with 2 active. Cropped compositor captures of each actual 2544×38 bar show 1 [2] 3 and all three intended utility glyphs beside the clock. The test used an isolated config and exited at the expected timeout. The captures are retained in ignored project-local test output. Cross-output click dispatch and changing the focused monitor during the new build remain unverified live. The utility icons are visual controls; system integration remains pending.

**Next requested work** — review the previous Python MPRIS title animation with the user.

## Rev 0.2-dev11 · Event-driven media and theme tuning · 17 December 2026

User observed the dev10 Rust bar lagged Tauon and Python-initiated track changes by about one second, while Rust-initiated changes were faster. The delay persisted with the Python bar closed. Review of the installed Python reference at ~/.config/hyprbar-building/mpris.py confirmed persistent GIO proxies, cached metadata, PropertiesChanged and NameOwnerChanged. Dev11 adopts those native event mechanisms in Rust, removing the two-second timer and subprocess calls. Hyprland workspace and window feeds already listen to the compositor event socket, with initial and event-triggered snapshots. Failure retries do not represent ordinary periodic service queries.

The user requested a 20 logical pixel base font size across shipped master themes and removal of the live media label's II prefix. Existing user bar configuration edits were preserved, and historical demo targets still pass.

**Simulated checks** — 127 ordinary tests passed. Two separate private MPRIS tests passed, including independently initiated track changes and player name disappearance/reappearance. The fixture counted exactly one initial GetAll through all track/control changes and 2.2 seconds idle. The other ignored test (offscreen rendering) was not run. Formatting, locked all-target check, strict Clippy, locked release build and configuration validation passed. No dependency changes. A ten-second AMD desktop smoke test with non-reserving test config discovered a playing player, submitted frames on DP-1 and DP-2, and ended at the expected timeout (124). Live Tauon latency and visual confirmation remain pending.

## Rev 0.2-dev10 · Initial live MPRIS controls · 17 December 2026

The opt-in live bar and its media panel now consume a Rust background feed for track title, artist, playback status and supported play/pause, next and previous actions. The worker uses bounded busctl calls and a two-second refresh interval, with a single queued action and a wake socket for the GUI loop. No new Cargo dependencies. Artwork, position, seek and live player testing remain open. Demo mode retains its existing behavior.

**Build evidence** — Rust 1.90.0, formatting, locked release compilation, strict Clippy across all targets and configuration validation passed. The three previously missing locked sources (serde_json, itoa, ryu) were fetched into an approved project-local Cargo cache. No package install or dependency upgrade was performed.

**Simulated evidence** — 127 ordinary unit tests passed, including the new live media scene test for real metadata, no-player display and capability-gated controls. Two existing IPC tests failed under the sandbox and passed with approved socket access. Two tests were ignored by the ordinary run. The separate ignored Rust media test passed against the private Python fixture, including the worker feed, play/pause, next/previous, artist and Unicode title. The fixture also verified player name removal and clean shutdown. The other ignored test (offscreen rendering) was not run.

**Live desktop evidence** — 12-second non-reserving live-bar smoke test on the AMD Radeon RX 9070 XT (OpenGL ES 3.2 Mesa 26.3.2) discovered an active playing MPRIS player and submitted frames for both DP-1 and DP-2. The timeout ended the run with status 124 as intended. The production config was preserved. The trace verifies discovery and frame submission. Visual appearance, live quick actions and panel buttons, player disappearance, multiple-player selection and monitor cycling remain open.

## Rev 0.2-dev9 · Private MPRIS fixture · 17 December 2026

Simulated check passed with `timeout -k 1s 8s python3 -IB tests/mpris_fixture.py`. Two connections on a private bus verified player discovery, paused and playing states, next and previous, Unicode titles, artist and name removal. The sandbox denied socket binding, so the successful run used approved execution outside it. Exit status was zero with clean shutdown. Signal delivery, Rust integration and desktop players remain untested. No Rust build was run.

## Monitor power-cycle observation

The user reported that the bar disappeared when the monitor was turned off and returned when the monitor came back. This covers the visible bar behavior during one monitor off/on test. The build, hardware and Wayland output events were unconfirmed. The all-outputs-off recovery check is still open.

## Rev 0.2-dev9 move an existing app window from the launcher · 17 December 2026

In the installed application launcher, Ctrl+Enter and Ctrl+click request a move of the selected app's most recently used matching window. The launcher reads its own regular workspace from Hyprland at activation. The shared window move path revalidates the target and destination, confirms the move, and focuses the window. With no matching window, the launcher stays open and displays the reason.

**Build and simulated checks** — Formatting, locked all-target check, strict Clippy, locked release build and config validation passed on Rust 1.90.0. Twenty-one focused tests passed, including shortcut routing, exact app matching, a launcher moved between workspaces, stale window rejection, website search and the demo GUI baseline. No dependency versions changed.

**Live Intel** — In an isolated Hyprland test, Ctrl+Enter moved the dedicated playground from workspace 2 to the launcher on workspace 1. The next launcher opened on workspace 1 and was sent to workspace 2 before selection. Ctrl+click moved the same playground to workspace 2. Compositor readback confirmed the original window address and focus after both moves. SQLite recorded two activations and the duplicate launch marker remained absent. The test stopped its dedicated playground after the checks.

**Single-pass retest** — After the two-pass harness made the workspace switch look like part of Ctrl+Enter, the keyboard test was repeated with one launcher on workspace 1. Hyprland confirmed the same playground moved from workspace 2 to workspace 1 and took focus. The launcher exited, no duplicate started, and SQLite recorded one activation.

**Live Intel memory spot check** — The user reported the full dev9 demo holding at roughly 60 MB on the Intel laptop. The RC2 reference was 62,340 KiB (60.9 MiB) RSS over 120 seconds with media paused. The dev9 sampling tool, duration and exact settings were unconfirmed. This spot check covers the simulated demo workload.

## Rev 0.2-dev8 launcher website history and shell apps · 17 December 2026

A leading slash opens website history. Typing a complete address after the slash offers to open it over HTTPS. The list filters as the user types and remembers addresses accepted by the default browser. Calculator, Timer, Theme Editor and Playground appear in the app list and use the same favorite, hide and usage ranking as installed applications.

**Build and simulated checks** — Formatting, locked all-target check, strict Clippy, locked release build, config validation, and 15 focused tests passed. Tests cover keyboard and pointer history rows, URL parsing and fuzzy search, existing-window matching, and the demo GUI baseline.

**Isolated integration** — An existing-format SQLite fixture kept its app record while the new history table was created. A project-local GIO handler received the HTTPS shorthand, explicit HTTP URL, and a recalled address. Reopening the launcher catalog preserved the order, and revisiting a URL moved it first without creating a duplicate. The calculator entry passed its standalone arguments to a test process and saved its launch count. The new behavior was exercised with fixtures. Live desktop coverage remains open.

## Rev 0.2-dev7 launcher search and activation · 17 December 2026

Installed application search now ranks fuzzy name and description matches. Favorites, hidden entries, and accepted launch or focus counts persist by desktop ID in project-local SQLite. Matched graphical entries focus the most recently used existing Hyprland window. The launcher also opens explicit HTTP(S) URLs, launches terminal entries through Kitty, resolves installed icon themes, and accepts an explicit read-only Firefox bookmark database.

**Build and simulated checks** — Formatting, locked all-target check, strict Clippy, locked release build, and config validation passed on Rust 1.90.0. Eleven focused tests passed, covering fuzzy ranking, icon and fallback paint commands, class matching, preference ordering, bookmark filtering, URL validation, Kitty quoting, and demo GUI baseline targets. The full suite was not rerun. No dependency versions changed.

**Isolated integration** — A project-local catalog and SQLite fixture verified favoriting across launches, hiding and restoring rows with their icons, and read-only bookmark import with an unchanged database and no WAL or SHM files. A Kitty fixture captured the exact desktop command arguments. An isolated GIO URI handler received both a typed URL and an imported bookmark URL. Real Kitty window rendering and a real Firefox profile were outside this pass.

**Live Intel** — The user found the test playground with `slc`, favorited it, and launched it. In the reuse pass, Enter dismissed the launcher and Hyprland focused the existing playground without creating a second window. SQLite contained the favorite and one accepted activation. The test stopped its dedicated playground after collecting evidence.

## Rev 0.2-dev6 installed application launcher · 17 December 2026

The opt-in `--app applications` lists visible installed graphical desktop entries and searches their names and descriptions. Selecting a row revalidates the desktop entry before launching it through GIO. The demo launcher and window switcher remain separate. Terminal entries, themed icons, and matching an already running application remain open. The new optional native path uses the existing system GIO library and already-pinned libloading.

**Build and simulated checks** — Rust 1.90.0 formatting, locked all-target check, strict Clippy, locked release build, and config validation passed. Seventeen focused tests passed for live application rows, description search, display text, and existing GUI behavior. The full suite was not rerun.

**Live Intel** — The installed catalog listed 27 graphical entries and rendered on Hyprland. An isolated catalog displayed only its visible test entry, excluding its Hidden, NoDisplay and Terminal entries. The user selected Shell Lab Launcher Check, GIO accepted the activation, and the launched playground rendered a frame. The user confirmed it opened. The test used a project-local desktop entry and did not activate third-party applications.

## Rev 0.2-dev5 picker workspace and row labels · 17 December 2026

The move destination now follows the window switcher's own Hyprland client record as the picker is sent between workspaces. At move activation, the switcher rereads its location before closing. Each result shows its workspace and application class beside its title, so duplicate titles can be distinguished. Special workspace destinations remain disabled.

**Build and simulated checks** — Rust 1.90.0 formatting, locked all-target check, strict Clippy, locked release build, and config validation passed. Thirteen focused tests passed, including picker identity, duplicate Kitty title with separate rendered workspace labels, preserved marks after a refresh, and the GUI baseline. No full-suite run or dependency changes.

**Live Intel** — A dedicated picker opened on workspace 1. Sending only that picker to workspaces 2 and 3 with follow disabled updated its reported destination from 1 to 2 to 3. Each update matched a fresh Hyprland client query. The test stopped only its dedicated picker. Group relocation after moving the picker was not rerun live in this pass. The user confirmed the updated behavior looked correct on their setup.

## Rev 0.2-dev5 live window list updates · 17 December 2026

The open picker now follows Hyprland client events. It keeps surviving rows in order, preserves the search text and marks by window identity, and clears a pending click if a row changes under the pointer. New windows appear without reopening the picker. Closing a window removes its mark. The picker freezes its list after a focus or move action has been selected.

**Build and simulated checks** — Rust 1.90.0 formatting, locked all-target check, strict Clippy, locked release build, and configuration validation passed. Twelve focused tests passed, covering event framing, row reconciliation and ID reuse, selection and mark preservation, existing window moves, workspace parsing, and GUI baseline targets. The full suite was not rerun. No dependencies changed.

**Live Intel** — Opened the dev5 picker with three windows. Starting a dedicated Shell Lab probe raised the displayed list to four, changing its title triggered another four-row refresh, and stopping the probe returned the list to three without reopening the picker. The picker rendered new frames after the updates. The test stopped its two Shell Lab processes only. Reconnect behavior was not exercised live.

## Rev 0.2-dev4 modifier clicks and group moves · 17 December 2026

Shift+click toggles individual window marks. Marks survive search changes, and the footer shows the number marked. Ctrl+click, Ctrl+Enter and the Move button act on the same marked group. With no marks, Ctrl+click moves the clicked row and Ctrl+Enter or the button moves the highlighted row. Plain clicks still focus the chosen window on its existing workspace.

**Build and simulated checks** — Formatting, locked all-target check, strict Clippy, locked release build, and config validation passed on Rust 1.90.0. Twenty focused tests passed, including modifier routing, marks across search changes, destination validation, and demo GUI regression checks.

**Live Intel** — A single Ctrl+click moved one window. In the corrected group build, Shift+click marked three windows on workspace 2 and toggled an additional row on and off. A group action from the picker on workspace 1 moved all three marked windows. Hyprland readback confirmed all three arrived with zero failures, and the picker exited successfully. The user confirmed the move behaved as expected.

## Rev 0.2-dev4 move a selected window · 17 December 2026

The live window switcher adds a Move to workspace button and Ctrl+Enter. The destination is the focused monitor's regular workspace when the picker opened. The switcher revalidates the selected window and destination before sending an explicit move-and-follow request. A window already on the destination workspace uses the existing focus action. Plain Enter and clicking a row keep their focus-only behavior. Special workspace setup and controls remain deferred.

**Build and simulated checks** — Rust 1.90.0 formatting, locked all-target check, strict Clippy, locked release build, and configuration validation passed. Four focused window switcher tests and the GUI baseline target test passed. These cover destination validation, named selector encoding, keyboard routing, recycled window addresses, and live search. The full suite was not rerun and no dependencies changed.

**Live Intel** — The isolated picker loaded four windows and rendered via Intel UHD on Hyprland 0.57.2. One selected window was moved from another workspace. The post-command client snapshot matched the intended destination, the picker exited with status 0, and the user confirmed the moved window took focus. No live multi-output or named destination test was run.

## Rev 0.2-dev3 window switcher · 17 December 2026

The opt-in `--app windows` uses the launcher layout to list focusable Hyprland windows from a snapshot taken when it opens. Search matches the title or application class. Click a row or press Enter to close the picker and focus the selected window after revalidating its identity. Escape dismisses the picker. The picker launches no applications, moves no windows, and retains no window titles on disk. The demo launcher still uses its original fixtures.

**Build and simulated checks** — Formatting, locked all-target check, strict Clippy, release build, and configuration validation passed with Rust 1.90.0. Nineteen focused tests passed, including client filtering and ordering, recycled address rejection, title and class search, launcher interaction, and GUI baseline checks. The full suite was not rerun.

**Live Intel** — On Hyprland 0.57.2, the isolated picker loaded four open windows and rendered via Intel UHD hardware OpenGL ES. A selection closed the picker, Hyprland returned a successful focus response, and the process exited with status 0. The user confirmed that selecting a window switched to the workspace where that window was already open. The existing live clock bar stayed running. Moving windows and refreshing the list while the picker is open remain future work.

## Rev 0.2-dev2 local clock · 17 December 2026

The opt-in live bar and its calendar use a shared local time and date reading. The bar refreshes at minute boundaries through an absolute realtime timer, and the calendar highlights today. The date toggle and month navigation still work. The graphical demo keeps the fixed Rev 0.1 reading. No dependencies changed.

**Build and simulated checks** — Rust 1.90.0 formatting, all-target check, strict Clippy, locked release build, and config validation passed. Eleven focused tests passed, covering fixed demo labels, midnight and noon, year rollover, current-day coloring, preserved month browsing, the minute deadline, the existing local alarm, and bar menus. The full suite was not rerun.

**Live Intel** — The isolated live bar matched the system date and time at launch and submitted new bar frames at the 1:46 PM and 1:47 PM minute boundaries. Opening the calendar and toggling the bar's date produced the expected action logs and frame submissions. The user confirmed that the live clock menu and the date and time displayed correctly. Clock jumps, suspend/resume, and midnight were not exercised live.

## Rev 0.2-dev1 workspace clicks · 17 December 2026

Left-clicking a regular workspace in the opt-in live bar now requests focus through Hyprland's Lua dispatcher. The worker checks the clicked output and workspace against its latest snapshot. It uses the compositor's workspace address where available. Active styling follows the workspace event after dispatch. Special workspace indicators and the simulated demo retain their existing behavior.

Rust 1.90.0 formatting, locked all-target checks, strict Clippy, locked release build, and config validation passed. Four focused workspace tests passed, including named address decoding, escaped dispatcher arguments, fragmented events and live hit targets. All five bar menu tests also passed. The full suite was not rerun.

On Hyprland 0.57.2 and Intel UHD, repeated bar clicks between workspaces 1 and 2 returned accepted focus replies, changed the active workspace, and rendered the new bar state. Named workspace selectors were tested in code. Named workspace clicks and switching across multiple outputs were not tested live. The user confirmed regular workspace clicks looked good and deferred special-workspace controls and music-player placement.

## Rev 0.2-dev1 live workspace bar · 17 December 2026

The opt-in `--app live-bar` reads Hyprland monitor and workspace snapshots with pinned serde_json and updates per-output labels from workspace and monitor events. It highlights the active workspace. Live labels have no click dispatch, and other modules still use demo data. Existing `--app bar` and `--demo` paths continue to show simulated workspaces.

**Build and simulated checks** — Rust 1.90.0 formatting, locked all-target check, strict Clippy, locked release build, and configuration validation passed. Three focused tests passed for decoding signed and named workspace IDs, fragmented event lines, and rendering active labels without mock hit targets. The decoding test covers the missing ID in an inactive special-workspace record found in the live JSON. The full suite was not rerun.

**Live Intel** — The isolated layer-shell bar rendered on HDMI-A-1 with Mesa Intel UHD, GLES 3.2. Trace showed active workspace updates and bar frame submissions as workspaces 1 through 5 became active. New workspace labels appeared as Hyprland created them. The user confirmed the live workspace bar appeared to work correctly on this setup. Multi-output behavior, hotplug, and reconnection remain unverified on hardware.

## Rev 0.2-dev1 · 17 December 2026

The user approved the RC2 GUI as Rev 0.1 and requested functional integration. Rev 0.2-dev1 adds opt-in monitor and workspace snapshots through the native Hyprland command socket. The commands return Hyprland's JSON and exit before opening Wayland surfaces. The graphical demo still uses its fixtures. No crate versions changed.

Formatting, locked all-target checks, strict Clippy, locked release build and configuration validation passed on Rust 1.90.0. Three isolated transport tests passed using Unix socket pairs outside the sandbox, which blocked socket timeouts. The tests cover both request paths, empty snapshots, signed workspace data, response limits, and invalid instance paths.

On the Intel Hyprland session, the debug build returned one monitor and two workspaces. Selected fields matched separate read-only `hyprctl -j` queries. Both release commands through run.sh returned the same entry counts. This checks native IPC rather than graphical workspace integration. Next add typed decoding and event handling for an opt-in bar.

## RC2 standalone playground compositor capture · 17 December 2026

Restarted the traced standalone playground and captured the same focused 731×685 window region in Hyprland at baseline, after Square, and after Alpha. The compositor captures show the left sample changing from a square labeled Square to a circle labeled Circle. The middle sample visibly dimmed and changed from Alpha 90% to Alpha 15%. The settled state passed on this standalone run. The user clarified that they expected the controls to change the whole playground. The controls intentionally change only their own sample cards. No full-demo failure is confirmed. Captures are retained locally outside the source archive.

## RC2 playground frame trace · 17 December 2026

Ran the standalone playground with SHELL_LAB_TRACE=1 under live Intel Hyprland. Round and Fade toggled the internal circle and faded flags and produced completed frame submissions through the end of each animation. Traced buffer sizes included 466×483 and 1019×778. The user still reported no visible change. The trace confirms input handling and client frame submission. It does not verify the pixels presented on screen. Compare before and after pixels from the live window to narrow down the rendering or presentation issue.

## RC2 Intel text and configuration reload · 17 December 2026

The user confirmed the long launcher and notification text looked fine on Intel. RC2 logged selection of the long multilingual launcher entry. Keyboard scrolling and focus alignment were not confirmed.

The demo used a separate config with bar reservation enabled at the user's request. Changing the open clock menu from offsets (0, 6) to (-120, 46) reloaded successfully and visibly moved the menu. A string in the integer offset was rejected and the user confirmed the menu held its position. Restoring the original offsets reloaded successfully. This covers the clock on one output.

RC2 logged Square, Alpha and Reset actions. A separate theme editor instance used the same isolated config. The isolated working theme changed and the demo reloaded it. Main configuration and bundled preset files matched their original contents. The user reported that the theme editor worked well. Revert and preset isolation were not individually confirmed. The user saw no visual change from Square or Alpha despite logged actions. Live playground feedback remains unresolved.

## RC2 continuation decision · 17 December 2026

The user approved moving forward with RC2 based on the Intel live results. AMD verification is deferred and does not block further development. AMD behavior remains unverified.

## RC2 Intel bar and idle test · 17 December 2026

Ran the full `long-text` demo on Intel UHD under Hyprland at 1920×1080, 120 Hz, scale 1. Used an isolated copy of the configuration with bar reservation disabled. The user confirmed the clock, media and tray menus stayed anchored and both clock and media right-click actions worked. The user also reported opening and closing the standalone playground previews successfully.

With media paused, process CPU counters did not advance and RSS held at 62,340 KiB (60.9 MiB) throughout the 120-second sample from /proc. This measures RC2 process CPU and RSS. GPU usage, compositor CPU, redraws, and wakeups were outside the measurement. Closing the playground ended the demo with status 0 after 399 seconds, and the user confirmed the RC2 bar disappeared.

The next live checks are launcher and notification text fit and hit targets, live offsets, output switching, and the matched AMD run when available.

## RC2 Intel smoke test · 17 December 2026

RC2 launched from the working tree with `./run.sh --app playground --debug-memory`. On the live Hyprland session, RC2 reported its first playground frame using Mesa Intel UHD Graphics (ICL GT1), OpenGL ES 3.2, and Mesa 26.3.2-arch1.1. The active output was 1920×1080 at 120 Hz and scale 1. This verifies standalone startup and hardware rendering. Input, bar and menu behavior, multi-output handling, steady-state performance, and AMD coverage remain open.

## RC2 promotion · 17 December 2026

RC2 is the working source as of 17 December 2026, following the user's initial pass and approval to promote it. The root RC2 binary passed configuration validation. Matched Intel and AMD live checks and profiling remain open.

## RC2 user feedback · 17 December 2026

The user reported that RC2 appears to be working fine. The report did not specify the machine, scenarios, or duration. Matched Intel and AMD checks and profiling remain open.

## RC2 verification · 17 December 2026

RC1 failed the all-target check with E0432 in src/bar_menu.rs. The module split moved Id out of the crate root. RC2 restores the shared u32 alias there and imports it in app. Rustfmt removed one extra blank line in calculator tests. The package and playground labels now identify RC2. Dependencies and shipped settings match dev18.

**Build** — Arch Linux, Rust 1.90.0, offline Cargo. Formatting, locked all-target check, strict Clippy, locked release build and config validation passed.

**Simulated tests** — All 93 ordinary release tests passed. The separate surfaceless GLES test passed. Forced Mesa llvmpipe comparisons against local dev18 matched byte for byte across 216 theme captures, three menu composites and 33 of 37 scenes. Only the playground title region differed in lab, after, samples and motion (raw RGBA x 312–467, y 648–658), consistent with the build label.

**Live review** — No matched Hyprland, physical GPU or profiling results were recorded during automated verification. Run the demo on Intel and AMD with matched settings for milestone acceptance.

## RC1 preparation · 17 December 2026

RC1 preparation reorganizes dev18 without changing the mock actions, layouts, widget calculations, configuration schema or renderer. The build label changes to 0.1-rc1. The entry point shrinks from 1,553 to 23 lines; the native application now has separate runtime, Wayland dispatch, surface, input and action modules. Calendar, media, tray, burst, calculator and timer panel methods move into individual modules. Calculator and timer models have distinct modules behind the same tools API. Mock fixtures and scenarios move out of the reducer; the demo is permanent. Large UI, mock and GLES test modules are separated from implementations.

Static checks compared 382 function blocks after normalizing only visibility, indentation, moved include paths and the build label; all 94 test definitions remain, including the ignored GLES test. 176 assets, config, fixtures, shaders, scripts, pinned toolchain and bundled theme index files are byte-identical to dev18. All literal Rust include paths resolve. Cargo.toml and Cargo.lock differ only in the shell package version. This is a source comparison, not compilation or behavioral proof.

The preparation environment lacked Cargo. RC1 subsequently failed compilation on Arch. See the RC2 results above.

## Dev18 · 17 December 2026

Launcher results, notification cards and media titles share measured wrapping. Artist and bar labels stay on one line. Truncation preserves whole graphemes. The bar and tray check the current pointer position on right-click. Left release checks the current scene against the original press. Fixed menu edges and all shipped settings are unchanged.

Rust 1.90.0 formatting, all-target check, strict Clippy, 93 unit tests, locked release build, config validation and the Mesa offscreen test passed. Added line-break, narrow-width and Unicode tests and rendered long launcher and notification examples. No live Hyprland or hardware result is implied.

## Dev17a · 17 December 2026

Long titles shifted the media menu in dev17. All three menus now use fixed bar edges on the clicked output. Media starts on the left, clock and tray on the right. The supplied tray offset is -150. Existing dev17 offsets still apply from the new edges. Change x_offset and y_offset in each menu TOML while open. Verify with a long title, workspace hover and date changes on both displays.

## Dev17 · 17 December 2026

The user approved dev16b as the theme editor baseline. The clock, media and tray now open as layer-shell overlays on the clicked bar’s output. Each has independent live X and Y offsets. Left-click toggles menus. Right-click switches date/time or playback. Notification defaults and all themes are unchanged.

The pinned Rust release build, formatting, strict Clippy, all-target checks, 90 tests, config validation and Mesa GLES offscreen test passed. Five menu tests cover button mapping, signed offsets, reservation, edge clamping, narrow outputs, reordered modules and config validation. Three offscreen composites model placement. The environment denied Unix socket creation, so no live compositor run was completed.

## Dev16b · 17 December 2026

Dev16a settings carried into other palettes. Dev16b makes theme.toml a complete active working copy. Browse and search 36 presets, edit in memory and Apply or Revert independently of Save As. Bundled names are protected and custom replacement requires explicit confirmation. Each preset includes its own border gradient, font, size and opacity. Per-app overrides remain separate.

The Rust 1.90.0 locked release build, formatting, all-target checks, strict Clippy, 85 tests, config validation and Mesa GLES offscreen test passed. The capture run checked both border endpoints across 216 renders (six scenes per preset). Tests cover search, isolation, working-copy activation, reopening without a source preset, file conflicts and overwrite confirmation. Live Hyprland checks remain open.

## Dev16a · 17 December 2026

The user reported unexpected color cycling and controls trapping focus in dev16. Color assignments now stay selected. Swatches link palette entries, while RGBA and hex edits affect the selected assignment alone. Edit palette returns to named colors. Installed font search, size and opacity menus replace text entry. Clicking away cancels unfinished input.

Rust 1.90.0 locked release build, formatting, all-target checks, strict Clippy, 82 tests, config validation and separate Mesa GLES rendering passed. Tests cover repeated selection, isolated colors, restore, palette mode, switching controls, canceling edits and selecting menu values. Live Hyprland verification remains open.

## Dev16 · 17 December 2026

The standalone Rust theme editor reads local TOML on launch. It previews palette colors, shared roles and master typography. Palette save, new file creation, shared settings and activation are separate operations. Changes to per-app files remain outside the editor. The user confirmed dev15 spacing and hover movement at the shipped defaults.

Rust 1.90.0 locked release build, formatting, all-target checks, strict Clippy, 80 tests, config validation and separate offscreen Mesa GLES rendering passed. Six editor tests cover stale files, invalid configurations, duplicate names, read-only targets, draft confirmation, comment preservation, independent saves and reopen behavior. Live Hyprland testing remains open.

## Dev15 · 17 December 2026

Auto-width buttons now expand for visible brackets. Hovered and selected workspaces share one 22 px bold state. WiFi, BT and volume use the same emphasis on hover. The shipped bar.toml enables this behavior. Older configs retain their settings. Optional `--debug-memory` logs Unix time, elapsed seconds and RSS at one-minute intervals while the loop runs.

Rust 1.90.0 locked release build, formatting, all-target checks, strict Clippy, 74 tests, config validation and a separate offscreen GLES test passed. A standalone Linux probe read RSS and suppressed an early repeat. Live Hyprland pointer behavior and a timed overnight dev15 run remain open.

## Dev14 · 16 December 2026

The bar now uses the current mock artist and title. Automatic sizing uses available space and preserves the click target across pause. The media popup wraps measured titles to a second line when possible. The bar and tray popup each have independent icon size, padding and gap controls. Dev13 themes were reported working.

Locked release tests, formatting, strict Clippy, all-target checks, config validation and the offscreen Mesa GLES render passed. Live Intel and AMD testing remains open.

- [ ] Run ./run.sh --demo --scenario long-text on both systems. Check the complete title, pause twice near its right edge and try a running timer.
- [ ] Edit max_title_chars and the media width limit while playing. Check both outputs.
- [ ] Change each tray independently and verify the menu still opens at its icon in the crowded scenario.

## Dev13 · 16 December 2026

Added named shared color palettes, per-app overrides, separate background opacity, gradient and bar interaction colors, and file watching for config/themes. Existing literal colors remain supported. The default remains Gruvbox.

The locked release build, formatting, strict Clippy, all-target checks, 71 unit tests and separate offscreen Mesa GLES test passed. The test run captured Power, Media and the hovered bar in all four palettes. Default renders for those three views matched dev12 pixel for pixel. A temporary config passed with each shipped selector, a new custom file, a local override and the complete dev12 config. Missing files, malformed colors and missing references were rejected. Direct writes and atomic rename events passed inotify tests. Live Hyprland testing is pending.


## Dev12 · 16 December 2026

The timer module displays the active countdown, running stopwatch and armed local alarm together. Click the large display on any tab for direct entry. Countdown presets and adjustment buttons remain. The one-shot alarm uses a real local deadline and a shell notification. It is visual only, cannot wake a machine and ends with the session. Calculator behavior is unchanged.

Rust 1.90.0 locked release, formatting, all-target checks, strict Clippy, 67 unit tests, 13 TOML files and a separate Mesa software GLES test passed. Tests cover local time resolution, Linux timerfd expiry, input validation, all three statuses with the utility closed and alarm dismissal. Live Hyprland verification remains open.


## Dev11 · 16 December 2026

Added launcher-only Calculator and a Timer window with countdown, stopwatch, laps and alarm controls. Active and paused countdowns appear in the configurable timer module. Completion uses the shell's mock notification surface. Alarm scheduling, audible alerts, persistence, suspend guarantees and external services are deferred.

Rust 1.90.0 locked release, formatting, all-target checks, strict Clippy, 62 unit tests, all 13 configuration files and the separate software GLES readback test passed. Coverage includes calculator recovery, delayed countdown wakeups, hidden stopwatch behavior, launcher aliases, timer expiry and dismissal. See docs/captures in the Rust archive. Hyprland and physical GPU testing remain pending.


## Dev10 · 16 December 2026

The native renderer now supports independent corners on frames and images. Nested rectangular viewports crop geometry, UVs and pointer targets together. The shared row and column solver handles min/max sizes, capped fill redistribution and overconstraint. The bar exposes per-module limits. Keyboard traversal uses action identities, supports reverse navigation, and confines focus to an open tray menu. Disabled controls omit hit and traversal targets. Existing TOML files still work.

The locked Rust 1.90.0 release build, formatting, all-target check, strict Clippy, 58 unit tests, all eleven TOML files and one separate offscreen GLES test passed. Mesa llvmpipe rendered the samples. Pixel assertions cover asymmetric corners, gradient framing and intersecting viewports at 1.5×. The original dev4c target fixture remains unchanged. Software rendering does not establish GPU performance. This host denied Unix domain socket creation, so Wayland and Hyprland checks remain open.


See the [RC2 review](RC2_REVIEW.md) and archived checklist for GUI progress. Real-service checks remain deferred until GUI approval. References to GTK/GDK and old revision numbers describe the Python baseline or superseded planning, not the native Rust implementation. Rev 0.1 GUI checks are in REV_0.1.md.

Regression procedures in the project packet (KNOWN_ISSUES_AND_FIXES.md) · Feature scope in Hyprland-Shell-Plan.md at Git revision e4b27a8

Add one row per deployed behavior during the source audit. Record the build, observed result and evidence before marking a pass.

| ID | Acceptance check | Rust status |
|---|---|---|
| M1 | No migrated or duplicate bars after disconnect | Pending |
| M2 | Wake and delayed enumeration converge | Pending |
| M3 | Empty registry works at launch | Pending |
| M4 | Independent hide and correct reserved space | Pending live check, see B4 |
| N1 | Single notification surface and no backlog | Private and live Intel layer checks passed, including 1,083-request stress run |
| N2 | Correct replacement and close IDs | Private protocol and live stress tests passed, 633 exact close signals |
| P1 | Matched renderer benchmarks | Pending |
| Q1 | Responsive overnight with zero outputs | Pending |
| Q2 | Stable load and recovery | Pending |
| L1 | Mixed list, favorites, hiding, ranking, direct URLs and bookmarks | Pending |
| W1 | Per-monitor static wallpaper restore and failed-image recovery | Pending |

## Uploaded Python reference

Letters identify files in SOURCE.md. Numbers after the letter in the source column are original line numbers. These expectations come from reading code. Record live observations separately.

| ID | Source | Exercise | Expected behavior | Rust |
|---|---|---|---|---|
| B1 | B 182–241,395–409 | Start on two outputs | One topbar each, top/left/right 8 px margins, 30 px size request, automatic reservation in production only | Pending |
| B2 | B 83–171 | Change focused display, open and move windows | Both bars show all reported workspaces sorted numerically, focused workspace bracketed and styled. No workspace click handler | Pending |
| B3 | B 419–546,598–611 | Hotplug and replace same connector object | Initial sync then 750 ms GDK debounce, intersect names, remove stale bars, timers and labels before recreation | Pending |
| B4 | B 49–80,551–581 | Send toggle twice to /tmp/hyprbar-control.sock | Focused bar hides then presents. Same object retains state, newly created bar starts visible | Pending |
| B5 | B 283–300 | Cross noon and a date boundary | Date then 12-hour time, e.g. 1/03/2027 and 12:00 PM, immediate then every 60 s | Pending |
| B6 | B 340–386 | Hover and leave each glyph | Brackets appear and clear | Pending |
| B7 | B 371–386 | Click network | kitty -e nmtui | Native NetworkManager menu accepted by user; Kitty/nmtui fallback wired |
| B8 | B 371–386 | Click Bluetooth | blueman-manager | Native Blueman menu accepted by user; manager fallback wired |
| B9 | B 371–386 | Click volume | pavucontrol | Native volume, mute and output dropdown implemented; pavucontrol available; read-only live discovery passed, control changes pending |
| P2 | P 46–57,269–320 | Start Firefox and two players, change playback, quit selected player | Ignore Firefox, prefer playing, newly playing takes over, retain on pause, fall back on loss | Pending |
| P3 | P 103–155,201–216 | Change to shorter title, then missing title | Comma-joined artists followed by space-dash-space and title, overwrite one character per 10 ms on all bars, clear if no title | Pending |
| P4 | P 218–238 | Click media left, middle, right | PlayPause, Previous, Next respectively | Pending |
| N3 | N 309–362,483–531 | Send long body and summary | Single top-right surface inset 20 px, body above summary, truncate each after 25 characters plus ... | Live placement and frame submission passed, uses approved Rust wrapped text layout; long live text check pending |
| N4 | N 117–257,290–308 | Send conflicting image hints then no icon | Prefer image-data/image_data/icon_data, then image-path/image_path, then file or theme icon. Hide absent image. Test RGB and RGBA | Raw RGB/RGBA and hint precedence verified on private bus, live raw render submitted; local file and theme icon visual check pending |
| N5 | N 106–114,365–384 | Replace before expiry | Old generation cannot close replacement. Positive timeout in ms, -1 gives 5 s, 0 persists | Private protocol and deadline tests passed |
| N6 | N 89–114,319–328,408–452,547 | Observe NotificationClosed | Expired 1, left click 2, explicit close 3, superseded 4 | Private protocol test verified all four reasons via typed intents, actual pointer click pending |
| N7 | N 388–415 | Query capabilities and close unknown ID | Empty capability list, no duplicate close signal | Uses actual capabilities and standard unknown-ID error, private protocol test passed |
| L2 | L 110–167 | Duplicate names across folders, malformed entry | Scan system then user applications, first case-insensitive name wins, skip malformed. No explicit sort | Pending |
| L3 | L 282–406 | Open, type mixed case, clear | Initially populate list, substring match names, reset selection to first result | Pending |
| L4 | L 210–279,309–318,438–455 | Arrow past ends under stationary pointer, move mouse | Clamp, scroll selection into view, motion changes selection | Pending |
| L5 | L 175–199,412–436 | Click or Return, keypad or ISO Enter, then repeat without matches | Split quoted Exec, drop tokens starting %, spawn and close. Empty Enter launches nothing | Pending |
| L6 | L 15–23,412–417 | Reactivate then Escape | Present existing active window then close. Verify initial typing focus live | Pending |
| W2 | W 20–72 | Reopen on another workspace | Move existing WallpaperPick.desktop window to current workspace and present | Pending |
| W3 | W 90–93,125–232 | Open with WebP thumbnails | Unsorted Thumbs filenames map to same-name originals, five columns, 150×100 requests, GdkPixbuf decoding | Pending |
| W4 | W 202–205,266–295 | Navigate with keyboard then move pointer, Escape | Suppress incidental hover until pointer moves, restore focus on hover, Escape closes | Pending |
| W5 | W 138–147 | Select twice | Python stays open and calls awww img with random 2 s transition at 60 fps, no output selector. static backend was previously proposed; confirm later | Pending |
| C1 | C 33–77,126–179 | Reopen clock and wait one minute | Single active background clock top left, 12-hour time and long weekday/date | Pending scope |
| H1 | H 27–36,65–121,166–172 | Inspect mocked actions only, Escape | Poweroff and reboot through systemctl, third invokes hyprshutdown, Escape dismisses | Pending scope |

## Rev 0.1-dev1 • GUI subset
| Check | Evidence | Still open |
|---|---|---|
| Mock actions and hit regions | Unit tested radius, reset, margin and module reordering at four widths | Physical input and resize |
| Theme and bar | Rejected malformed color and duplicate group, detected atomic rename with inotify | End-to-end reload under Hyprland |
| Text and shapes | Both views read back from Mesa EGL pbuffer, transparent corners and bright pixels checked, atlas and shaped label counts stable on repeat | Hardware, display alpha and font fallback on Arch |
| Output lifecycle | Compiled Wayland path | Live M1–M4 and no-output soak |

All earlier parity gates remain open. See README.md for live checks.

## Rev 0.1-dev2
- Dev1 field report from user — correct placement and working live configuration, windows under the bar, workspace spacing too wide, sample clicks logged without an obvious visual change.
- Dev2 compiled with the locked dependencies. Five nonvisual tests passed, including all four switches and preview close buttons. One Mesa EGL readback test passed for all six views with over 1,000 changed pixels per interactive sample.
- Pending on Hyprland — check the visible changes, separate preview lifetimes, reservation on both displays, config reload, scale and monitor events. No desktop actions wired.

## Rev 0.1-dev3
- Dev2 field report — user liked the mock views and reported about 50 MB of memory usage. Measurement method and workload unspecified. Square and Alpha still showed no visible change. Search intentionally inactive.
- Nine tests passed for configuration inheritance, invalid edits, zero-duration animation, editor saves, mock controls, module order, grid and pointer layout. A separate surfaceless Mesa readback test passed with six views and before/after playground samples.
- Pending on Arch — verify editor reload across seven files, layer placement and transitions, visible playground updates, fractional scaling, multiple outputs, Intel/AMD memory and idle cost. Dev2 remains the fallback.

## Rev 0.1-dev3a
- All four previews hide × by default. Tests cover absent labels and hit targets plus enabled close actions. Ten unit tests and the separate Mesa offscreen readback passed.
- Check live on Hyprland by toggling show_close in one preview, then closing a focused normal window with Super+C and the notification overlay with its playground switch.

## Rev 0.1-dev4
- Tested automatic and fixed media widths through two clicks at the same right edge, narrow WiFi paint and hit bounds, independent colors, measured bracket space and invalid TOML. All 13 unit tests passed.
- Mesa software EGL readback passed. Compare docs/captures/bar.png and wifi.png. Live pointer behavior, font selection and fractional scaling remain to be checked on Arch.

## Rev 0.1-dev4a
- The new utility button test checks hover, press, click, pointer departure and unchanged hit regions on all three shortcuts. All 14 unit tests and the separate offscreen Mesa test passed. Live Hyprland input remains unverified.

## Rev 0.1-dev4b
- Fifteen unit tests passed, including solid fallback and malformed color checks. The separate Mesa offscreen test verified horizontal and vertical border endpoint pixels. See bar.png and vertical.png in docs/captures. Live Hyprland and hardware GPU testing pending.

## Rev 0.1-dev4c
- Sixteen unit tests passed, including partial overrides and shared defaults. Mesa offscreen readback checked gradient endpoints for all six surfaces and a vertical bar. Live Hyprland decoration and placement remain unverified.

## Rev 0.1-dev5
- Release build, locked check, rustfmt, strict Clippy, 22 unit tests, all seven TOML files and a separate diagnostic offscreen test passed. New tests exercise row and column sizing, grids, overlay geometry, alternate snapshot data, repeated close, affected surfaces and dev4c pointer targets.
- Compared dev4c and dev5 raw RGBA outputs under the same Mesa llvmpipe GLES 3.2 and fonts. Bar, WiFi hover, vertical bar, launcher, wallpaper, notification and power captures are identical. Both 780×560 playground captures differ only in the build label at x 313–466 and y 47–57, top-left origin.
- tests/dev4c-targets.txt stores 48 reference lists in view order. Six surfaces, four sizes and two title/close combinations use the same deterministic bar measurement. This checks geometry and action identity independently of installed fonts.
- A headless compositor could not create a Unix socket in the build environment. No live input, GPU performance or Hyprland results are claimed. On Arch, test preview toggles and window closes, hover and press states, media right-edge clicks, resizing and live config reload while a selection is active.

## Rev 0.1-dev6
- User confirmed dev5 looked unchanged. Recorded as visual feedback only.
- Formatting, locked check, strict Clippy, release build, seven TOML files, 29 unit tests and Mesa llvmpipe offscreen readback passed. The XKB test loads a US map from a descriptor positioned at EOF and exercises modifiers and repeat. Search tests include mixed case, Unicode edits, empty results, focus loss, paging, resize, reopening and original app identity after filtering.
- See docs/captures/filtered.png, empty.png and scrolled.png. The seven prior offscreen captures outside the playground matched dev5 byte-for-byte. No hardware or live input claim. Unix socket creation was denied here. Run the launcher check in the Rust README on Arch.

## Rev 0.1-dev7 · 2026-12-16

32 unit tests and one separate Mesa llvmpipe GLES test passed. Formatting, strict Clippy, locked release build and all seven config checks passed. Dev6 TOML also passed unchanged. Tests exercised grid resizing, partial rows, rapid page requests, cache reuse, eviction, reloading and missing files. See docs/captures for offscreen output. Live Wayland and hardware measurements remain open. The mock gallery uses fixed sample paths. Real application icons, wallpaper restore and notification hints remain deferred.

## Rev 0.1-dev8 · 2026-12-16

Dev7 laptop review found two wallpaper highlights. Mouse movement and clicks now update the keyboard cursor. A stationary pointer cannot tint a second tile. The new regression test checks the rendered scene after switching inputs and paging. All 33 unit tests and offscreen GLES passed. Live Hyprland retest pending.

Added calendar navigation, media transport and seeking, tray menus and mock volume, six power actions, single dismissal and replayable notification bursts. Added stable configurable identities, floating resize handling and an optional Lua example. No dependency changes.

40 unit tests, one separate offscreen GLES test, strict Clippy, rustfmt, locked release build and eleven TOML files passed. The Lua example produced nine entries against a stub. No live compositor or target GPU was available.

The calendar exposed a full shaping-cache reset during repeat draws. Eviction now removes one old entry. Repeated GLES readback, image eviction, all eight switches, layout identity validation, calendar bounds, menu placement, missing metadata and deadline cleanup are covered. Retained dev4c hit-region comparisons for the legacy bar, launcher and gallery. The changed lab, notifications and power targets use current behavior checks. Test mouse handoff, focus loss, overlays, compositor sizing and GPU use on both systems. The dev7 Intel observation was 61.7 MiB RSS with all previews and up to 1.1% CPU during scrolling. Dev8 performance is unmeasured.

## Rev 0.1-dev8a · 2026-12-16

Dev8 on the Intel laptop produced about four intermittent unresponsive warnings. One dialog named hyprshell.media. Wait restored responsiveness. Dismissing a burst card coincided with one incident. Repeated burst clicks alone did not reproduce it. Workspace switching is a possible trigger.

Dev8a limits each surface to one outstanding frame callback. Hidden surfaces can accumulate a single redraw request while other surfaces continue. The client requests EGL swap interval zero on Wayland, honors suspension when advertised and dispatches queued events after rendering. Media progress ticks no longer redraw bars. No TOML or dependency changes.

43 unit tests and the separate Mesa offscreen GLES test passed. The scheduling tests simulated a withheld media callback for 100 bar and burst updates, suspension and resumption, and stale callbacks after reopening. Live Hyprland reproduction is still pending.

## Rev 0.1-dev9 · 2026-12-16

Dev8a desktop report on the Ryzen 7800X3D and Radeon RX 9070 XT. Both displays worked. Disabling one display left the other usable with no duplicate bar observed. Reconnect, suspend, zero outputs and exact scaling still need separate checks.

Three playground tabs, shared transitions, animated burst cards, keyboard tray navigation, seven mock scenarios and optional layout, input and render diagnostics. Preserved dev8a per-surface pacing and the locked dependency versions.

51 unit tests, one Mesa llvmpipe GLES readback test, formatting, strict Clippy, locked release build and validation of all eleven TOML files passed. Live dev9 behavior on both Arch systems is pending.

The dev8a Intel user retest had no recurrence. All 1,142 logged frame starts completed. The first playground frame was 533.92 ms. The subsequent median was 0.47 ms. This is historical client timing. No dev9 hardware comparison yet.

Dev9 tests cover zero-duration and elapsed motion, end-of-run idle, 100 burst replacements with timers cleared, empty and crowded states, tray navigation, sample wheel limits and diagnostic hit safety. See docs/captures in the source archive for actual offscreen samples. The build host denies Unix socket creation. Test real input, suspension, workspace switching and output lifecycle on Arch.

## Dev9 pre-RC audit - 2026-12-16

All ten mock views accounted for. Existing release tests passed (51 plus one offscreen GLES test). Invalid module rejected and repair accepted at startup. Independent corners, nested clipping, sizing constraints, cross-control focus and matched live checks remain open. See the [RC2 review](RC2_REVIEW.md) and archived checklist. Documentation only.
