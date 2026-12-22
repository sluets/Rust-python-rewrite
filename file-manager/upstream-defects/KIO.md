# KDE KIO / Dolphin defect review

## Checkpoint 1 · 22 December 2026

- Source: https://github.com/KDE/kio (public mirror of KDE's KIO repository).
- Local partial clone: `raw/kio`, no checkout.
- Retrieved HEAD: `bdb0fa58f369974484d6e92c257fcc6423c963e9`, 22 December 2026.
- 9,159 commits reachable from HEAD. Two initial bounded subject/message searches returned 65 and 45 candidates respectively, with overlapping results. Four changes selected for initial patch inspection. This is a partial review of commit descriptions and relevant patch portions, including added tests where present. No upstream tests ran.
- KIO is a reference implementation, with no planned runtime dependency. Dolphin application history and linked KDE issue threads have yet to be reviewed.

## Findings and proposed test coverage

### UP-KIO001 — removable destination flush on error or cancellation

Source: [526201af02ccb49050d4fda24a914a485a2715a6](https://github.com/KDE/kio/commit/526201af02ccb49050d4fda24a914a485a2715a6), 26 October 2026; linked [KDE bug 281270](https://bugs.kde.org/show_bug.cgi?id=281270).

Previously, a failed or cancelled multi-file operation could bypass the successful-job flush step. Earlier copied files might still be dirty in memory, and cross-volume move sources awaiting the flush remained in place. The patch adds error-path flushing, detached flush work following cancellation and source handling after successful flush. It adds tests for a later conflict and cancellation of a move after three small files transfer. The added tests check file presence, source presence and a flush message; they provide no independent power-loss proof.

Applicability: D/F, G1 durability boundaries, G3 partial copy, G6 cross-volume move and G9 safe eject. Related F06, F21, M08, M09, X07, U05–10 and AR04–05. Our per-item durable commit policy should avoid relying on a success-only batch flush.

Proposed fixture: copy three small files to the test volume, start a fourth larger file and cancel, fail or disconnect at its publication/sync boundaries. Independently verify the first three committed items, the incomplete item and the untouched suffix. Confirm that an eject request cannot report safe removal while required writes or unresolved synchronization are outstanding. Separately inject EIO during reconciliation and interruption during recovery. In move variants retain any uncommitted source, and ensure a deferred source-removal decision cannot run on a changed source or destination. No detached deletion based solely on historical metadata or a successful flush. Repeat after recovery and qualified remount. Pending.

### UP-KIO002 — path substitution during copy and replacement

Source: [16a6b026ad5da6d261ee42307036e9479f4d573d](https://github.com/KDE/kio/commit/16a6b026ad5da6d261ee42307036e9479f4d573d), 13 August 2026.

The patch anchors destination work to an open directory descriptor, uses descriptor-relative existence and create operations, moves metadata operations to open file descriptors, and stages regular-file replacement before renaming over the old name. The previous path-based checks and operations could resolve a substituted directory or name. A separate CIFS path uses in-place handling. Holding a parent descriptor helps avoid path redirection but does not prove the directory is still at its originally selected path. The replacement rename alone does not compare the final binding atomically with the object originally approved.

Applicability: E/D, G1 containment, G4 metadata, G5 replacement. Related N03–04, P09–10, AR09–10, AR14 and contract C06b.

Proposed fixtures: swap an ancestor with a symlink, rename a pinned destination directory out of the intended tree, and substitute the stage output name after opening it but before metadata application or publication. Inject permission or sync errors after metadata changes. Inspect the untouched rival tree and the original directory independently, and ensure no mutation of unauthorized objects. An identity change before publication must stop the operation and preserve evidence. Qualify same-path remount variants separately. On replacement, retain displaced old/third-party content under the already specified C06b policy. CIFS mutation remains deferred. Pending.

### UP-KIO003 — non-overwriting rename race

Source: [88ef880cdab56281b003d53d93404c1c7c5581dc](https://github.com/KDE/kio/commit/88ef880cdab56281b003d53d93404c1c7c5581dc), 19 October 2026.

Before the fix, a destination inserted between an existence check and ordinary rename could be overwritten. The patch uses RENAME_NOREPLACE, preserves the reported EEXIST outcome even if the rival vanishes before diagnostic checks, and falls back to the prior sequence if the flag is unavailable. Our contract deliberately refuses an unsupported no-replace publication rather than relying on a check followed by ordinary rename.

Applicability: D, G1 atomic publication, G2 Keep Both, G6 rename. Existing P08–09, F19, X02 cover the principal mechanism.

Proposed additional variant: arrange EEXIST from a real competing publication, then remove or rename the competing entry between the syscall result and error handling. Require the original attempt to remain a conflict or an independently authorized atomic retry. Preserve any third-party name and the source; no blind fallback. Also exercise unsupported-flag responses (EINVAL/ENOSYS and other qualified unsupported errors) and verify zero unauthorized namespace changes even when the final name looks free. Pending.

### UP-KIO004 — partial deletion and stale directory state

Source: [6e58b9abbc2d13e949d00383ca96c4b4aa39c7da](https://github.com/KDE/kio/commit/6e58b9abbc2d13e949d00383ca96c4b4aa39c7da), 13 June 2026; linked [KDE bug 424545](https://bugs.kde.org/show_bug.cgi?id=424545).

Previously the directory removal notification was sent only for successful overall jobs. A partially failed deletion could leave a view displaying names that had already been removed. The patch accumulates removed URLs and notifies on error. Its test removes a permitted file before hitting an unwritable parent during directory removal, then checks actual inventory and the removal notification.

Applicability: F/A, G7 deletion and G10 headless event contract and UI reconciliation. Related D09, X03, S06, H04. Stale listings can also affect later selection and destructive commands.

Proposed fixture: authorized deletion of two synthetic items, one removable and one protected. Require the first actual removal to have an individually recorded result and event, the protected item and guards to survive, and the aggregate job to report partial failure. Verify two subscribed views converge even if events are delayed, duplicated or lost and the job owner restarts. Reconcile against actual directory state after reconnect/overflow. Attempt a destructive operation on the stale selection after another inode appears under the old name; require identity revalidation rather than deletion of the newcomer. Pending.

## Checkpoint 2 — merge decisions, progress and cancellation

Three additional patches examined (seven total).

### UP-KIO005 — merge approval affects batch scheduling

Source: [c1e01198b90e2e1b1fba5eb28b465a5cc6a6950d](https://github.com/KDE/kio/commit/c1e01198b90e2e1b1fba5eb28b465a5cc6a6950d), 2 December 2026.

Approving a directory merge placed the directory on an overwrite list, which disabled batched transfers even for missing files. The patch keeps batching eligible and lets existing child files defer to individual decisions. The regression uses ten source files, three old destinations and two distinct conflict responses (merge, then overwrite all), verifies content and observes that batching occurred.

Applicability: A/D, G3 incremental merges and G5 approved replacement. Related IC06, IC08, IC13, P05–06. Distinguish directory merge permission from child replacement permission.

Proposed fixture: merge nested existing folder with missing, identical, changed and protected children. Approve merge alone, then approve a specific changed child or a precisely scoped overwrite-all decision later. Verify that missing items remain eligible for the selected efficient transfer path, existing children follow individual decisions and protected/destination-only entries survive. Repeat with batching disabled and compare exact manifests and decisions. Include late conflicts and cancellation. Track throughput for comparison, with no performance claim until measured. Pending.

### UP-KIO006 — progress arithmetic after Skip

Source: [014ca208d7bb2c9e29aa4ec6787d77138b710865](https://github.com/KDE/kio/commit/014ca208d7bb2c9e29aa4ec6787d77138b710865), 5 September 2026.

Three fixes address unknown-size items being subtracted from totals in which they were never included, partial bytes remaining in completed-work accounting after a failed item is skipped, and per-file message storms when a subtree is skipped. The patch modifies accounting and batching of progress notifications; it adds no test in this commit.

Applicability: F/A, G1/G2 counters, G3 subtree skips and G10 progress delivery. Related H01, H04, P05, IC04, IC11. Our attempted transfer budget must still count bytes written before failure or skip, even if they do not belong to committed output or the remaining work estimate.

Proposed fixture: combine an unknown-size/unstatable item, an interrupted partially transferred file and a directory skip over thousands of entries. Separately check original planned values, actual attempted bytes, committed bytes, remaining known/unknown work and per-item outcomes. Include zero-size and very large values to catch overflow and division by zero. Ensure bounded progress message frequency while preserving terminal outcomes. No misleading 100% commit verdict and no reset of chargeable work on skip. Pending.

### UP-KIO007 — cancellation cleanup timing and ownership

Source: [7a79f15314808b6977da2ab480686c769efb86a6](https://github.com/KDE/kio/commit/7a79f15314808b6977da2ab480686c769efb86a6), 10 March 2019.

Historical fix removed incomplete local output on cancellation, choosing the destination or its .part name based on the overwrite flag and in-progress state. Its tests cancel after observing progress, with and without suspension, and with and without overwrite. The patch performs path-based deletion before delegating to the base kill method. This historical version provides a useful test mechanism but does not establish ownership or quiescence sufficient for our cleanup contract.

Applicability: D, G1 cancellation and G5 replacement. Related AR01, AR02, AR09–13, Q01–03. Preserve the independent worker-exit and full staging inventory checks.

Proposed fixture: cancel during an actual active write, cancel a suspended worker and cancel immediately after the last progress update but before verified commit. Add a substituted partial path, source removal/change and a foreign file in stage as separate variants. Confirm all controlled writers exit before cleanup can start. Independently verify original, old destination if applicable, stage ownership and surviving versions. Retain ambiguous data and repeat recovery twice. Pending.

## Resume

Next inspect high-risk candidates 74ec8a413 (batch overwrite), 3ae41a40e (worker batches), 49547477f (overwrite test timing), f34c2cf0a (safe overwrite), d248949ee (CIFS replacement behavior), 8201e3391 (mount metadata) and bf22fdb72 (unique mount ID). Review linked issues, source path history and regression tests to determine actual applicability. Then inspect Dolphin frontend history for selection/clipboard/conflict interactions before advancing to GIO.

Reproduce search:

```sh
git -C file-manager/upstream-defects/raw/kio log HEAD --format='%h %cs %s' --regexp-ignore-case --grep='data loss\|disk full\|ENOSPC\|overwrite\|truncate\|partial file\|copy.*fail\|move.*fail' -n 65
git -C file-manager/upstream-defects/raw/kio log HEAD --format='%h %cs %s' --regexp-ignore-case --grep='symlink\|same file\|mount point\|cancel.*copy\|copy.*cancel' -n 45
```

All seven findings are planned local coverage refinements. No Shell Lab failure or test pass was established by these upstream batches.


## Checkpoint 3 · Destination names, selection cache and skip scope

Five additional patches inspected (12 total across KIO checkpoints). Read relevant worker and copy-job changes and selected upstream test additions. This batch focuses on data preservation and complete per-item results; no upstream or local tests ran. Retrieved HEAD remains bdb0fa58.

### UP-KIO008 — renaming an incompatible directory name must update its descendants

Source: [b0a4b11ba79026ba3c1f61456d0755d468e1da3f](https://github.com/KDE/kio/commit/b0a4b11ba79026ba3c1f61456d0755d468e1da3f), 3 December 2026. The patch routes a changed directory destination through renameDirectory rather than changing only the directory entry. The added test simulates a FAT destination and checks that nested files land under the renamed folder, for both single-name and apply-all decisions. It checks existence, while our oracle must additionally verify contents and complete inventory.

G2/G3/G4, D/F, N12–14, IC08/13. Name conversion remains a separate explicitly approved policy. If supported, a directory mapping must consistently apply to all descendants, retain their original relative names in the manifest, and validate resulting conflicts before publication. Include nested incompatible names, multiple source names converging on the same destination name, and a later failure. Preserve source and existing destination objects, report each mapped/omitted entry. Pending.

### UP-KIO009 — apply-all invalid-name responses affect scheduling and accounting

Source: [7c05286a544786e6e6a53179750d1245c3ccfb70](https://github.com/KDE/kio/commit/7c05286a544786e6e6a53179750d1245c3ccfb70). Reviewed the batch response changes and added parameterized tests. Applying Skip All or Replace All for incompatible names individually could end each batch and repeat decisions. The patch applies the answer to matching pending items, accounts skipped bytes only when known, and leaves incompatible-link decisions separate. This is both an efficiency example and a reminder to bind each apply-all choice to the particular conflict class.

G2/G3/G10, D/F/A, P05, H03–04, N12/N14, IC13. Distinct answers for invalid filename conversion, unsupported link type, occupied destination and metadata conversion must not automatically authorize one another. Qualify mixed valid/invalid names, unknown sizes, later conflicts, and an interrupted retry. Require complete item ledger and stable decisions within approved scope. Pending.

### UP-KIO010 — listing-root cache item cannot provide the copied folder basename

Source: [9d853f042105273b132a6881a88734376138770f](https://github.com/KDE/kio/commit/9d853f042105273b132a6881a88734376138770f), KDE bug 527143. KIO's listing cache could represent a directly viewed directory by the name `.`. A copy job reused this entry as source metadata, losing the directory name needed for the destination. The fix obtains fresh stat data for this cache case. Its test lists a source without first listing its parent, then confirms the copied directory and nested items exist under the expected name.

G3/G10, D/F, S06, R09, IC08. A listing representation does not determine mutation identity or destination basename. Test copying a directory selected from an ancestor view, a directory opened directly, a breadcrumb or location entry and a refreshed listing after rename. All equivalent selections must resolve to the same actual object and appropriate basename; stale or ambiguous selection must be reported instead of copying an unintended layout. Verify exact relative inventory and bytes. Pending.

### UP-KIO011 — skipping a directory accidentally skips similarly named siblings

Source: [b00b1a65344ab701d3d8c3d529177f9c640fe1bc](https://github.com/KDE/kio/commit/b00b1a65344ab701d3d8c3d529177f9c640fe1bc). Reviewed the two skip-list changes that append the directory separator before matching descendants. An unqualified path prefix could match another sibling name. G3, F/D, P05–06, H04, IC10/13. Model skipped subtrees using components and approved directory identity. Qualify several siblings with common textual prefixes and distinct nested files, both single Skip and Skip All. Only selected subtree entries are skipped; unrelated siblings follow their own decisions. Count skipped and committed entries separately. Pending.

### UP-KIO012 — case-only rename needs filesystem-qualified semantics

Source: [2c4d875c3ee4ff6696a8c35d82e2c73a969462e8](https://github.com/KDE/kio/commit/2c4d875c3ee4ff6696a8c35d82e2c73a969462e8), 17 May 2020. Reviewed both copyjob and the historical file worker changes. A case-only rename on a case-insensitive filesystem was moved into the file worker instead of retrying it at the generic job layer; the commit comments identify why a copy-and-delete fallback is inappropriate for this case. The historical Qt rename behavior does not establish our own atomic no-replace or recovery contract.

G2/G6, D/F, S11–12, C08, N10. Qualify case-only rename on actual supported case-insensitive filesystems, distinct case-sensitive names, no-op and actual occupied names. Require the intended surviving identity, content and final spelling; any multi-step operation needs its own safe interruption and recovery agreement. Unsupported combinations refuse without destructive fallback. Pending.

### Resume

Next examine the earlier candidate list for batch replacement, cancellation, completion accounting and filesystem capability discovery (74ec8a413, 3ae41a40e, 93c22f765, 41c0bcc78, 49547477f, f34c2cf0a, d248949ee, 8201e3391, bf22fdb72). Review Dolphin's separate application history for selection, clipboard and job ownership after that. Linked issue discussions and remaining patches still need review. No new fixture result is established.


## Checkpoint 4 · Batch scheduling, completion and cancellation

Four additional commits examined (16 across KIO checkpoints). Reviewed coordinator changes and relevant test additions, including the overwrite-batch test changes. Full worker implementation review remains pending. No upstream or local tests ran.

### UP-KIO013 — batch fallback requires a defined capability and result contract

Source: [3ae41a40ebe56628157d31b8dfb9a5fd2e7cae24](https://github.com/KDE/kio/commit/3ae41a40ebe56628157d31b8dfb9a5fd2e7cae24), 21 November 2026, KDE bug 342056. KIO groups eligible local regular files into batches of up to 512 entries, defers incompatible items and falls back to individual operations on an unsupported command or error. Initial eligibility excludes various filesystems and decision modes. This is a useful performance reference, but absence of a response cannot by itself prove no mutation occurred. The follow-up below addresses partially successful batches.

G0/G3/G4, D/F/A, F19/F21–22, IC10–12, N34. If a later batch worker is introduced, establish support before dispatch, bound each batch and keep a stable per-item manifest and operation ID. Test unsupported capability refusal, deferred items, mixed filesystem profiles and incomplete result delivery. A fallback may continue only after reconciling actual effects and committed items. Compare with individual-copy behavior on the same inputs. Current copy-v1 remains one item at a time. Pending.

### UP-KIO014 — partial batch completion and cancellation must survive result delivery failure

Source: [3f14b1d5ea922142126045b072cdf95d81c906a9](https://github.com/KDE/kio/commit/3f14b1d5ea922142126045b072cdf95d81c906a9), 21 November 2026. The follow-up records completed batch indices as progress arrives, ignores duplicates and out-of-range indices, retries only unreported entries after a batch error, and treats cancellation as a terminal cancellation rather than continuing through the per-file fallback. It retains flush metadata when killing the job. Added tests check per-file completion signal count, source/destination lists, and confirmed cancellation. Our contract must independently establish durable per-item completion; a progress packet is evidence of a worker report and cannot replace the journal and verification.

G1/G3/G6/G9/G10, D/F, F20–22, H01–04, IC10, AR15, UP-KIO001/006. Test a partial batch followed by an error, completion lost before acknowledgement, duplicate or stale notifications, and cancellation with work still outstanding. Verify committed prefix, uncommitted items and untouched suffix independently; retain any data pending reconciliation. No duplicate publication, no additional scheduling after accepted cancellation, and no safe-eject notification before required synchronization. The current single-item operation already needs reliable receipt replay. Pending.

### UP-KIO015 — current item and completed count must remain separate

Source: [93c22f765c5f81c6e76ae9c971e2192ce614235c](https://github.com/KDE/kio/commit/93c22f765c5f81c6e76ae9c971e2192ce614235c), 5 September 2026. Previously the active file was included in the internally processed count, resulting in premature 100% progress for empty files and inflated counts after cancellation/error. The fix retains a separate active-item flag. The regression uses 200 empty files, requires multiple actual progress samples and compares counts against completion signals. It also checks that reported progress is monotonic during that fixed-work success case.

G1/G3/G10, F/A, K03, H01/H04, IC11, UP-KIO006, UP-RS022. Use zero-byte files and empty directories, fixed-size and mixed-size workloads, plus cancellation before the final item completes. Maintain separate counts for current item, committed files, skipped, failed and remaining work; a percentage for work handled is not a durable-success verdict. For changing work estimates, report meaningful adjustments rather than enforcing misleading monotonicity. Pending.

### UP-KIO016 — batch replacement requires the same object-type and preservation policy as single copy

Source: [74ec8a41312cb2d1f1244e475d4452beca8bb04b](https://github.com/KDE/kio/commit/74ec8a41312cb2d1f1244e475d4452beca8bb04b), 2 December 2026. Reviewed commit description and added test portions for existing regular files, symbolic links, folders, self-copy and named pipes. The tests show that batching should maintain the same conflict/type behavior as individual operations and assert that the specialized path actually ran. The historical replacement approach in KIO is not evidence of our proposed durable displaced-object preservation contract.

G3/G5, D/F, P03/P05/P07/P09, M05, IC08/13, C06b. If batching is later added, exercise each approved conflict class in the batch and the ordinary path using the same independent expected inventory. Preserve unrelated directory contents and referenced objects, refuse unsupported types or self-copy, and keep the approved replacement authority bound to the correct item. Verify that an optimization does not silently bypass per-item conflict decisions, recovery or required metadata. The G5 replacement gate remains closed pending its own protocol qualification. Pending.

### Resume

Follow up on the actual batch worker implementation and test cases for unreadable input, partial output, deferred entries and filesystem eligibility. Remaining source candidates include 41c0bcc78 (self-move), 49547477f (overwrite test timing), f34c2cf0a (safe overwrite), d248949ee (CIFS behavior), 8201e3391 and bf22fdb72 (mount metadata). Then inspect the separate Dolphin source history. This checkpoint establishes proposed requirements only.


## Checkpoint 5 · Worker implementation and filesystem capability decisions

Six additional commits inspected (22 across KIO checkpoints), with relevant portions of the previously reviewed batch progress commit revisited. No upstream build, runtime test or local fixture executed. Historical behavior below is attributed to the specific reviewed revisions rather than assumed to describe every current KIO path.

### UP-KIO017 — batch execution order and error scope must remain explicit

Source: [44a9e0fef857280413ae14a0df8277b8398df1f6](https://github.com/KDE/kio/commit/44a9e0fef857280413ae14a0df8277b8398df1f6). Reviewed file_unix_copy.cpp batch engine. It retains one source and destination directory handle, reuses them across adjacent operations, groups work by source path while retaining request indices, defers network/slow mounts, distinguishes source-local failures from destination/resource errors that stop the batch, and checks cancellation between items. The progress follow-up [3f14b1d5ea922142126045b072cdf95d81c906a9](https://github.com/KDE/kio/commit/3f14b1d5ea922142126045b072cdf95d81c906a9) announces the need for flushing before the first removable-device transfer so cancellation preserves that obligation.

G0/G3/G4/G9, D/F/A, F04–07/F21–22, N30/N34, IC10–12, UP-KIO013–14. Prioritize error classification, actual per-item execution order, bounded handle reuse and durable receipts before considering throughput optimizations. A reordered batch needs an exact committed item set, not an assumed prefix of the user's selection. Serial fixtures can retain their known execution prefix; reordered fixtures must record and independently confirm actual admission order. Separate source-only read failure, destination ENOSPC/EDQUOT/EROFS, descriptor exhaustion, cancellation and slow/unsupported destination behavior. Preserve committed items, retain uncommitted source data and reconcile before retry. Current copy-v1 remains a single item per job. Pending.

### UP-KIO018 — mount discovery can block unrelated local operations

Sources: [bf22fdb72b361273987f37a9dc2001cbf9f07f85](https://github.com/KDE/kio/commit/bf22fdb72b361273987f37a9dc2001cbf9f07f85), 18 October 2026, and [8201e33918f834815e416dcbc77928d79656a739](https://github.com/KDE/kio/commit/8201e33918f834815e416dcbc77928d79656a739), 22 December 2026. Reviewed kmountpoint.cpp changes. The earlier patch replaces a whole-table path-probing lookup with statmount by unique mount ID when supported. Its commit reports that an inaccessible network mount caused a lookup for a local disk to block for over 15 seconds. The later patch introduces an internal mount-table read mode that avoids probing mount roots and expanding GVfs paths. The original public behavior remains available. The first patch also retains a Btrfs-specific device lookup and fallback on systems without the needed syscall/fields; these are important limitations. Treat statmount as an evaluation candidate, subject to kernel and runtime qualification.

G0/G9/G10, F/A, R12–13, U16–18, X03, UP-RS033–34. Separate mount metadata discovery from optional filesystem probing. Use subscribed mount/service events to invalidate cached generations, bounded background queries for volume detail, and a responsive local view when a different location is unavailable. Test an inaccessible mount while listing an unrelated local directory, unsupported kernel capability, stale mount metadata after remount/move, and late discovery results. Report unavailable/unknown observations and avoid deriving write authority from labels or cached capabilities. Do not introduce periodic service polling. Pending.

### UP-KIO019 — preservation policies cannot relax on ENOSPC or a filesystem-specific fallback

Sources: [f34c2cf0abf12a96806f9eaac5153dd764ea2215](https://github.com/KDE/kio/commit/f34c2cf0abf12a96806f9eaac5153dd764ea2215), 3 March 2019, and [d248949eea3e3dcbb9283f30eebcb9ae86412cd1](https://github.com/KDE/kio/commit/d248949eea3e3dcbb9283f30eebcb9ae86412cd1), 24 August 2023, KDE bugs 125102 and 454693. The 2019 patch introduced separate output when replacing a regular file, but its disk-full fallback attempted removal of the old destination and its final placement failures were warnings in the reviewed implementation. The 2023 patch excluded CIFS/SMB3 from staged replacement in favor of direct overwrite because an existing open file could remain visible after unlink. These are historical policy trade-offs, not guarantees that meet Shell Lab's preservation contract. Later KIO changes need separate applicability review.

G0/G5, D/F, F01/F06/F19, P03/P12, C06b, U16–17. Require adequate staging capacity and a qualified replacement protocol before allowing replacement. Insufficient resources must retain the old destination; no automatic destructive space reclamation. A filesystem that cannot support the approved protocol must refuse the operation or offer an independently qualified non-destructive alternative. Distinguish name visibility, namespace result, open-handle lifetime and durable completion. For network filesystem mutation the product currently defers support, so no CIFS overwrite fallback is proposed. Add explicit old-destination inventory checks and failure/refusal outcomes to later replacement qualification. Pending.

### UP-KIO020 — timing-based observation of staging can be misleading

Source: [49547477f214b1a1163f0f1863317efd56e5e398](https://github.com/KDE/kio/commit/49547477f214b1a1163f0f1863317efd56e5e398), 17 October 2026. The safeOverwrite test observed a progress notification and expected the partial file to still exist, but the worker could complete before the observer handled it. The test change slows down its special test destination. The author reports 13 failures in 40 heavily loaded runs before the change and none in 40 afterward. This shows why progress notification arrival is insufficient evidence that an internal operation is paused at the desired boundary. The result is reported upstream evidence, not a local run.

G0/G1/G5, F/A, F12–15, AR01–16, UP-RS035. Retain deterministic barrier handshakes and independent fault confirmation for interruption fixtures. Test under fast and slow workloads and report missed barriers or untriggered injections explicitly. A progress notification alone cannot establish the worker's current state, and a timing sleep cannot prove the fault fired. Use the existing G0 negative-control rule to qualify these adapters. Pending.

### Resume

Remaining KIO candidates include 41c0bcc78 (self-move), b67fffac2 (remote storage classification), reflink/sendfile changes and writeback-window behavior. Review applicable performance mechanisms without adopting new copy accelerators into copy-v1. Next begin the separate Dolphin application history, with source selection, clipboard and job ownership. The issue discussions and broader KIO history remain incomplete.

## Coverage consolidation

The [KDE coverage index](KDE-COVERAGE.md) maps the current KIO and Dolphin finding IDs into shared gate requirements. Broader source and issue review remains open.
