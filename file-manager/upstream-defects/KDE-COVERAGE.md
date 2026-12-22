# KIO and Dolphin consolidated coverage index

22 December 2026. This maps the 20 KIO and 18 Dolphin findings already recorded in [KIO.md](KIO.md) and [DOLPHIN.md](DOLPHIN.md). The initial combined history review examined selected portions of 22 KIO and 24 Dolphin commit patches across their checkpoints. The 18,864 reachable commits across the two retrieved histories include unrelated changes and are not a count of reviewed fixes. Each row groups related mechanisms rather than counting every corroborating observation as an independent executable test. All new coverage remains pending; no local test execution is implied.

## Shared coverage mapping

Finding IDs in the third column use the UP- prefix. Scenario IDs refer to [MASTER-VALIDATION.md](../MASTER-VALIDATION.md); AR and IC entries are proposals or observed findings awaiting the applicable regression work. Include additional gate requirements when the underlying feature is accepted. Current copy-v1 still supports one regular file to an absent name.

| Owning gates | Severity | Findings | Scenario references | Consolidated requirement |
|---|---|---|---|---|
| G1/G3/G6/G9 | D/F | KIO001, KIO014 | F06/F21–22, M08–09, U05–10, AR15 | Worker completion, durable per-item results, cancellation and removable-drive flush. Reconcile missing receipts and retain uncommitted sources. |
| G1/G2/G4/G5/G6 | D/E/F | KIO002, KIO003, KIO007 | N03–04, P08–10, F19, AR01–02/09–14, C06b | Object ownership, atomic no-replace and common cleanup. Preserve accepted originals and respect cancellation before commit. |
| G0/G5 | D/F | KIO019 | F01/F06/F19, P03/P12, C06b, U16–17 | Capacity and filesystem-specific replacement refusal; preserve old bytes until an approved durable replacement. |
| G2/G3/G4/G5/G6/G10 | D/F/A | KIO005, KIO008, KIO009, KIO011, KIO012, KIO016 | P05–09, N10–14, IC08/13, S11–12, C08 | Conflict class and subtree mapping, case-only rename, and identical decision policy across individual and batch work. |
| G0/G3/G4/G9 | D/F/A | KIO013, KIO017 | F04–07/F19/F21–22, N30/N34, IC10–12 | Capability-qualified bounded batches, actual admission order, exact committed set, retry reconciliation and resource/error scope. |
| G1/G2/G3/G10 | F/A | KIO006, KIO015 | K03, P05, H01/H04, IC04/11 | Separate current, completed, skipped, failed, attempted bytes, committed bytes and unknown remaining work. |
| G7/G10 | D/F/A | KIO004, DOL005 | D09/D13–14, X03/X05–06, H04/H08, AR15 | Partial deletion outcomes, multiple-view reconciliation, duplicate activation, one accepted operation and notification. |
| G3/G10 | D/F/E/A | KIO010, DOL002, DOL003, DOL008 | S01/S06/S17/S19, R06/R09, B01–07, O01–06, X03, IC08 | Live source/selection identity, active pane, listing-root representation and asynchronous rename refresh. |
| G9/G10 | F/A | KIO018, DOL001 | R12–13, U16–18, B03/B08/B10, X03 | Mount capability discovery and clipboard eligibility without blocking other local views; event-driven invalidation. |
| G9/G10; G3 resource prep | A/F | DOL004, DOL010, DOL015, DOL016 | R02/R12–15, H09, K07, N30/N34, X05–07 | Bound read-only background work, cancellation, stale completion rejection, queue promotion/deduplication and settled resource counts. |
| G2/G3/G6/G10 | D/F/A | DOL006, DOL007, DOL009, DOL018 | S15–18, B03–10, P02/05/08, C05–08, H03–04/H06/H08, AR15 | Clipboard generation, idempotent rename activation, actual completion names and matching view updates without losing newer selection. |
| G3/G8/G10 | D/F/A | DOL011, DOL012, DOL013, DOL017 | S06/S19, R02–04/R07/R10–11, N03/N34, IC11, H04/H09 | Independent traversal paths, complete versus partial statistics, checked counts and event-driven cache refresh. |
| G0/G1/G5/G10 | F/A | KIO020, DOL014 | F12–15, AR01–16, UP-RS035 | Test isolation, observe events before work starts, deterministic fault confirmation and valid early/late completion handling. |

## Priority for current backend qualification

1. Preserve the shared source/staging ownership, cancellation, independent verification and durable publication rules. UP-KIO001–03/007 overlap the highest priority AR and rsync families; relate them to the same executable fixtures with distinct trigger conditions where needed.
2. Require per-item receipt/replay, independent progress and error accounting, and actual confirmed transfer/cleanup boundaries. The single-item behavior qualifies now; batching and tree traversal remain G3. UP-KIO006/014/015/020 corroborate existing G0/G1 requirements. Use [rsync coverage](RSYNC-COVERAGE.md) for its current fixture families and avoid creating duplicate oracles.
3. Keep replacement closed until G5 qualification. Historical KIO direct overwrite or deletion to recover space falls outside the preservation contract. Use unsupported-profile refusal and separate capability probing where applicable.
4. Require AR16 and resource/cancellation qualification before the copy gate closes. Mount discovery and information tasks must not interfere with mutation job ownership; use device/volume observations and independent inventories. Event and view contracts can be tested headlessly, while the graphical feature waits for its owning operation gate.

## Future integration work

- G2/G3: establish exact conflict response scope, canonical destination mapping, per-item outcomes and bounded batches. The original selection order need not equal processing order; an optimized worker must report actual committed items.
- G4/G5/G6: qualify file-type and metadata profiles, preserve old objects during replacement, implement verified moves and qualify case-only rename on supported filesystems.
- G7: require a complete authorized deletion/Trash inventory and idempotent operation requests, plus accurate partial outcome and notification behavior.
- G8: maintain independent traversal and explicit paths for archive work. Use the archive-specific research for extraction and containment tests.
- G9/G10: subscribe to compositor/filesystem/service events as applicable, track view and request generations, separate information-task lifetime from mutation-job lifetime, and reconcile clipboard, selection, preview and actual committed outputs. Test multiple cooperating views, navigation during completion, duplicate events and missing event recovery. Do not use periodic service polling.

## Qualification and research handoff

Adopt these findings by adding or refining executable fixtures under their respective gates, with accepted request identity, complete pre-state, independently evidenced faults, exact post-state/verdict and two recoveries for mutating operations. Read-only/UI-specific cases need appropriate view/event assertions and resource measurements. Unsupported, skipped or untriggered variants remain open. No recorded finding is itself a local test pass.

The current KIO/Dolphin batches are consolidated, with remaining history and issue discussions recorded at the component checkpoints. The six GLib/GIO patch checkpoints are [consolidated](GIO-COVERAGE.md), with all 28 finding IDs represented. Continue deeper GVfs review, comparing filesystem API and monitoring lessons with the existing rsync and KDE mappings. See the [current research handoff](README.md#resume--session-handoff-22-december-2026). Return to remaining KIO worker optimizations and application-specific candidates when their gates are approached. Broader source research remains unfinished.
