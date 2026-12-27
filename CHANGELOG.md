# Changelog

## File guide · 27 December 2026

Added a [file-by-file guide](docs/FILE_GUIDE.md) with examples of how user actions reach the renderer and desktop services. Recorded the focus on refinement and testing.

## Home resident shell · 27 December 2026

Added `--app live-shell`, session-local window requests and a combined-host fixture. The startup helper defaults to the combined process. Added `restart.sh --stop` and `restart.sh separate` for rebuilds and fallback. Rebuilt and switched the home desktop to one process with both displays and services verified. [Results](FEATURES.md#home-resident-shell--27-december-2026)

Documented class-based Hyprland rules for the combined host, including the home focus exceptions for Calculator, Timer and Theme. Updated the launcher, wallpaper and power keybind examples. [Window rules](README.md#hyprland-window-rules)

## Home playback and launcher follow-up · 27 December 2026

Aligned the bar’s progress redraw with the cached playback clock. Verified physical launcher copy and paste and Spotify seeking with the user. Processed pending GLib cleanup between tray registration retries. Replaced a fixed notification fixture delay with a bounded layer check and added repeatable MPRIS bursts. [Results](FEATURES.md#home-playback-and-launcher-follow-up--27-december-2026)

## Home desktop controls and Spotify timing · 27 December 2026

Checked the installed tray menus on both displays, the physical USB output, a one-shot alarm and live Spotify playback. Recorded a transient gap of up to 1.924 seconds between reported position and the displayed label. [Results](FEATURES.md#home-desktop-controls-and-spotify-timing--27-december-2026)

## Tray menu faults and owner replacement · 27 December 2026

Verified menu timeout fallback, malformed reply handling and removal of an open popup on owner loss. A replacement tray item registered once and received the next click. [Results](FEATURES.md#tray-menu-faults-and-owner-replacement--27-december-2026)

## MPRIS burst and delayed player · 27 December 2026

Added a private player test for 6,000 signals and a delayed position request. Verified two-output rendering during the delay, timeout recovery and idle property counts. [Results](FEATURES.md#mpris-burst-and-delayed-player--27-december-2026)

## Private PipeWire restart · 27 December 2026

Added an isolated audio recovery fixture with two virtual sinks. Verified loss and rediscovery on both AMD displays and tested volume and mute controls after restart in a separate build. [Results](FEATURES.md#private-pipewire-restart--27-december-2026)

## Desktop launcher clipboard · 27 December 2026

Verified Ctrl+C and Ctrl+V with targeted shortcuts on the secondary monitor. The test URL was available while the launcher was open and disappeared after exit. [Desktop results](FEATURES.md#desktop-launcher-clipboard--27-december-2026)

## Isolated shell process recovery · 27 December 2026

Added repeatable Hyprland tests for restarting a private bar after two forced exits and a private notification daemon after a forced exit with an active card. Verified both displays, duplicate launch handling, D-Bus ownership and layer cleanup. [Results](FEATURES.md#isolated-shell-process-recovery--27-december-2026)

## Seek slider after release · 27 December 2026

Fixed the brief jump back to the old position in the media dropdown and native music player. The slider and elapsed time hold the requested position while awaiting confirmation, with a 750 ms timeout. [Frame trace and regression checks](FEATURES.md#seek-slider-after-release--27-december-2026)

## Private notification stress · 27 December 2026

Added a repeatable private stress mode and isolated the live notification fixture from the resident instance. Verified 29,241 requests and 17,091 close signals in a five-minute AMD run, plus private bus recovery. [Results](FEATURES.md#notification-stress-and-service-recovery--27-december-2026)

## Dual-output tray, audio and alarm · 27 December 2026

Verified the synthetic tray menu on both AMD outputs, virtual sink controls and a one-shot alarm with Timer closed. Recorded a resident resource snapshot and the private audio fixture's default-output handling. [Test results](FEATURES.md#dual-output-tray-audio-and-alarm--27-december-2026)

## Media controls and notification fallback · 26 December 2026

Verified seek release, elapsed time and recovery after player loss in an isolated media panel. Checked live audio discovery. Recorded the user's decision to allow Dunst activation during a Rust daemon outage. [Test details](FEATURES.md#media-seeking-and-player-recovery--26-december-2026)

## Home startup verification · 26 December 2026

Verified repeat startup, loaded bindings, Rust service ownership, tray registration and top reservations on both home outputs. Recorded the remaining Dunst activation risk and clipboard checks. [Desktop observations](FEATURES.md#home-startup-and-service-ownership--26-december-2026)

## Launcher clipboard · 26 December 2026

Added Ctrl+C to copy the query and Ctrl+V to paste plain text in the installed launcher, simulated launcher and window switcher. Wayland transfers run through the event loop. Pasting a URL updates results and waits for an explicit launch action. [Verification](FEATURES.md#launcher-clipboard--26-december-2026)

## Draft and playback reload checks · 26 December 2026

Verified unsaved theme edits, conflict handling and playback continuity across valid and rejected configuration changes. The isolated editor retained its draft and the player kept its track and decoder. [Test details](FEATURES.md#draft-and-playback-continuity-during-reload--26-december-2026)

## Gradient editing and layout review · 26 December 2026

The theme editor now displays, restores and saves endpoints in either supported gradient table. With no shared gradient it shows No border gradient and removes the endpoint controls. Documented layout settings that have no effect in specific views. [Verification](FEATURES.md#gradient-editing-and-layout-review--26-december-2026).

## Concurrent configuration edits · 26 December 2026

The loader checks its inputs again before accepting a candidate. The editor coordinates saves with a directory lock and verifies the displaced file after an atomic exchange. A late conflict restores the outside edit when possible and reports the recovery path if another writer intervenes. New presets retain exclusive creation. [Verification and limits](FEATURES.md#concurrent-configuration-edits--26-december-2026).

## Standalone configuration reload · 26 December 2026

The shell now follows a replacement config directory and drops obsolete watches. The editor and music player report reload errors and recovery in the terminal. Verified nine standalone windows on AMD Hyprland, including Calculator recovery after a directory swap. See the [verification ledger](FEATURES.md#standalone-configuration-reload-and-directory-replacement--26-december-2026).

## Shell documentation review · 26 December 2026

Reconciled the [hardening checklist](shell_refinement_and_hardening.md) with the day's changes. Moved the AMD timing comparison and laptop follow-up into the [launcher guide](docs/LAUNCHER.md). Updated the release planning references and recorded the Git location of the approved RC2 checklist. Documentation only.

## Theme draft validation · 26 December 2026

The preview uses the same bar validation as Apply. A size that exceeds the available bar height now shows the required height and retains the last valid preview.

## Shared music theme and bar color sources · 26 December 2026

The music window now uses the shared theme for the scene, font and title animation. The Bar effects panel identifies which setting supplies each text, accent and background color.

## Configuration audit · 26 December 2026

Documented configuration ownership, defaults, override precedence, editor publication and reload behavior. Verified all current presets and last-good reload behavior on isolated demo surfaces. Corrected the README's bar text offset and added the missing view entries. See the [audit](docs/CONFIGURATION_AUDIT.md).

## Compact tray hover sizing · 26 December 2026

Live tray items now use the utility hover size and bracket reservation setting. With reservation disabled, the hovered icon expands and shifts its neighbors to make room. The user approved this behavior and the shell checklist records the result.

## Live tray hover effects · 26 December 2026

Each live tray icon now uses the theme editor's bar hover and pressed effects. Bracket styles reserve space per icon so hovering keeps neighboring targets and menu anchors steady. Tinted icons use the hover text color while highlighted.

## Hover background and preset restoration · 26 December 2026

Added Background and No fill under Bar effects → Hover. The editor now distinguishes shared hover text from bar overrides. Renamed Revert to Reload saved and added Reset to preset for restoring the named preset in the preview before applying.

## Theme editor color copy and paste · 26 December 2026

Added Copy and Paste beside the hex field. Copy captures the selected RGBA value for reuse across assignments, palette swatches and bar effects during the editor session.

## Bar effects · 26 December 2026

Added independent style, text and accent controls for active workspaces and hover in the theme editor. The optional theme overrides support five bracket pairs, no brackets, underline, overline, outline, filled background, pill and text only. Use bar defaults clears the draft overrides. See the [verification ledger](FEATURES.md).

## Theme editor bar preview · 26 December 2026

The editor now shows workspace and utility samples in normal, hovered, selected and pressed states. The samples share the bar's styling and resolve local overrides against the draft palette. Verified both displays with isolated theme reloads and restoration. See the [verification ledger](FEATURES.md).

## Session handoff · 26 December 2026

Recorded the theme preview work and [laptop timing follow-up](docs/LAUNCHER.md#work-laptop-follow-up). Updated the original release audit with the decision to keep music independent and defer file-manager work. Documentation only.

## Launcher startup improvements · 26 December 2026

Overlapped font and catalog discovery with graphics setup. Added a versioned icon lookup cache with automatic directory validation, manual rebuild and private atomic publication. The launcher can display its search field while the catalog loads. Verified a 59.60 ms median warm presentation on AMD and a responsive first frame during a locked SQLite read. See [desktop results and laptop follow-up](docs/LAUNCHER.md#desktop-measurements).

## Launcher startup profiling · 26 December 2026

Added `--profile-startup` to the installed launcher, simulated launcher and window switcher. Records setup, catalog, probe counts, SQLite, graphics, font, glyph and first-swap costs. Optional Wayland feedback identifies the first presented frame even when the first submission is discarded. Added a repeatable live runner and [desktop measurements](docs/LAUNCHER.md#desktop-measurements). All 187 ordinary tests passed.

## Single-instance shell utilities · 26 December 2026

Added session-scoped single-instance launches. Opening a running shell utility moves its existing window to the active regular workspace and focuses it. Both Timer commands and the live power menu reuse the resident bar when available. Verified nine utility windows across workspaces and repeated service starts. See [verification details](FEATURES.md).

## Spotify notification follow-up · 26 December 2026

Removed the native Spotify Skip action and coordinated its song notice with the bar's artwork notification. The daemon displays a text fallback after one second if the bar has yet to supply a card. Verified the live artwork and standard-height card on DP-2. See [verification details](FEATURES.md).

## Spotify and theme preview · 26 December 2026

Read Spotify's unsigned track duration and validate string track IDs for seeking. The live bar fetches selected Spotify covers from i.scdn.co through bounded HTTPS requests using optional system curl. The media dropdown and track notification share decoded artwork. Set `SHELL_LAB_NO_SPOTIFY_ART=1` to disable remote covers. The theme editor preview now uses the bar's Wi-Fi, Bluetooth and volume glyphs and font.

The locked release build, 184 ordinary tests, four private MPRIS checks, private notification protocol and four offscreen checks passed. A separate live Spotify render verified the cover texture and seek control on AMD. See the [verification ledger](FEATURES.md) for the corrective reruns and remaining live checks.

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

Record eight patch inspections and eight pending findings in the application/library pair. Continue COSMIC Files.

## PCManFM-Qt initial review · 22 December 2026

Record six patch inspections and five defensive application findings. Continue libfm-qt.

## libarchive research follow-up · 22 December 2026

Record eight patch/test inspections and five new defensive archive qualification requirements. Resume PCManFM-Qt/libfm-qt.

## UDisks2 research follow-up · 22 December 2026

Record eleven public patch inspections and six new defensive mount lifecycle/device discovery findings. Resume libarchive.

## libfm research follow-up · 22 December 2026

Record eight libfm patch inspections and six new defensive findings. Resume UDisks2.

## Caja research follow-up · 22 December 2026

Record ten additional Caja patch inspections and six new findings, retaining overlapping Nautilus/Nemo/GVfs references. Resume libfm.

## Nemo research follow-up · 22 December 2026

Record nine pinned Nemo fixes with seven new finding IDs. Resume Caja.

## Thunar research follow-up · 22 December 2026

Record the seven handoff candidates and related verification, intermediate-file and conflict-policy follow-ups. Add eight finding records. Resume Nemo/Caja comparison.

## Nautilus research checkpoints · 22 December 2026

Restore all 18 pinned public histories on the home PC and verify commit counts. Record 17 additional Nautilus patch inspections and 12 new findings with exact revision links and gate mapping. Resume Thunar next.

## GVfs audit follow-up · 22 December 2026

Record the remaining named GVfs audit candidates and watcher-thread predecessor, consolidating 24 findings across 30 reviewed patches. No backend changes or test execution.

## File-manager research continuation · 22 December 2026

Consolidate the 28 GIO and 21 GVfs findings with existing rsync/KDE and master gate requirements. Retrieve the original pinned GVfs history on the home PC and inspect 21 additional public patches. Record new mechanisms, fixture requirements and the Nautilus handoff. No backend changes or test execution.

## File-manager bulk tree workload completion · 22 December 2026

Record all 483,000 synthetic source files passing the experimental tree workload and same-mount retained rehash, with unchanged drive error counters. Reconcile the home and work validation documents, preserving master G0/G1 blockers and later qualification gates. Post-remount tree review remains pending. Locked offline all-target checks for both crates passed after the synchronization.

## File-manager copy-v1 endurance completion · 22 December 2026

Record the completed eight-hour 970 EVO copy-only endurance PASS, 22,747 verified operations, health deltas and successful clean remount. All retained cases passed independent post-remount read-back. The next tree quick qualification passed and bulk testing began.

## Preliminary file-manager tree qualification · 22 December 2026

Add the isolated experimental new-name tree-copy path, deterministic independent bulk-tree verifier, retained read-back and a gated home-drive transition helper. Local 48-case copy regression, five tree quick fixtures and 1,000-file bulk case passed. The next drive workload started after the previous endurance result, clean-remount verification and five-case drive tree qualification passed. No automatic interrupted-tree recovery yet.

## File-manager drive-health tracking · 21 December 2026

Record the designated SSD SMART and filesystem-health baseline during the active copy-v1 soak. Add before/after, remount and unexpected-error health evidence to the testing protocol, with timestamped counter comparisons and kernel error correlation.

## Standalone file-manager testing rounds · 21 December 2026

Document progressive reliability tests for large file collections and durable per-run evidence, including failure, replay and read-back history. Record the start of the user-authorized eight-hour 970 EVO retain-all run; completion and clean-remount read-back remain pending.

## Standalone file-manager home-PC quick qualification · 21 December 2026

Verify the pinned backend and independent verifier on the AMD home PC. Locked release build, strict Clippy, verifier qualification and all 48 deterministic cases passed on each of the repository ext4 filesystem and Samsung 970 EVO ext4 test drive. Retain the synthetic drive fixtures and record the exact drive identity and run IDs for the planned endurance test. No backend code change or package installation was required.
## Copy-v1 review · 22 December 2026

Record the deferred public file manager CLI proposal for automation and agent workflows.

Record mandatory evidence-based technical sign-off for file manager integration and release; permit parallel isolated native GUI development after research.

Synchronize upstream research status and record the next-session handoff after GLib/GIO checkpoint 6.

Record GLib/GIO Trash lifecycle and local filesystem error findings UP-GIO025–28.

Record GLib/GIO filesystem monitoring and event delivery review UP-GIO020–24.

Record GLib/GIO cancellation and bounded-copy findings UP-GIO016–19.

Record GLib/GIO synchronization and durability findings UP-GIO013–15.

Record GLib/GIO deeper I/O error and asynchronous completion review UP-GIO009–12.

Add consolidated KIO/Dolphin coverage index and advance deeper research queue to GLib/GIO.

Record Dolphin preview, queue scaling and pending selection review UP-DOL015–18.

Record Dolphin background scan, status event and test isolation findings UP-DOL010–14.

Record Dolphin clipboard and asynchronous selection findings UP-DOL006–09.

Add Dolphin application checkpoint with six reviewed changes and five proposed regression families.

Record KIO worker/capability review UP-KIO017–20 and preserve remaining research candidates.

Record KIO batch scheduling, completion, cancellation and replacement review UP-KIO013–16.

Continue KIO deeper defect review with five source findings, gate mappings and remaining batch/worker candidates.

Consolidate all 35 rsync findings by gate, link current qualification work and complete the ten-topic review tracker.

Record rsync upstream regression source mappings UP-RS035 and advance topic tracker.

Record rsync filesystem and mount identity review UP-RS033–34 and advance topic tracker.

Record rsync directory lifecycle review UP-RS031–32 and advance topic tracker.

Record rsync permission and metadata review UP-RS027–30 and advance topic tracker.

Record rsync temporary-file cleanup review UP-RS024–26 and advance topic tracker.

Record rsync symlink and recursive traversal review UP-RS021–23 and advance topic tracker.

Record rsync destination containment review UP-RS019–20 and advance topic tracker.

Record rsync source validation review UP-RS018 and update topic tracker.

Add rsync topic tracker and descriptor lifecycle review, UP-RS017.

Extend rsync research with five coverage families for source read errors, traversal, list completeness, checksum allocation and worker namespace authority. Add worker-boundary G1 qualification requirement.

Retrieve all seven outstanding upstream histories from the audit and record fixed revisions, counts and review scope in the expanded 18-repository research inventory.

Deepen rsync history review with ten selected patches, seven proposed regression families and pinned-runtime applicability, retaining remaining candidates for the next batch.

Audit initial upstream collection, correct UP-LFM001 gate, add UP-RS003–04 and UP-NEMO005, and record remaining research gaps.

Continue upstream defect collection with libarchive. Record four reviewed patches and proposed G8 extraction regressions, conditional on archive support entering scope. No dependency change.

Continue upstream defect collection with UDisks2. Record four reviewed patches for mount-point races, failed-mount cleanup, cancellation reporting and private-mount safety. Mark formatting as out of product scope.

Continue upstream defect collection with PCManFM/libfm. Record six reviewed patches and proposed coverage for partial move cleanup, cut/paste failure, active-file cancellation, progress and Trash semantics. Resume remaining candidates from the checkpoint.

Continue upstream defect collection with Caja, adding four source findings and cross-project deduplication notes for Trash and eject behavior.

Continue historical collection with Nemo, recording five reviewed patches and four proposed regression families.

Continue historical collection with Thunar, documenting verification-mode evaluation and four other fixture families.

Continue defect collection with Nautilus. Record ten reviewed patches and nine proposed coverage refinements, including the cancellation cleanup revert.

Continue historical defect collection with GVfs, recording six source findings and proposed regression families.

Continue upstream defect collection with GLib/GIO, adding eight reviewed source changes and fixture proposals with gate mappings. Preserve remaining KIO and rsync candidates.

Continue upstream defect collection with KIO. Record seven source findings, gate mapping and follow-up candidates. Preserve the partial rsync review for later continuation.

Add the file-manager maintenance and dependency qualification guide, including proposed review cadence, release compatibility and rollback procedures.

Start resumable upstream defect collection in `file-manager/upstream-defects/`. Record rsync history scope, pinned revision, two reviewed changes and proposed regression variants.

Add incremental folder comparison and update planning to the design, operation contract and master validation plan. Specify per-item comparison outcomes, preservation rules and regression cases for repeated folder copies with small additions.

Document the upstream defect-history review process and its integration into qualification and post-release maintenance. Add source inventory and coverage-record requirements.

Record public KIO, Nautilus, GIO, Ubuntu and rsync test references. Expand planned endurance workloads with rotating seeds, coverage accounting and multi-day qualification targets tied to the existing gates.

Tighten the proposed G0 and G1 exit criteria. Define shared cleanup decisions, fault confirmation, two recovery checks and planned AR09–16 cases. This follow-up changes documentation only.

Add the [master validation plan](file-manager/MASTER-VALIDATION.md) with 272 scenario mappings, gate dependencies, recovery inventories and eight proposed regression cases. Document acceptance of an impossible journal transition, distinguish historical completion from current file availability and record a 32-copy local soak and readback. Qualification remains open. No engine changes.

Record three open findings involving cancellation after source loss, cleanup of unrelated staging entries and changes before durable commit. Correct the interpretation of E05–E07 journal fault coverage. See the [verification ledger](FEATURES.md) for the synthetic probes and expected recovery behavior.

## Shell robustness review · 22 December 2026

Accept serial libtest output in the playback helper parent-death check. Bound SQLite helper lifetime, drain output during large SQL writes and report missing helpers by name. Report unavailable music metadata tools and show failed bar utility launches through the notification service. Simplify dedicated tray and tooltip entry lookup. All 183 ordinary release tests passed with one test thread, and the isolated notification protocol passed including the new utility notice. Release build and configuration validation passed. Both laptop services restarted and their Hyprland layers were verified. Record the pre-restart memory observation in [FEATURES.md](FEATURES.md).

## Standalone file-manager implementation review · 21 December 2026

Make copy-v1 oracle checks exact for journal reasons, terminal verdicts and declared filesystem inventories. Replace unchecked staging identity lookup and scope persisted worker identities to their kernel boot. Preserve unresolved recovery objects and retain the existing single-file no-replace milestone. Local qualification and retain-all read-back passed; home-drive qualification remains pending.

## Standalone file-manager copy milestone · 21 December 2026

Add a separate locked Rust single-file copy engine, independent Python verifier, durable operation journal, process supervisor, fixture-driven quick suite, bounded soak and read-back/replay tools. Initial laptop tests pass 48 deterministic cases, verifier and capability sabotage controls, and 978 copies across seven principal seeded runs. The home-drive overnight verification and expanded filesystem operations remain pending. Instructions are in [HOME-TEST-RUNBOOK.md](file-manager/HOME-TEST-RUNBOOK.md).

## Media playback vertical alignment · 21 December 2026

Apply an independent downward offset to the Material playback glyphs, equivalent to two logical pixels at the 18-pixel media font size. The title’s existing vertical offset, horizontal spacing and click geometry are preserved. All 182 ordinary tests passed and a live paused capture confirmed alignment within half a pixel.

## Media playback icon refinement · 21 December 2026

Use the selected Material play and rectangular pause glyphs at 115% of the media size. Separate the icon from the title by two measured media-font spaces, reducing the gap only when a narrow fixed module width requires it. Both states retain a common slot and stable hit geometry. All 182 ordinary tests, release build and config validation passed. The live bar restarted and displayed the new playing indicator and spacing.

## MPRIS bar playback glyphs · 21 December 2026

Replace the Unicode play triangle and Roman numeral pause marker with the matching Font Awesome play and pause glyphs, rendered through JetBrainsMono Nerd Font Propo. The glyphs use 90% of the media text size and share a reserved width to preserve title alignment and click geometry during playback transitions. All 182 ordinary tests passed, the release build and configuration validation passed, and the bar restarted successfully. No active player was available for live glyph review.

## Calculator expression and result layout · 21 December 2026

Show the full entered calculation across the upper left of the calculator and align the live value or completed result to the right using measured text. Group earlier sums or differences where needed for the existing left-to-right evaluation order. Long results fit the available display width and ordinary keypad targets retain their positions. All 182 ordinary tests, four separate Intel GLES rendering checks and release/configuration validation passed.

## Calculator cancellation precision · 21 December 2026

Normalize addition and subtraction residuals within the floating-point precision of the operands. Continuous entry of 0.1 + 0.2 − 0.3 now displays zero. Scientific notation for legitimate tiny values and existing left-to-right calculations remain available. All 180 ordinary regression tests, release build and configuration validation passed.

## Charcoal custom theme · 21 December 2026

Add a monochrome Charcoal preset with near-black frames, charcoal panels, silver text and gray border styling. The existing binary validates the complete preset in an isolated configuration. The theme editor discovers it on open.

## Utility glyph hover and bar menu dismissal · 21 December 2026

Use the proportional Nerd Font face for utility glyph measurement and rendering so the wide Wi-Fi symbol fits with its hover brackets. Keep anchored bar menus visible during pointer movement and dismiss them on outside clicks. A temporary transparent input surface consumes a desktop dismissal click and releases immediately after the menu closes. Clicks on other bar modules retain their normal actions. All 180 ordinary tests passed. Live Intel capture shows the complete hovered Wi-Fi glyph, and the clock survived pointer departure and closed on a desktop click. The user reported the revised behavior looked good during interactive review.

## Font glyphs for dedicated bar controls · 21 December 2026

Use Font Awesome Wi-Fi and volume glyphs with the Material Bluetooth glyph in the live bar, rendered through the JetBrainsMono Nerd Font text path. Preserve native menu actions and tooltips, with muted, low, medium and high volume glyphs following the cached output state. The Wi-Fi and Bluetooth glyphs are fixed symbols. Set utility_glyphs = false in bar.toml to restore native service artwork. General tray items retain their images. All 179 ordinary tests passed outside the restricted sandbox, the release build and configuration validation passed, and a live Intel compositor capture shows the new glyphs. Both resident services restarted successfully.

## Laptop current-source build and restart · 21 December 2026

Rebuilt Rev 0.2-dev16 from commit `016156c` on the laptop after launching the updated checkout with the previous binary, which rejected the new scaling configuration. The user confirmed the shell was running. Both resident service logs confirm successful startup on Intel graphics. Fresh-login verification of the delayed startup remains pending.

## Laptop login startup investigation · 21 December 2026

Recorded the reported login failure and the matching Wayland output registry errors in both resident services. Updated the laptop's local startup.lua with a direct startup command after a 1500 ms one-shot timer. Lua and shell syntax checks and a simulated startup callback passed. Fresh-login verification remains pending on the laptop. The home PC's direct startup was reported working by the user.

## Music notification artwork and typography · 18 December 2026

Send the available embedded cover through the desktop notification image-path hint after bounded artwork extraction. Give artist and title matching foreground text size and font on separate lines in music notifications and the media dropdown. All 191 combined checks passed, including artwork delivery and fallback, equal text styling and the previous notification behavior. Restarted the home shell and restored the resident player's playback.

## Song-change music notifications · 18 December 2026

Send artist and title through the active desktop notification daemon on initial playback and song changes, including resident playback with the music window closed. Use asynchronous delivery and the daemon's default timeout, and suppress duplicate notices on pause, resume, seek, volume changes and repeat of the current song. All 191 combined checks passed, including delivery to the private native notification service.

## Live shuffle correction · 18 December 2026

Apply shuffle immediately during playback, preserve the current audio stream and position, use the same randomized order for Next, Previous and EOF, and restore library order from the current track when disabled. Persist the shuffled traversal and migrate older randomized path lists without losing the resume track. All 191 combined checks passed, including six-track silent playback and restoration in a fresh worker.

## Music footer redesign and animated track title · 18 December 2026

Implement the approved icon-only two-row footer with separate transport, repeat-current-track, shuffle and live volume on the left, artist/title and a wide seekable progress bar on the right, and elapsed time at its end. Reuse the 10 ms media/notification text replacement for track changes. Persist the repeat preference and support MPRIS LoopStatus for current-track repeat. All 191 combined checks passed, including actual silent repeat and queue advancement.

## Stop orphaned music helpers · 18 December 2026

Bind playback and artwork FFmpeg processes to the spawning player's lifetime using Linux parent-death SIGKILL and a pre-exec parent identity check. Both ordinary termination and forced kill removed the actual FFmpeg process and audio stream in isolated live tests. All 191 combined checks passed.

## Simplified music library and live volume · 18 December 2026

Remove queue and playlist management from the music interface. Play the current library or filtered results from the selected track, follow playback with the highlighted row, and show artist and title, progress, transport and volume in the footer. Apply both music volume sliders during dragging, merge outstanding updates and protect the saved volume against the initial PipeWire mixer restore. All 190 combined checks passed, plus a repeated isolated AMD music-window lifecycle check. Existing named playlist data remains in the local database.

## Music volume and resident playback controls · 18 December 2026

Add individual music volume sliders to the player and media dropdown, synchronize native stream volume with PulseAudio mixer changes, and persist the chosen volume. Add Quit for the resident music player and retain the artist and track title with a small playback status icon when paused. All 191 combined checks passed, including actual silent-stream volume changes through MPRIS and pactl, volume retention after resume and track changes, and media dropdown Quit dispatch.

## Native music playback and MPRIS integration · 18 December 2026

Use the existing FFmpeg PulseAudio output for local playback, queue advancement, seeking and embedded artwork. Publish MPRIS playback state, retain music when the library window closes, and persist the resume position. Prefer playing Spotify in the media bar. All 191 combined checks passed, including silent 44.1 and 48 kHz audio streams and simulated Spotify switching. An isolated AMD live window verified background playback, pause and reopen.

## Per-application proportional scaling · 18 December 2026

Add independent 0.5–2.0 scale settings for every application, with separate music and theme editor settings in playground.toml. Scale scene paint, input targets, window and layer geometry together, and resize mapped floating windows on reload. Default 1.0 preserves existing appearance. All 190 combined checks passed, plus isolated AMD dual-output bar and wallpaper window scaling and reload verification.

## Full wallpaper preview cache · 18 December 2026

Use the corrected Thumbs directory, preload the full live picker catalog in bounded batches, retain preview textures while scrolling, and remove the wallpaper count and routine apply-status footer. All 187 regression checks passed. An isolated AMD picker cached all 436 home previews in approximately half a second.

## Focused monitor bar visibility · 18 December 2026

Add `--toggle-bar` for Super+B while windowed gaming. Destroy and recreate the focused monitor's layer surface and keep the resident bar and other outputs active. All 186 regression checks passed, plus an isolated AMD dual-output live toggle test. The user confirmed the shortcut works at home.

## Reliability round 3 — helper and worker failures · 18 December 2026

Bound awww submission time and cancel/reap the client on picker shutdown, retain image placeholders after loader failures, discard poisoned snapshot and intent exchanges, and document native ABI and resource lifetime contracts. All 185 combined checks passed on the home PC, including three AMD offscreen render checks and seven private service checks. Record the remaining home Hyprland autostart and hotkey tasks in the roadmap.

## Reliability round 2 — EGL failure handling · 18 December 2026

Propagate EGL and renderer initialization failures as diagnostics, clean up partial resources, recreate failed surfaces with bounded backoff, rebuild the shared context after context loss, and invalidate stale frame/surface events. Persistent standalone and shared-context failures exit cleanly. All 181 combined regression checks and nine isolated live EGL fault scenarios passed.

## Reliability round 1 — session-bus recovery · 18 December 2026

Replace shared bus connections with private connections for native tray, notifications and timer delivery. Retry interrupted MPRIS, tray and notification connections, reset stale snapshots and preserve action identity across bus restarts. Add the combined private recovery fixture and interruptible worker shutdown. All 180 executed regression checks passed.

## Launcher name alignment and icon spacing · 18 December 2026

Left-align app names and add live-reloading `icon_text_padding` to launcher.toml. All 171 ordinary release tests passed.

## Optional launcher descriptions · 18 December 2026

Add `show_descriptions` to launcher.toml, defaulting to true. Disabling it gives application names the full available text width while preserving description search. All 171 ordinary release tests passed.

## Filtered music queues, shuffle and scrolling · 18 December 2026

Prepare playback queues from the current search or playlist with the selected starting track, persist shuffle and the queue cursor, and add a draggable scrollbar. Keep album artwork in the planned MPRIS media dropdown. Audio playback remains deferred. All 179 executed regression checks passed.

## Compact music player and cached library import · 18 December 2026

Replace the selection-artwork pane and large sidebar with compact playlist tabs and artist/title/duration rows. Add right-click track and playlist actions. Persist the imported track index in separate SQLite storage and refresh new, changed and missing files in a background worker. Import the actual 2,743-track laptop collection; cached reopen 17 ms and unchanged-library refresh 2.45 s. All 178 regression checks passed, plus actual collection import and refresh and an isolated Intel layout check.

## Laptop shell checkpoint and native music library · 18 December 2026

Synchronize active docs for the user's accepted laptop shell, deferred consolidation and remaining clipboard, home PC and hardware verification. Start the standalone native music player with directory-grouped library search, selected-track metadata and artwork, persistent named playlists and ordered queue, rename/remove/reorder, and last-selection restoration. Add its launcher entry and music guide. Audio and MPRIS ownership remain deferred. All 177 executed regression checks passed, and the isolated Intel window rendered the local collection.

## Configurable tray tooltip offsets · 18 December 2026

Expose independent live-reloading tooltip X and Y offsets in tray.toml, defaulting to 0 and 6 logical pixels. Preserve existing direct tray menu placement and validate signed values. All 176 executed regression checks passed.

## Native tray tooltips and overlay artwork · 18 December 2026

Render native StatusNotifier status badges and show cached tooltips on hover for general and dedicated tray icons. Update from item signals and dismiss on departure or when opening the menu. Preserve direct native menus, tint modes and hit geometry. All 174 executed regression checks passed, with isolated Intel hover-layer creation, refresh and dismissal verified. Record the user's launcher and Discord menu approval; clipboard text entry remains on the launcher roadmap.

## Installed launcher layout parity · 18 December 2026

Restore full sample launcher row and icon sizing by removing the permanent shortcut footer. Use a short search prompt and single-line measured app names and descriptions. Retain actual error messages and document shortcuts in docs/LAUNCHER.md. All 172 executed regression checks passed, with matching live Intel window captures.

## Resident live time tools · 18 December 2026

Keep the existing countdown, stopwatch and alarm in the live bar. Open the resident window from the launcher, active status or `--app live-timer`. Preserve state when the window closes and deliver completion notices through the native notification service with a local fallback. Standalone and demo modes remain available. All 171 executed regression checks passed; isolated Intel window ownership and reuse verified.

## Matching volume status artwork · 18 December 2026

Use installed audio-volume images for the live volume button, sharing dedicated Wi-Fi/Bluetooth geometry, hover sizing and tray color mode. Select muted, low, medium and high images from existing audio events. Preserve the glyph fallback and simulated bar. All 169 executed regression checks passed.

## Portable Rust shell startup · 18 December 2026

Track start-rust-shell.sh alongside restart.sh. Resolve the checkout automatically so both laptop and home Hyprland startup commands can point to the same helper. The active laptop config uses the new path. Idempotent live invocation verified.

## Shell restart helper · 18 December 2026

Add restart.sh to restart both resident Rust shell services, or select one, through the current-session startup helper.

## Intel laptop shell cutover · 18 December 2026

Replace the local Quickshell-managed Hyprland configuration with user-owned modules based on the installed default. Preserve 51 keybindings, active appearance and animation values, and the HDMI-only monitor policy; add Rust power and window-switcher shortcuts. Remove obsolete Quickshell idle hooks and start the Rust bar and notification daemon idempotently. Validated configuration, live reload, monitor state and D-Bus ownership. This is the laptop's local configuration; its backup is retained in the ignored project-local archive.

## Live power menu · 18 December 2026

Add four live power controls using hyprshutdown for graceful exit, shutdown and reboot, and native Hyprland IPC for delayed Screen Off with mouse and keyboard wake. Configurable three-second delay, typed worker requests, and error display. Preserve the six-action simulated demo. All 167 executed regression checks passed, including simulated power routing. Live compositor API and no-op timer checks passed.

## Bar-wide text alignment · 18 December 2026

Add a live-reloading signed text_y_offset in bar.toml, with a one-pixel upward correction in the shipped configuration based on the user’s screenshot. Preserve independently centered image icons and button geometry. All 163 executed regression checks passed.

## Configurable wallpaper transitions · 18 December 2026

Expose awww transition and image-scaling settings in wallpaper.toml with validated live reload and continued compatibility with older configurations. Add exact argument and configuration regression coverage. All 161 executed full-suite tests passed.

## Live wallpaper picker · 18 December 2026

Add the opt-in native gallery for the real wallpaper collection, preferring existing .thumbs previews with individual original-image fallback. Apply originals through the existing awww service with all-display or per-output selection and random two-second transitions. Reuse the existing picker window. Keep the simulated gallery available. Locked build, strict Clippy and 159 executed regression tests passed. Live Intel rendering and same-window reuse passed with 30 original files; actual desktop image application awaits user testing.

## Documentation checkpoint · 18 December 2026

Record the user’s approval of the direct tray layout and notification replacement appearance, the decision to allow natural tray growth, and the deferred overflow idea. Synchronize current setup instructions, Lua launcher binding, test commands, architecture and remaining roadmap with source commit d841351.

## Direct live tray menus · 18 December 2026

Show every visible tray item individually on the bar and open its native menu from either mouse button. Reuse direct popup placement and dismissal for general tray items and the dedicated network and Bluetooth modules. Locked build, strict Clippy and all 157 executed regression checks passed. Live pointer retest pending.

## Persistent tray menus and sound dropdown · 18 December 2026

Keep native menus open across focus changes and size them to their content, with scrolling when the monitor is too short. Add a native volume, mute and output selection menu driven by libpulse subscription events, with pavucontrol available for advanced controls. Locked release build, strict Clippy, configuration validation, 149 ordinary tests, two offscreen checks and six private service checks passed. Live read-only audio discovery passed. Interactive controls await live retest.

## Dedicated network and Bluetooth tray menus · 18 December 2026

Route registered NetworkManager and Blueman icons to their existing bar positions, opening their native menus under the clicked icons and filtering duplicates from the generic tray. Retain the existing fallback shortcuts and volume mixer. The locked release build, strict Clippy, 147 ordinary tests, two offscreen tests and six private service checks passed. An isolated Intel bar rendered the dedicated NetworkManager fixture. Live application click verification is pending.

## Native StatusNotifier tray · 18 December 2026

Replace the live bar's sample tray with a native GDBus StatusNotifier watcher/host, event-driven named icons and ARGB pixmaps, attention/passive status, paged tray panel, direct item actions and native DBusMenu rows. Reuse theme tinting and shared GLES textures. The locked release build, strict Clippy, configuration check, 145 ordinary tests, two offscreen tests and six isolated service checks passed. An isolated Intel live bar rendered registration, icon changes, passive state and removal. Actual installed-client compatibility testing remains open. No dependency changes.

## Live notification text animation · 18 December 2026

Share the media character-replacement engine with notification text. Animate incoming notices on an existing card in 10 ms Unicode-character steps, retarget interrupted transitions and clear deadlines when the card closes. Existing notification generation, actions and expiration remain event-driven. Locked build, strict Clippy, 144 ordinary tests, two offscreen tests and four private service tests passed. The private-bus Intel live test confirmed interrupted replacement frames on one retained layer.

## Intel live notification stress verification · 18 December 2026

The running Rust notification daemon handled 1,083 Notify requests, 633 unique IDs and exactly 633 close signals in a bounded live stress run. Mixed image data, malformed hints, changing action rows, replacement deadlines and explicit closure passed. The process settled at 62.29 MiB RSS and 27.77 MiB PSS, with zero CPU tick increase over the five-second idle sample. The reusable live stress test requires the daemon's PID and verifies session ownership before sending synthetic notifications. See [verification](FEATURES.md) for measurement scope and remaining checks.

## Native notification daemon · 18 December 2026

Implement an opt-in freedesktop notification service with a resident GDBus listener, event-driven single-card snapshots, one-shot expiration, atomic replacement, close and action signals, image hints and native GLES rendering. Keep the demo and existing desktop service available. The locked release build, strict Clippy, 143 ordinary tests, two offscreen render checks, three MPRIS tests and the private notification protocol test passed. Intel Hyprland private-bus testing verified creation, same-layer replacement/resizing, destruction and continued service availability. No new Cargo dependencies.

## Live utility shortcuts · 18 December 2026

Connect the live Wi-Fi, Bluetooth and volume buttons to Kitty/nmtui, Blueman and pavucontrol. Launch and reap the utilities on demand off the GUI thread. All required executables are present on the Intel laptop. The locked release build, strict Clippy, configuration validation, 142 ordinary tests, two offscreen tests and three private MPRIS tests passed. Live click testing remains open.

## Live media visibility and browser filtering · 18 December 2026

Hide the live media module when no eligible player is available, including stopped playback. Retain paused-player resume controls. Exclude recognized browser MPRIS names during discovery, including Firefox instances. Keep player selection and updates event-driven.

141 ordinary tests, two Intel Mesa offscreen render checks and three private MPRIS tests passed after enabling local socket access. Locked release build, strict Clippy, formatting and configuration validation passed. Firefox exclusion and stopped-player recovery were verified by the private fixture.

## Intel memory observation · 18 December 2026

Read-only Intel live-bar spot check found 62.81 MiB RSS, 27.57 MiB PSS and 23.59 MiB private resident memory. LLVM and Gallium mappings explain most of the observed RSS difference from yesterday's AMD desktop sample. See [verification](FEATURES.md) for measurements and comparison limits.

## End-of-day memory observation · 17 December 2026

Read-only AMD live-bar memory sample at 171.93 MiB RSS, 45.25 MiB PSS and 31.41 MiB private resident memory remained stable across 20 seconds. Most RSS is shared graphics-driver mappings. Record matched workload and longer soak separately. Defer the user's requested blank media label on player exit to tomorrow.

## End-of-day checkpoint · 17 December 2026

User approved the Rev 0.2-dev16 live bar's visual parity with the Python bar and chose to retain Tauon while other shell functions are integrated. Updated the roadmap and handoff. Separated the offscreen and private-MPRIS test script paths and required a private fixture marker for MPRIS control tests. Final combined regression run passed (140 ordinary tests, two offscreen and three private MPRIS tests).

## Rev 0.2-dev16 · Media label font and spacing · 17 December 2026

Added reloadable media_font and media_font_size overrides to the live bar, defaulting in the shipping config to Noto Sans Mono at 18 logical pixels to match the Python label spacing. All measurement and rendering use the chosen font.

140 ordinary tests, three private MPRIS tests and AMD dual-output visual captures passed.

## Rev 0.2-dev15 · Live media dropdown · 17 December 2026

Added read-only local album artwork, track duration, event-anchored playback position, and capability-gated seeking in the live media panel. The timeline advances locally only while visible and playing, with no periodic MPRIS queries. Seek requests target the displayed track and are committed when dragging ends. The simulated GUI remains available.

139 ordinary tests, three private MPRIS tests, existing offscreen pixel regressions and real-data Tauon offscreen panel render passed. Actual desktop seek interaction remains pending.

## Rev 0.2-dev14 · Tray icon color modes · 17 December 2026

Added a reloadable [tray] icon_color setting for original, monochrome and accent. Tinting retains transparency and contrast using cached image textures. Existing configurations retain original colors. The current sample tray is still simulated.

136 ordinary tests, both private MPRIS tests, both offscreen pixel tests and AMD dual-output live mode reloads passed.

## Rev 0.2-dev13 · Python song-title animation · 17 December 2026

Ported the Python bar's 10 ms character-replacement title animation into Rust. One shared transition drives both bars and restarts from the visible mixed title on rapid changes. The media panel gets the latest metadata immediately. The animation schedules finite GUI deadlines and does not query the media service.

135 ordinary tests, both private MPRIS tests, Mesa surfaceless pixel test and locked release build passed. AMD dual-output compositor captures verified the starting, mixed, settled Unicode and interrupted title states. The visual fixture recorded one initial property load.

## Rev 0.2-dev12 · Utility hover spacing follow-up · 17 December 2026

Changed fixed 25-pixel utility widths to auto with a 30-pixel minimum, matching Python. The full-size hover glyphs and brackets can expand without sacrificing idle spacing. Configuration validation, strict Clippy and the focused hover layout test passed.

## Rev 0.2-dev12 · Mirrored workspaces and utility icons · 17 December 2026

All live output bars show the same regular workspace list and global active highlight. Reused the Wi-Fi, Bluetooth and volume glyphs from the Python bar, using the installed Nerd Font with matching text measurement and hit targets. Preserved demo geometry.

129 ordinary tests and both private MPRIS regression tests passed. AMD dual-output traces and cropped compositor captures confirm mirrored workspace labels and rendered icons.

## Rev 0.2-dev11 · Signal-driven media · 17 December 2026

Replaced periodic MPRIS busctl calls with persistent native GIO proxies. Track and playback status changes arrive through D-Bus notifications, with player discovery on name changes. Live media has no II prefix, and shipped master themes use a 20 logical pixel base size. Historical demo fixture geometry is preserved.

Private playback, independent external changes, idle property-count and player lifecycle checks passed. All 127 ordinary tests passed. An AMD dual-output smoke test confirmed live GIO discovery and frame submission.

## Rev 0.2-dev10 · Initial live MPRIS controls · 17 December 2026

Added opt-in Rust media discovery, title and artist updates, and capability-gated play/pause and track navigation through the session bus. The background feed wakes the event loop when a reading is ready. Demo playback is preserved. Artwork, timeline and seeking remain open.

Locked release build, strict Clippy, configuration validation, 127 ordinary unit tests and the separate private player round-trip passed. An AMD dual-output live smoke test discovered a playing player and submitted bar frames. Visual and live control verification remain pending. See [verification](FEATURES.md).

## 17 December 2026 · MPRIS test preparation

Added a bounded private player and client exercise under tests. See [verification](FEATURES.md). No change to live or demo playback.

The user confirmed that the bar disappeared when the monitor was turned off and returned when it came back. See the [verification ledger](FEATURES.md#monitor-power-cycle-observation).

## Rev 0.2-dev9 application launcher window moves · 17 December 2026

Ctrl+Enter and Ctrl+click move an existing matching window to the application launcher's current regular workspace and focus it. Move requests share the window switcher's compositor validation. If a matching window is unavailable, the launcher stays open.

Locked release build, Clippy, config validation and twenty-one focused tests passed. Both shortcuts moved and focused the same test playground on Intel Hyprland. The click pass verified the launcher followed its new workspace after being moved. A separate Ctrl+Enter retest confirmed the launcher closed and focus stayed on the destination workspace with the moved playground. See the [verification ledger](FEATURES.md) for test scope.

The user reported roughly 60 MB during a full demo spot check on the Intel laptop. See the [verification ledger](FEATURES.md) for comparison details.

## Rev 0.2-dev8 launcher website history and shell apps · 17 December 2026

Added `/domain` as an HTTPS shortcut and a searchable recent website list under `/`. Added Calculator, Timer, Theme Editor and Playground as searchable apps with the same preferences and usage ranking as installed apps. The local database keeps existing preferences when website history is first saved.

Locked build, strict Clippy and 15 focused tests passed. Project-local fixtures verified persistence, browser address delivery and Calculator routing. See the [verification ledger](FEATURES.md) for test scope.

## Rev 0.2-dev7 launcher search and activation · 17 December 2026

Added fuzzy launcher search, favorite and hide controls, local launch frequency and recency, and reuse of matching Hyprland windows. Added explicit web URL activation, Kitty support for terminal entries, themed icons, and opt-in Firefox bookmark search from a read-only database.

**Verification** — Locked build, strict Clippy, config validation, and eleven focused tests passed. Project-local fixtures covered SQLite preferences, themed icon lookup, Kitty arguments, and URI delivery. The user confirmed fuzzy search, favoriting and launch on Intel Hyprland. The reuse test confirmed the existing playground received focus without a duplicate. See the [verification ledger](FEATURES.md) for evidence by test type.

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


## Rev 0 · 2026-12-15

Collected the project plan, historical incidents, verification ledger and independent soak runner. The deployed Python source audit, Rust implementation and hardware tests remain open.

### Rev 0a · source review

Added seven reference scripts, source hashes, GTK hooks, parity cases, implementation notes and a local dependency and resource sampler. No Rust or desktop pass claimed.

## Rev 0b · 2026-12-16

Replaced active GTK-first plan with native Wayland/EGL/OpenGL ES/Cosmic Text and GUI-first mock milestone Rev 0.1. Added dependency policy and acceptance specification. Preserved historical plans, regression ledger and seven Python reference files. No implementation, compilation or live tests claimed.

## Rev 0.1-dev1 · 2026-12-16
First standalone native Rust source release. Adds xdg playground, per-output layer bars, shared EGL/GLES 3 drawing, Cosmic Text, mock input, live TOML and local test scripts. Locked release build, lint, unit tests and Mesa software pbuffer checks passed in Debian x86_64. No live compositor or target hardware result. No changes to Python, Hyprland, startup or Git remote.

## Rev 0.1-dev2
Added four mock previews with synchronized switches and close buttons. Full-card playground input, explicit state labels and input redraw independent of animation callbacks. Added bar reservation and separate workspace and module spacing. See FEATURES.md and docs/captures for test evidence.

## Rev 0.1-dev3
Added five per-view layout files, inherited styles, view placement and atomic validation. Hidden wallpaper and power headings by default. Added --check-config, explicit surface damage, selected borders, stationary-pointer hit refresh and optional playground trace. Local sample actions no longer invalidate every output. No new dependencies, services or production changes. Locked release, lint, nine automated tests and one software EGL test passed. Live presentation remains open.

## Rev 0.1-dev3a
- Added optional per-preview show_close. Hidden controls release their layout space. Existing dev3 config files remain valid and window IDs are unchanged.
- Locked release, Clippy, config validation, ten unit tests and one Mesa offscreen test passed. Updated captures. Live Hyprland testing pending.

## Rev 0.1-dev4
- Replaced character estimates with cached Cosmic Text measurements. Added per-module widths, independent bracket typography and hover colors. Default module padding is zero with a two-pixel gap. Media holds its width across play and pause.
- Kept dev3 Wayland IDs and existing dependencies. Locked release, Clippy, all seven configs, 13 unit tests and one offscreen test passed.

## Rev 0.1-dev4a
- WiFi, Bluetooth and volume now show only hover and press feedback. Removed simulated device toggles. The mock percentage stays visible after clicking. Existing TOML settings remain valid.

## Rev 0.1-dev4b
- Added a two-color bar border with live angle, alpha and color controls. Existing configurations keep their solid accent border. The shipped example uses gold and blue. The shader reuses the existing frame geometry and draw batch.

## Rev 0.1-dev4c
- Shared the gradient frame across all six surfaces. Per-view tables inherit each missing field from theme.toml. Existing bar overrides retain precedence. No dependencies or compositor changes.

## Rev 0.1-dev5 · 2026-12-16
- Separated mock content and typed actions, view composition, TOML, widgets, layout and rendering. Added shared geometry and button feedback and a dev4c target regression fixture.
- Kept dev4c settings, app IDs, dependencies, scripts and visual design. Updated the playground revision label. Utility clicks and preview closure now avoid unrelated redraws.
- Included the living checklist and active design documents. Search, keyboard, scrolling and real services remain outside this build.

## Rev 0.1-dev6 · 2026-12-16
- Added standalone launcher mode and 50 fake entries, live search, selection, wheel scrolling, keyboard repeat and mock activation. A focused launcher accepts text directly. Escape dismisses focused previews.
- Linked the system libxkbcommon ABI. Existing TOML and Rust dependencies remain compatible. Preserved dev5 as the preceding architecture baseline.

## Rev 0.1-dev7 · 2026-12-16

Added asynchronous PNG, WebP, JPEG and SVG decoding, a shared bounded GLES texture cache, 72 wallpaper samples, gallery navigation, configurable launcher icons and notification artwork. Existing TOML remains valid. Desktop actions remain simulated.

## Rev 0.1-dev8 · 2026-12-16

Dev7 laptop review found two wallpaper highlights. Mouse movement and clicks now update the keyboard cursor. A stationary pointer cannot tint a second tile. The new regression test checks the rendered scene after switching inputs and paging. All 33 unit tests and offscreen GLES passed. Live Hyprland retest pending.

Added calendar navigation, media transport and seeking, tray menus and mock volume, six power actions, single dismissal and replayable notification bursts. Added stable configurable identities, floating resize handling and an optional Lua example. No dependency changes.

40 unit tests, one separate offscreen GLES test, strict Clippy, rustfmt, locked release build and eleven TOML files passed. The Lua example produced nine entries against a stub. No live compositor or target GPU was available.

## Rev 0.1-dev8a · 2026-12-16

Dev8 on the Intel laptop produced about four intermittent unresponsive warnings. One dialog named hyprshell.media. Wait restored responsiveness. Dismissing a burst card coincided with one incident. Repeated burst clicks alone did not reproduce it. Workspace switching is a possible trigger.

Dev8a limits each surface to one outstanding frame callback. Hidden surfaces can accumulate a single redraw request while other surfaces continue. The client requests EGL swap interval zero on Wayland, honors suspension when advertised and dispatches queued events after rendering. Media progress ticks no longer redraw bars. No TOML or dependency changes.

43 unit tests and the separate Mesa offscreen GLES test passed. The scheduling tests simulated a withheld media callback for 100 bar and burst updates, suspension and resumption, and stale callbacks after reopening. Live Hyprland reproduction is still pending.

## Rev 0.1-dev9 · 2026-12-16

Dev8a desktop report on the Ryzen 7800X3D and Radeon RX 9070 XT. Both displays worked. Disabling one display left the other usable with no duplicate bar observed. Reconnect, suspend, zero outputs and exact scaling still need separate checks.

Three playground tabs, shared transitions, animated burst cards, keyboard tray navigation, seven mock scenarios and optional layout, input and render diagnostics. Preserved dev8a per-surface pacing and the locked dependency versions.

51 unit tests, one Mesa llvmpipe GLES readback test, formatting, strict Clippy, locked release build and validation of all eleven TOML files passed. Live dev9 behavior on both Arch systems is pending.

## Dev9 pre-RC audit - 2026-12-16

All ten mock views accounted for. Existing release tests passed (51 plus one offscreen GLES test). Invalid module rejected and repair accepted at startup. Independent corners, nested clipping, sizing constraints, cross-control focus and matched live checks remain open. See the [RC2 review](RC2_REVIEW.md) and archived checklist. Documentation only.
