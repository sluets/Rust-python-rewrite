# Linux Mint Nemo defect review

## Checkpoint 1 · 22 December 2026

- Public source: https://github.com/linuxmint/nemo
- Local partial clone: `raw/nemo`, no checkout.
- Retrieved HEAD: `4aea5878ddc2ce4ce0e086980f080b14ed6f1111`, 14 December 2026 (6.8.7).
- 2,700 commits reachable from HEAD. Two bounded commit-message searches (maximum 55 results each), five selected patches inspected in full or relevant portions. No upstream build or tests. Track shared Nautilus-derived mechanisms without counting them as independent fixture coverage. Linked issue discussions remain pending.

## Findings and proposed regression coverage

### UP-NEMO001 — conflict response before dialog data is available

Sources: [9f8d0ec68974768afbaeaddaf357bf2dcfdb8965](https://github.com/linuxmint/nemo/commit/9f8d0ec68974768afbaeaddaf357bf2dcfdb8965) and follow-up [73dd03ad7f497cdd36f7867ab94563b0f849c7a0](https://github.com/linuxmint/nemo/commit/73dd03ad7f497cdd36f7867ab94563b0f849c7a0), both 2 June 2026; linked [issue 3750](https://github.com/linuxmint/nemo/issues/3750).

The rename response could become available before asynchronous conflict metadata filled the name entry. The empty name could resolve to the parent directory. The first patch hides the response and asserts that the entry is non-empty. The follow-up disables all actions except cancel until the data arrives, and removes the assertion. This is an operation-authorization issue as well as a graphical state issue.

Applicability: D/E, G2/G3/G10, related H03, N13–14, C06, M04–05, UP-NAU009. The backend must validate every name and response independently of GUI controls.

Proposed fixture: delay conflict metadata, then inject keyboard, mouse, malformed client and duplicate/stale responses before readiness. Include empty, dot, dot-dot, separator-containing and valid single-component names, raw unusual bytes, name-limit and destination-specific equivalence variants. Require rejection of invalid names and unbound decisions before any filesystem mutation. After readiness verify correct conflict identity and allow only the authorized item action. Repeat with data changing during the dialog and a client disconnect. Pending.

### UP-NEMO002 — early mount-removed event appears to indicate safe eject

Source: [c79c3d5ba563a605a8abf43734cbb62b33bf7865](https://github.com/linuxmint/nemo/commit/c79c3d5ba563a605a8abf43734cbb62b33bf7865), 29 October 2026; upstream references issue #3463.

A mount removal event could arrive early while the eject request still awaited completion. The sidebar rebuilt to show an apparently unmounted volume with mount action available, potentially prompting the user to unplug while writes were pending or to remount mid-eject. The fix keeps process-wide eject state keyed by Unix-device identifier, displays busy state and suppresses row activation until completion. It tracks weak sidebar references for operations outliving the view.

Applicability: D/F, G9/G10, related UP-GVFS004–05, UP-KIO001, U05–11 and H09. Unix-device identifiers may be reused, so our job binding needs connection/device generation as well.

Proposed fixture: simulate mount-removed event before final eject success, then delayed writeback, eject error, device removal, service restart and a new device reusing the old identifier. Require all windows to agree that an active eject is pending, prohibit conflicting mount actions, and emit safe-removal state only for the correct completed request. Close and reopen the sidebar while pending and deliver a stale callback after replacement. Keep a physical removal event distinct from successful completion. Pending.

### UP-NEMO003 — progress follows cached writes and stalls near completion

Source: [a82b9fc3b17e308b3f91eb761913de903e428f05](https://github.com/linuxmint/nemo/commit/a82b9fc3b17e308b3f91eb761913de903e428f05), 14 November 2026; linked [issue 3677](https://github.com/linuxmint/nemo/issues/3677) and [3710](https://github.com/linuxmint/nemo/issues/3710). Based on KIO-style windowed writeback.

Nemo introduced adaptive pacing for removable and slow destinations, with filesystem sync in a helper thread and windows targeting about half a second of measured throughput, plus a final sync. This addresses misleading nearly-complete progress during prolonged writeback and surfaces observed sync errors. The helper contract notes that cancellation can stop the wait while a sync continues. Filesystem-wide sync may include unrelated writers or errors. Our operation ledger still needs explicit per-item durability and worker lifecycle evidence.

Applicability: F/A/D, G1 durability/cancellation, G9 eject and G10 progress. Related F06, H01–02, UP-KIO001 and UP-GVFS004. This is a performance/responsiveness evaluation, not approval to substitute batch sync for our commit protocol.

Proposed fixture: a slow destination or an isolated delayed-writeback adapter. Separate logical bytes accepted, actual completed items, sync latency and durable outcomes. Inject a sync error during and after a write window, including unrelated filesystem pressure. Cancel while waiting for a delayed sync and verify retained state, worker ownership, bounded cancellation response and no safe eject or durable verdict before required checks. Test window-size arithmetic under changing throughput and zero duration, and compare wall time/CPU/memory against existing per-item sync behavior before considering optimization. Pending.

### UP-NEMO004 — Trash undo matches by approximate timestamp

Source: [fb98e2671151cb40ed1b383a845e069c2849e570](https://github.com/linuxmint/nemo/commit/fb98e2671151cb40ed1b383a845e069c2849e570), 22 October 2016.

Trash undo retrieval compared a locally recorded time to the actual Trash deletion time. Rounding could make exact equality fail, so the patch widens matching to a two-second tolerance. Timing-based matching can be ambiguous when multiple operations trash different versions of the same original name close together.

Applicability: D, G7 restore identity and any later explicitly supported undo feature, related D11–12, X09 and H05. Generic undo remains deferred.

Proposed fixture: trash multiple versions of the same original path within a short interval, including identical timestamps, clock adjustment and mounted volumes with duplicate labels. Bind restore selection to the exact payload/info pair and retained job/item identity. Never infer deletion or restore authority from approximate timing alone. On ambiguous correspondence preserve both entries and require explicit choice. Pending.

## Resume

Review a4b2add (cross-volume conflict dialog, likely related to Nautilus fix), 78f2e09 (uninitialized auto-rename), 28e7af2 (Trash restore name), 99ea0a0 (non-native filesystems represented as local paths), cda3ee1/a1a085f (NTFS naming), 91037e9 (Wayland mount handling), ed62c9e (zero capacity) and d8096a9 (conflict folder size acquisition). Detailed issue and remaining history review is open. Proceed to Caja next if continuing the survey.

```sh
git -C file-manager/upstream-defects/raw/nemo log HEAD --format='%h %cs %s' --regexp-ignore-case --grep='data loss\|disk full\|ENOSPC\|overwrite\|truncate\|partial file\|copy.*fail\|move.*fail\|conflict' -n 55
git -C file-manager/upstream-defects/raw/nemo log HEAD --format='%h %cs %s' --regexp-ignore-case --grep='cancel\|symlink\|trash\|mount\|conflict' -n 55 -- libnemo-private/nemo-file-operations.c libnemo-private/nemo-file-undo-operations.c
```

Five reviewed patches grouped into four proposed regression families. No local results.

## Independent review follow-up · 22 December 2026

### UP-NEMO005 — copy metadata overrides destination ownership policy

[58846d5db828125c50a2b9ef2e65b6db83d5a630](https://github.com/linuxmint/nemo/commit/58846d5db828125c50a2b9ef2e65b6db83d5a630), 24 March 2026, fixes issue 3730, already identified in the initial source survey. Patch removes the extra ALL_METADATA application to copied files and limits directory ALL_METADATA to moves. G1/G4/G6, E/D, K16/G03/G09. Review destination setgid directory inheritance, foreign source group, ordinary and privileged mode bits, directories and cross-device moves separately. The existing worker uses --no-owner and --no-group; independently verify final owner, group and policy mode after staging and publish, including inherited groups and metadata failures. No elevated execution needed for ordinary group-inheritance cases; unsupported fixtures remain open. Pending.
