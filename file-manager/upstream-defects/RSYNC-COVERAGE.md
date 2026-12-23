# Rsync findings and gate coverage index

22 December 2026. Consolidation of the ten-topic review and prior rsync checkpoints. All 35 finding IDs are mapped below. Several are corroborating upstream fixes or refinements of the same local failure mechanism. They do not represent 35 distinct confirmed backend defects. Every newly proposed variant remains pending executable qualification. Existing registered fixtures provide related evidence only to the extent of their exact exercised condition. The pinned runtime remains 41bbd895; retrieved history HEAD remains aeec62c8.

## Finding index

Scenario IDs refer to [MASTER-VALIDATION.md](../MASTER-VALIDATION.md), including AR and IC proposals. Actual registered cases are identified explicitly as `copy-v1:` in the subsequent table. A gate includes its currently supported behavior and safe refusal for unsupported profiles. Conditional features remain subject to product scope review.

| Finding | Owning gates | Severity | Scenario/contract references | Coverage requirement |
|---|---|---|---|---|
| UP-RS001 | G1/G3 | F | RS01, F07–09, F20 | Worker failure; mixed exit 23/24 and diagnostic completeness |
| UP-RS002 | G1/G3 | D/F | F08–09, N22, AR01/07/11 | Accepted source; shrink, vanish and same-length change |
| UP-RS003 | G1/G3 | D/F | N22, F09 | Accepted source; growth even when worker returns zero |
| UP-RS004 | G0/G1 | F | F06, F20, RS05 | Worker failure; sync and close after complete progress |
| UP-RS005 | G0/G1 | D/F | F12–13, H02, RS07 | Cancellation; ordinary staged write interruption, append/in-place deferred |
| UP-RS006 | G1 | D/E/F | RS03, AR02/09–14 | Staging ownership; temporary creation, residue and cleanup |
| UP-RS007 | G0/G1/G10 | F/A | RS07–08, H01–02 | Worker supervision; interrupted output and backpressure; UI streaming later |
| UP-RS008 | G1/G4 | E/F | K14–16, G03–04, N04 | Metadata; required setter/lookup failure and ordinary file type validation |
| UP-RS009 | G3/G4 | D/F | K06–07, K15, F07 | Tree metadata; directory modes restored after descendants |
| UP-RS010 | G4/G6 | D/F | K12–13, F21, M02 | Hardlinks; failed or skipped group leaders, truthful partial outcomes |
| UP-RS011 | G0/G3/G5 | D/F | N33, F01/F22, IC10 | Resource accounting; logical budget versus actual I/O and storage |
| UP-RS012 | G0/G1 | D/F | F04–05, F08–09, RS05 | Worker failure; short I/O, zero progress, confirmed read errors |
| UP-RS013 | G0/G1/G3/G9 | E/F | R03–04, F07, N03–04 | Traversal permissions; private-profile refusal now, wider traversal later |
| UP-RS014 | G3 | D/F | F21, H04, IC10 | Batch input completeness; files-from only if adopted |
| UP-RS015 | G4/G5 conditional | F/A | N34, RS05 | Delta-basis resource limits; conditional on a future feature decision |
| UP-RS016 | G1 | D/E | AR02/09–10, N04, RS03, RS07; copy-v1 W04/05/06/07 | Pre-release tests W04/05 pass; W06 actual internal rename fails (checkpoint 12). Worker lost foreign data before coordinator cleanup. W07 actual internal unlink also fails after confirmed ENOSPC (checkpoint 13). Checkpoint 14 bound-file candidate passes equivalent W06/07 write and error interference. Isolation, source-open and cancellation remain blocking |
| UP-RS017 | G0/G1/G3 | D/F/A | N30, F01/F18, K03/K07, RS07 | Resource accounting; descriptor limits and repeated failures |
| UP-RS018 | G1/G6 | D/F | S01–02, F08–09, N22, M02/07–09 | Accepted source selection identity and future move removal checks |
| UP-RS019 | G1/G3/G6 | D/F | F06/F19–21, M08 | Publication; worker placement, coordinator rename and durability failures |
| UP-RS020 | G1/G2/G5 | D/F | P01/03/09/12, F07 | Conflict authority; inaccessible existing destinations |
| UP-RS021 | G4 | D/F | K10–11, S04–05/07 | Link objects; target representation and unsupported features |
| UP-RS022 | G3/G4 | F/A | K06–07/12, N30/32/34 | Tree scheduling; directory-only workloads and bounded completion |
| UP-RS023 | G4 | F/E | K15, N42 | Metadata; link and directory timestamp policies |
| UP-RS024 | G1/G3 | D/F | F22, RS02–03, IC04/10 | Retry completeness; incomplete staged data remains incomplete |
| UP-RS025 | G0/G1 | D/F | F16–17, AR12–13, Z14 | Recovery; original failure and secondary cleanup/journal errors |
| UP-RS026 | G1/G3/G6 | D/F | F02/F18, AR01/07, M08–09 | Storage failures; preserve accepted data and truthful outcome |
| UP-RS027 | G1/G4 | F | K15, N42, IC01–04 | Metadata; nanosecond and reduced precision, separate content equality |
| UP-RS028 | G4/G6 | D/F/E | K16–18, G03/05–07/09 | Metadata ordering; independently verify final attributes |
| UP-RS029 | G4 | D/F | K12/17–18, G05–06, N34 | Metadata completeness; full ordinary xattr inventory and links |
| UP-RS030 | G1/G4 | F/E | K16, G05/09 | Metadata; qualified destination group inheritance |
| UP-RS031 | G6/G7; mirror conditional | D/F | D09, F16–17/21–22, H04, IC10 | Destructive batch accounting; complete queue and per-item outcomes |
| UP-RS032 | G5/G6/G7 | D/F | K15, D02/09/11, M08, C06b | Preservation; directory backups and incomplete copy refusal |
| UP-RS033 | G1/G3/G6 | D/F | K20, U18, N01–02 | Mount boundaries; live stage binding now, nested tree scope later |
| UP-RS034 | G0/G1/G9 | D/F | U08–11/15/18, AR16, N01–02 | Mount identity; durable volume evidence and read-only remount checks |
| UP-RS035 | G0/G1 and owning gates | D/F | G0 fault evidence, G1 exit checklist | Test evidence; capability, confirmed fault, independent inventory and two recoveries |

## Current qualification priorities

Use one fixture family per mechanism with independently confirmed variants. These families are an implementation queue for the existing G0/G1 plan, not authorization to expand the runtime feature set. The registered cases below are useful starting points; they do not establish the new variant's coverage.

| Priority / mechanism | Finding IDs | Related registered copy-v1 cases | Remaining qualification requirement |
|---|---|---|---|
| 1. Ownership and preservation | 006, 016, 024–26 | K03–04, K08/K08b, R01–02, Q01–02, X03 | Whole inventory and worker ownership, cancellation with missing/changed source, authorized cleanup and original failure retained through interruption. AR suite and worker-level qualification required. |
| 2. Source consistency | 002–003, 012, 018 | X01–03, K09–12 | Accepted manifest, selected identity, independent read/mutation evidence, source shrink/growth and same-length change, reject incorrect completion. |
| 3. Publication and durability | 004, 019–020 | N02–04, E02–04, K12–19, J01–03 | Separate worker placement/sync/close and coordinator rename/sync failures; occupied/unreadable destination and correct durable receipt. AR03–06/14–15 remain open. |
| 4. Worker outcome and cancellation | 001, 005, 007, 012, 016 | K05–08b, W02–03, Q01–03 | Confirm actual worker exit and fault boundary, bounded stop/drain, no publication after failed worker, no surviving job writers. |
| 5. Resource and journal limits | 011, 017, 025–026 | E01, E05–07, R01–03 | Qualified I/O/descriptor/storage limits, actual fault evidence and correct failure provenance. Existing G0 E05–07 corrections still required. |
| 6. Metadata and capabilities | 008, 013, 027, 030 | N01, N04–06 | Required attribute refusal, exact supported mode/time/group, capability refusal and no assumption that unreadable means absent. |
| 7. Mount identity and live availability | 033–034 | N01, K12–19, R03 (related lifecycle only) | Distinct mount/volume binding, remount and removal handling, independent readback. Mandatory AR16 is unimplemented. |
| 8. Harness evidence | 035 and all applicable findings | Existing 48-case registry | Fault/negative control confirmation, independent exact inventory, terminal journal/reason, two recoveries and explicit unavailable outcomes. |

The 48 registered cases are the baseline specification, not an assertion that they pass at this revision. Keep the G1 exit checklist and existing AR observations authoritative. Combine repeated mechanisms above when designing the executable regression matrix, while retaining all stable source references and separate failure variants. Before closure, record supported/unsupported status, fixture IDs and evidence for each applicable row; do not count a planned or skipped case as passed.

## Later gate work

- G2: conflicts and retry equality. G3: complete enumeration, bounded traversal, directory-only jobs, multi-item accounting and safe incremental copy.
- G4: metadata and allocation profiles, links, hardlink topology, coarse timestamp handling and nested-mount semantics.
- G5: replacement preservation. G6: rename and verified cross-volume moves, including retained-source outcomes. G7: Trash and deletion accounting.
- G8: no rsync-specific archive implementation required by these findings; use the archive-specific upstream reviews and reuse the same resource and verification contracts where relevant.
- G9: device events, live mount bindings, safe eject. G10: truthful progress/results and application integration, independently of operation authority.
- Conditional features such as delta-basis reuse, in-place/append resume or destructive mirror remain subject to their own product and qualification decisions.

## Research state

All ten requested topics have an initial checkpoint. This closes the topic sequence only. The 8,157 reachable rsync commits, 376 enumerated pinned test scripts, issue discussions, advisories and release history have not all been individually reviewed. The existing upstream research queue covers 18 retrieved repositories. Continue the broader historical review, giving current copy-v1 and the unresolved applicable rsync candidates priority, then expand to the other file managers and dependencies. No upstream or local test execution occurred in this consolidation.
