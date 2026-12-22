# GVfs consolidated coverage index

22 December 2026. Consolidates all 21 findings from [GVFS.md](GVFS.md). Twenty-seven selected patches have been examined, including the original six, at the recorded revision `7d620adb12409c0d5bda9557b5b3f51985206c17` (6,834 reachable commits). The public partial clone was retrieved on the home PC and all newly inspected commits were verified as ancestors of that revision. These are research findings and pending fixture requirements; no upstream or local tests were run. Remote mutation, MTP and provider-specific transfer guarantees remain deferred.

## Shared mechanisms

Scenario IDs and AR observations refer to [MASTER-VALIDATION.md](../MASTER-VALIDATION.md). Consolidate overlapping requirements with [GIO](GIO-COVERAGE.md), [KDE](KDE-COVERAGE.md) and [rsync](RSYNC-COVERAGE.md) when constructing executable fixtures. An upstream patch can inform a local test without proving the original bug exists in the installed runtime.

| Findings | Owning gates / severity | Related scenarios and coverage | Outstanding requirement |
|---|---|---|---|
| UP-GVFS006, UP-GVFS014 | G0/G1/G10 · D/F/E/A | Z10–11, N60–63, AR06/15; UP-GIO011, UP-RS035 | Bounded parser, full record/frame and valid type/identity, exact sequence, malformed versus pending history and two recoveries. SFTP framing and binary GVfs metadata protocol excluded. No mutation from invalid history or output. |
| UP-GVFS015, UP-GVFS016, UP-GVFS017, UP-GVFS010 | G0/G1/G9/G10 · D/F/A | F12–13/F20, H02/H08–09, AR15, X05–07, U05–10/U15, N62; UP-GIO018/019/022, UP-RS005/007 | Distinguish request queued/accepted, reply sent, cancellation requested, actual writer/job quiescence and durable outcome. Cancel unsent obsolete request, handle partial frame and duplicate request, generation-scoped cancellation and lock-safe teardown. Respect application job ownership when views vanish. |
| UP-GVFS019, UP-GVFS020, UP-GVFS021 | G0/G1/G3/G4/G5/G10 · D/F/E/A | F04–07/F09/F19–22, N04/N20–22/N34, P01/P12, H01/H04, AR15; UP-GIO008/011/012/028, UP-RS012/024 | Exact operation flags, qualified object type, stable opened identity, complete expected length/hash and per-item accounting. No truncating reopen of retained data or assuming a partial count is whole-file size. Append/edit remains deferred. |
| UP-GVFS002, UP-GVFS018 | G4/G5/G6/G7 · D/F | D11–12, P03/P09/P12, M02/M08–09, C06b; UP-GIO004/028, UP-KIO002/019 | Restore conflict authority and backup requirement; unsupported native move/backup cannot grant weaker fallback. Preserve old, new and external objects as required; source removal only under qualified policy. |
| UP-GVFS003, UP-GVFS007 | G7/G9/G10 · D/E/F/A | D03–04/D11, N50–52, U11/U18; UP-GIO006/007/027 | Actual containing volume and root, both Trash directory layouts, lossless original path, mount-specific allow/refuse policy consistent across admission and monitoring. Correct location after remount or changed binding. |
| UP-GVFS008 | G7/G10 · D/F | D09/D11–14, K17–18; UP-GIO002/026, UP-GVFS002/003 | If desktop virtual metadata is supported, qualify its separate identity lifecycle through restore, failed restore, Empty Trash and recreation. Preserve unrelated metadata, payload and restore-info linkage. |
| UP-GVFS012 | G7/G9/G10 · D/F/A | D09/D11–14, R02–04/R07–11, H04, U11/U15; UP-DOL011/012/017, UP-GIO020/021 | Accurate Trash item counts and snapshots before first enumeration, independent inventory reconciliation, lost event and mount removal; never authorize mutation using stale count/list. |
| UP-GVFS001, UP-GVFS011, UP-GVFS013 | G9/G10 · D/F/A | U01/U05/U08–11/U15–18, N01–02, R08; UP-RS034, UP-KIO018 | Track distinct service owner/drive/block/mount/provider binding. Single mount disappearance leaves siblings intact, service-owner loss reconciles all dependents, stale or unusable mount causes refusal. Never fall through to underlying path. Optical/FUSE-specific features excluded or deferred. |
| UP-GVFS004 | G9/G10 · D/F | U05–10, V06; UP-KIO001 | Verify actual unmount/eject/lock/power-off outcome and still-busy siblings before safe-to-remove notification. No false success from completed callback alone. |
| UP-GVFS005, UP-GVFS009 | G9/G10 · A/F | U06, R07–09, H09, X03/X05–07; UP-GIO003/019/022 | Keep subscriber lifetime and event generations coherent under close, backend death, concurrent emission, unsubscribe and delayed callback. Remaining subscribers continue, stopped generation cannot act on a new view, bounded resource use. |

## Current qualification and later gates

- G0/G1: prioritize semantic journal acceptance, confirmed error/short I/O, complete byte accounting, request identity/replay, cancellation and quiescence, and lock-safe supervision. These corroborate AR06/15, the master G1 exit checklist and prior GIO/rsync families. Copy-v1 still requires the observed AR failure corrections and exact executable regression coverage. The pending requirements do not authorize remote operations.
- G4/G5/G6: preserve approved link/metadata/backup policies and independently verified move outcomes. Seek/append/in-place functionality remains a separate product decision.
- G7: qualify Trash information/payload/desktop metadata as applicable, no-overwrite restore, containing-mount routing, correct counts and safe partial deletion accounting.
- G9/G10: service identity, failure-aware volume availability, generation-aware watcher and callback lifecycle, accurate terminal results, and event-driven cache reconciliation. Read-only service simulations can be reviewed independently of mutation qualification.

## Resume

All 21 IDs are mapped, with 15 new findings from the 21 additional patches inspected on the home PC. The nine explicit candidates from the earlier GVfs handoff are all reviewed. Broader GVfs history, linked issue and advisory discussions, installed-version ancestry and executable fixtures remain open. Continue the remaining upstream component queue in [README.md](README.md), with Nautilus next. Return to deeper GVfs review when relevant adapter gates are approached and when examining additional source changes. No gate is closed by this index.
