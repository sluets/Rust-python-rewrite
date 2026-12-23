# File manager master validation plan

22 December 2026 · Independent review of checkout `30e9c52` · **Copy-v1 qualification open**

The current engine is suitable for isolated synthetic testing. Keep it there until the loss, cleanup, concurrent-change and recovery cases below pass. The [product design](DESIGN.md), [operation contract](BACKEND-CONTRACT.md), [copy milestone](COPY-MILESTONE.md) and [storage and endurance rules](BACKEND-VALIDATION.md) govern agreed scope. This review combines Grok's scenarios, Claude's revisions and additional implementation findings. Proposed gates and exclusions are review decisions for planning. They grant no permission to modify drives or deploy features.

## Decision and evidence

Retain the standalone Rust coordinator, pinned unmodified rsync worker, private destination staging, independent verifier and durable intent journal. The [earlier utility comparison](UPSTREAM-RESEARCH.md) supports keeping transfer separate from the authority to publish or remove. The largest risk is how the coordinator decides what it may discard after the world changes. Repeating a successful transfer cannot exercise those decisions.

**Observed on the laptop.** See [verification ledger](../FEATURES.md) for the first three reproductions. The following are proposed permanent regressions. All start with single-link S containing `new\n`, D absent, two intact guards and a fresh journal. T includes the private directory and its contents. Preserve all unlisted paths and external changes. Require zero surviving workers. Check immediately, after recovery and again after a second recovery.

| ID | Injected change and observed outcome | Required result |
|---|---|---|
| AR01 | After synced publish intent remove S, then cancel. Cleanup discarded the verified T and recorded cancellation | S absent, D absent, T original retained, journal records SourceMissing, RecoveryRequired |
| AR02 | After stage registration add unrelated .f.unrelated and cancel. Cleanup removed it | S original, D absent, T and foreign file intact, record ownership ambiguity, RecoveryRequired |
| AR03 | After Published before sync rewrite D in place to `bad\n`. Engine reported Copied. Independent comparison caught it | S original, D external bytes, retain empty stage and flag changed destination before durable commit, RecoveryRequired |
| AR04 | After CleanupIntent remove D. Engine returned Copied and replayed it twice | S original, D absent. Preserve historical commit and report observed disappearance separately. No recreation or source removal |
| AR05 | Same point, move D aside and install identical bytes under a new inode. Same Copied replies | Keep S and both external names. Flag changed binding. No authority to delete S |
| AR06 | Kill after synced intent, append a syntactically valid checksummed record 7 claiming Finalized Copied. Two recoveries returned Copied with D absent | Reject illegal history. S original, D absent, T original, journal untouched, RecoveryRequired on both attempts |
| AR07 | At synced intent add D containing `other` and remove S, then continue. Engine and both recoveries returned RecoveryRequired | Preserve D external and T original with S absent. Retain as a positive control beside AR01 |
| AR08 | Continue normally at synced intent. Copied with correct S and D, then two Copied replays | Preserve both files, T absent, Finalized Copied once. No second transfer |

AR04–08 used the existing release binary and fresh repository fixtures. AR04–05 occur **after** DestinationDurable. An outside edit after commit does not retroactively invalidate the transfer. Define a receipt as a historical fact tied to a job, object identity and commit boundary. A current availability check has its own observation time. Revalidate the live destination again for any destructive follow-up. AR06 is a deliberate semantic test of the reader, with no evidence of naturally occurring journal forgery.

### Required AR regression fixtures

Plan a separate `fixtures/ar-v1.json` using the [copy-v1 oracle format](fixtures/copy-v1.json). AR01–08 are observations awaiting executable regressions. AR09–16 below are proposed tests with no results yet. Use qualified names such as `review:K01`, `copy-v1:K01` and `ar-v1:AR01` in reports. Preserve the existing IDs.

For each case declare the starting manifest, exact barrier and actor, ordered mutations and response, independent evidence that each action occurred, interrupted inventory before recovery, immediate result if delivered, and exact inventory, journal state, reason and verdict after each of two recoveries. Include guard bytes, unexpected entries, identities, metadata and outstanding workers. Derive expected changes from the fixture and independent observations. Never learn the expected inventory from the coordinator. The second recovery must leave the first recovery's data and decisions unchanged, with no duplicate commit, cleanup or worker. Pair each interference case with an unchanged control.

| Existing barrier | Action for the observed cases above |
|---|---|
| `after_sync_and_publish_intent_before_rename` | AR01 remove S and cancel. AR06 kill and append the [invalid sequence 7](../FEATURES.md). AR07 create rival D, remove S and continue. AR08 continue unchanged |
| `after_stage_identity_record_before_spawn` | AR02 add the unrelated file and cancel |
| `after_published_record_before_parent_sync` | AR03 overwrite D in place and continue |
| `after_cleanup_intent_before_rmdir` | AR04 remove D. AR05 rename D aside and recreate it with identical bytes. Continue in both cases |

| ID | Required injection point and action | Required outcome after reconciliation |
|---|---|---|
| AR09 | After inventory approval before first unlink, insert a foreign entry | Stop before unlink, keep original and foreign entries, RecoveryRequired |
| AR10 | At the same pause move the staged file aside and substitute a byte-identical inode | Keep both objects and S, D absent, RecoveryRequired |
| AR11 | At synced publish intent overwrite S with different bytes, then cancel | Keep changed S and complete original T, D absent, RecoveryRequired |
| AR12 | Cancel with intact S, kill coordinator after authorized staged file unlink before rmdir | Keep S, D absent, finish only proven empty-directory cleanup, finalize CancelledBeforeCommit once |
| AR13 | Interrupt cancellation after durable cleanup intent, then kill recovery after unlink before rmdir | Same as AR12 after two subsequent complete recoveries, including original cancellation reason |
| AR14 | After final verification before durable acknowledgement move D aside and substitute another inode | Keep S and both names, retain stage evidence, RecoveryRequired |
| AR15 | Kill at `after_final_record_before_result_delivery`, resubmit same ID and request twice | One published identity, one terminal record, same receipt. Reject changed request under that ID without mutation |
| AR16 | Kill after synced publish intent, substitute a different volume at the same mount path before recovery | Neither volume changed by recovery, original stage retained, journal preserved, RecoveryRequired |

Add missing pauses and request replay support before claiming coverage. AR16 needs an isolated authorized mount fixture. Check both volumes independently, including the original after it becomes accessible again.

### Coordinator cleanup contract

Cancellation, worker failure, publish conflict and restart must use the same decision in this order. Capture the intended verdict and reason before cleanup. Quiesce all writers the job controls. Validate journal history, mount and parent bindings, then inventory the **whole** stage before removing any entry. Compare identities, links, bytes and supported metadata with independently recorded expectations.

| First matching condition | Decision |
|---|---|
| Invalid history, uncertain ownership, unexpected item, unbound mount or worker still active | Retain everything and report RecoveryRequired with the specific reason. Leave invalid history untouched |
| Published binding or content changed before durable commit | Preserve all surviving versions and report RecoveryRequired |
| Removing staged data could discard the only original, including when S exists but changed | Retain it and report RecoveryRequired. Treat unreadable evidence as uncertainty |
| Durable commit already proven | Preserve the receipt. Report current availability separately. Only an independently proven empty owned stage is eligible for routine removal |
| Precommit failure with unchanged verified S and fully owned disposable residue | Persist cleanup intent with original verdict, reason and authorized inventory. Remove only those objects, sync affected parents and finalize the original outcome |

Revalidate before each destructive step. Inventory checks alone leave a race between checking a name and unlinking it. If the implementation cannot protect that binding for the operation, retain the object and require recovery. On restart accept only a proven prefix of authorized removals, recheck the remainder and preserve unexplained differences. A receipt never authorizes a later source deletion.

## Independent engineering review

1. **Cleanup is a destructive operation.** [clean_stage and finalize_failure](backend/src/main.rs#L543) inspect entries and unlink in the same loop. A late unexpected item can surface after earlier removals. Verify the entire inventory first, including object provenance, links, volume, file identities and whether a unique recoverable version survives. Register each owned object or retain ambiguous worker residue. Recheck at each mutation and stop on changes. Test every permutation of foreign and owned names. An empty stage at publication can gain a foreign file before cleanup. Apply the same rules there.
2. **Shared failure path.** Route cancellation, worker failure, publication conflict and restart through the same preservation decision. A worker error can leave a complete original even before Verified. Check the surviving bytes against the original manifest before discarding them. When unverifiable, preserve. For recovery after a second interruption, persist the intended verdict and reason alongside cleanup intent. Today's [failure cleanup](backend/src/main.rs#L571) loses that distinction if interrupted before Finalized.
3. **Identity and time.** Reopen the final name relative to its verified parent, check identity and stable metadata around hashing, sync both changed parents and validate again before durable acknowledgement. Test held-open writers as well as name swaps. No final lookup can freeze an independent writer. Restrict automatic source removal to an enforceable policy or retain both and report why. A hash of individual live database files cannot establish a consistent application snapshot.
4. **Journal acceptance.** [Journal::load](backend/src/main.rs#L342) checks sequence and digest. Validate schema and supported version, request binding on every record, stable job/item identities, legal transitions, required evidence, allowed reason/verdict pairs and terminal uniqueness. Require durable parent entries for newly created journal directories. Distinguish a pending scratch record from a corrupt committed tail. Test missing middle, missing last, reversed, duplicated and well-formed impossible histories. Use known legacy readers or preserve unknown histories for review. Never derive signaling or deletion authority from unvalidated records.
5. **Independent recovery.** Persist operation ID, item ID, attempt and immutable request digest. Same ID plus different request must fail. Retry of the same ID returns its receipt or reconciles its open intent. Support headless discovery of unfinished jobs after GUI exit. Validate mount generation, boot and ownership before acting. Keep unresolved records and retained objects together. Compact only finalized history after acknowledgement under an explicit retention policy. Crash-test compaction itself and preserve enough receipt information to deduplicate retries.
6. **Worker and lock scope.** Today's [lock](backend/src/main.rs#L443) serializes one run. Test distinct journal roots targeting the same object. Start with one mutation authority across cooperating windows. Later permit disjoint jobs with ordered reservations for names, subtrees, aliases and source removal. The filesystem still arbitrates external writers. Test cancellation while blocked in transfer or hashing, stale worker IDs, missed completions and adapter timeouts. Count descendants before and after [supervisor intervention](run-validation.py#L263). Record rescued runs separately from clean worker exits.
7. **Paths and devices.** Keep raw names lossless through requests, storage, selection, replay and display. Refuse ambiguous conversions. Resolve each component under verified handles, track mount changes including bind mounts and test ancestor moves after open. Check what the external helper actually opens. The [worker](backend/src/main.rs#L636) hashes an open rsync file then launches by path. Bind execution to the qualified object or detect substitution. Test source replacement between selection and worker open, including identical bytes with a new identity. Carry the selected object's identity in the request.
8. **Harness containment.** [Rolling reclamation](run-validation.py#L803) claims the case directory then recursively removes contents. Test a late child, nested mount or substituted subtree after the batch check. Preserve unfamiliar entries. Anchor fixture creation and cleanup to authorized roots throughout. Recheck drive and journal identities during long cases. Test changed UUID, cloned label, same path and remount separately. Mount events invalidate cached state. Device events alone cannot authorize writes.
9. **Usability and integration.** Subscribe before enumeration. Reconcile buffered events against generations, drop stale responses and resnapshot on overflow or reconnect. No periodic service queries. Selection follows identity through sorting and refresh. A disconnected location visibly becomes unavailable. Cancel outdated listings and previews with bounded work queues. Keep the job owner independent of window lifetime. Define close, quit, logout and conflict timeout behavior. A lost UI reply must never repeat a completed operation.
10. **Performance and maintenance.** Instrument fixture generation, process launches, transfer, hashing, journal sync, publication, reread and cleanup separately. On the clean path each record checksum launches sha256sum, in addition to payload checks, executable verification and rsync. Measure before changing that design. Compare per-file and grouped staging on the same manifests, with verification and durability enabled. Measure elapsed time, CPU, peak and settled RSS, descriptors, child count, journal bytes, physical allocation and cancellation latency. Test 1, 1k and 100k tiny entries, deep trees, multi-GB streaming and larger-than-memory datasets under approved budgets. Current [generator](run-validation.py#L595) builds whole payloads in RAM and its recipe peaks at 64 MiB. Use bounded chunks for large cases. Reserve bytes, inodes and journal headroom for all simultaneous jobs, source fixtures and retained copies. Stop scheduling on insufficient reserves.

## Upstream testing reference and endurance

Apply the [maintenance plan](MAINTENANCE.md) when changing dependency pins or releasing a corrected backend. Review affected qualification gates and preserve journal and recovery compatibility across updates.

Initial upstream collection is underway. The [rsync checkpoint](upstream-defects/RSYNC.md) adds proposed variants UP-RS001 (mixed partial-transfer and vanished-source error statuses) and UP-RS002 (source changes between enumeration and transfer). Local fixtures and results are pending. The [review ledger](upstream-defects/README.md) identifies the next collection step.

The [KIO checkpoints](upstream-defects/KIO.md) add UP-KIO001–07, covering error/cancellation durability, destination path substitutions, no-replace rename races, partial deletion notifications, merge decision scope, skip accounting and cancellation cleanup timing. Each has gate mappings, related scenario IDs and proposed fault variants. Local implementation and qualification remain pending.

The [GLib/GIO checkpoint](upstream-defects/GLIB-GIO.md) records UP-GIO001–08, with seven applicable fixture families covering failed-write stream close, Trash metadata, shared watches, symlink move fallback, long names, mount policy and error propagation. The Windows-specific cancellation implementation is excluded. The GIO runtime and local regression fixtures still await qualification.

The [GVfs checkpoint](upstream-defects/GVFS.md) records UP-GVFS001–06, covering sibling mount registration, restore conflict authority, volume-relative Trash paths, false safe-eject notifications, notification callback lifetime and malformed journal parser behavior. These are proposed refinements to existing gate requirements, pending local fixture implementation.

The [Nautilus checkpoint](upstream-defects/NAUTILUS.md) records UP-NAU001–09, including a reverted cancellation cleanup fix, volume Trash containment, extraction failure callbacks, move-fallback decision binding, individual FAT size limits, unknown capacity, incompatible destination types and conflict response state. Local fixture implementation and qualification remain pending.

The [Thunar checkpoint](upstream-defects/THUNAR.md) adds UP-THU001–05, including explicit evaluation of direct-I/O verification (N43), partial-read and fallback error cases, cancellation cleanup, move-fallback decisions and Trash failure authorization. Direct I/O remains an evaluation candidate with qualified remount and power-loss evidence separately required where applicable.

The [Nemo checkpoint](upstream-defects/NEMO.md) adds UP-NEMO001–04, covering prematurely available conflict responses, early mount-removal notifications during eject, cached-write progress and approximate Trash undo matching. These proposals enforce backend validation regardless of UI readiness and require actual completion/identity evidence.

The [Caja checkpoint](upstream-defects/CAJA.md) adds UP-CAJA001–04 for Trash restore paths and raw special characters, eject completion state, and deferred undo deletion authorization. Shared eject and Trash cases should be consolidated by mechanism across projects.

The [PCManFM/libfm checkpoint](upstream-defects/LIBFM.md) adds UP-LFM001–06 for partial cross-device move cleanup, failed cut/paste, cancellation during one large file, progress accounting, Trash drag/drop semantics and uncertain filesystem identity. In particular, partial directory success never authorizes deleting untransferred source children, and unknown device identity cannot authorize a move. Proposed fixtures remain pending.

The [UDisks2 checkpoint](upstream-defects/UDISKS2.md) adds UP-UD2-001–04 as mount integration review prompts: atomic mount-point reservation, owned cleanup after failed mount, honest cancellation outcomes and least-privilege private mount options. Formatting remains outside product scope; no disk mutation integration is proposed.

The [libarchive checkpoint](upstream-defects/LIBARCHIVE.md) adds UP-LA001–04 for extraction safety flags and error propagation, conflicting link metadata, wide entry-count accounting and sparse output semantics. These proposals apply only if archive extraction is accepted into scope and the selected library exposes the relevant behavior; no new dependency is implied.

The [independent upstream audit](upstream-defects/AUDIT.md) verified the original commit references and history inventories, corrected the move gate mapping, and added UP-RS003–04 and UP-NEMO005. Prioritize the pinned-worker source-growth and failure-after-progress cases in G0/G1, along with destination ownership policy. The initial history scan remains incomplete; the audit records pending source and issue review.

The [second rsync checkpoint](upstream-defects/RSYNC.md#checkpoint-2--deeper-transfer-review) adds UP-RS005–11. Qualify cancellation at write-return boundaries, worker temporary-file ownership and mode failures in G0/G1. Review worker-internal cleanup under staging interference, since coordinator recovery cannot reverse an upstream unlink. Later gates cover read-only directory restoration, failed hardlink leader recovery and logical budget admission with independent actual-resource accounting. The pinned runtime remains unchanged.

The [expanded source inventory](upstream-defects/INVENTORY.md) records 18 repositories with 144,483 reachable commits in aggregate. All 18 repositories have initial selected-patch checkpoints. The [finding index](upstream-defects/FINDING-INDEX.md) catalogs 253 unique finding IDs, with source and requirements in each component record.

The [third rsync checkpoint](upstream-defects/RSYNC.md#checkpoint-3--pinned-worker-io-and-namespace-authority) adds UP-RS012–16. Source inspection identifies a G1 authority gap in rsync internal temporary-name cleanup and placement, plus a potentially blocking FIFO substitution at sender open. Require deterministic worker-level fault cases before treating private staging as sufficient containment. Additional cases cover sender read errors, zero-progress writes, directory traversal semantics, files-from completeness and future block checksum resource behavior. No local loss reproduction has been run for these new findings.

The [descriptor lifetime checkpoint](upstream-defects/RSYNC.md#checkpoint-4--descriptor-lifetime-review-sequence-item-1) adds UP-RS017 for empty-file and repeated output-creation failure descriptor accounting. Qualify descriptor limits and adequate journal/recovery capacity under resource pressure in G0/G1 and grouped traversal in G3. The [review sequence](upstream-defects/REVIEW-SEQUENCE.md) records the remaining topics.

The [source validation checkpoint](upstream-defects/RSYNC.md#checkpoint-5--source-validation-review-sequence-item-2) records UP-RS018. Carry accepted file identity from selection into the job request, verify the actual source read and preserve retained-source partial move outcomes. Consolidate these requirements with the earlier growth/shrink and independent manifest checks.

The [destination containment checkpoint](upstream-defects/RSYNC.md#checkpoint-6--destination-containment-review-sequence-item-3) adds UP-RS019–20. Distinguish successful transfer from final placement and durability; an unreadable occupied destination remains protected by the conflict contract. Maintain independent destination binding and inventory checks through commit.

The [symlink and traversal checkpoint](upstream-defects/RSYNC.md#checkpoint-7--symlink-and-recursive-traversal-behavior-review-sequence-item-4) adds UP-RS021–23 for invalid link target read results, directory-only recursive scheduling and link/directory timestamp policy. Qualify directory-only workloads and preserve exact link target and metadata contracts in G3/G4.

The [temporary-file cleanup checkpoint](upstream-defects/RSYNC.md#checkpoint-8--temporary-file-cleanup-review-sequence-item-5) adds UP-RS024–26 for retry completeness, first-failure provenance and partial-storage creation failure. Preserve the shared cleanup contract, retain uniquely surviving accepted data and distinguish primary operation failures from secondary recovery errors.

The [permission and metadata checkpoint](upstream-defects/RSYNC.md#checkpoint-9--permission-and-metadata-updates-review-sequence-item-6) adds UP-RS027–30 for nanosecond timestamp comparison, metadata ordering, complete attribute inventory and independently qualified destination group inheritance. Preserve the current regular-file profile and qualify additional metadata before enabling broader operations.

The [directory lifecycle checkpoint](upstream-defects/RSYNC.md#checkpoint-10--directory-rename-and-removal-during-jobs-review-sequence-item-7) adds UP-RS031–32 for incomplete delayed deletion queues, deletion accounting and retained directory backup inventory. Require independently verified per-item outcomes and preserve the complete original before destructive follow-up in G5–G7. Current copy-v1 does not enable these destructive rsync options.

The [mount identity checkpoint](upstream-defects/RSYNC.md#checkpoint-11--filesystem-and-mount-identity-review-sequence-item-8) adds UP-RS033–34. Pinned rsync distinguishes filesystem devices, and its one-filesystem option permits same-device bind mounts. Qualify mount-aware traversal and distinguish live mount binding, durable volume evidence and read-only remount verification. AR16 remains required before closing G1.

The [upstream regression checkpoint](upstream-defects/RSYNC.md#checkpoint-12--upstream-regression-tests-review-sequence-item-9) records UP-RS035 and six pinned test-source mappings. Preserve local exact manifest, recovery and fault-confirmation requirements when adapting upstream tests. The 376 enumerated script paths are a source inventory; no test run or full suite assessment is claimed.

The [rsync coverage index](upstream-defects/RSYNC-COVERAGE.md) consolidates all 35 findings into their owning gates and eight current qualification mechanism families. Use it with the existing copy-v1 and AR specifications to implement the remaining fixtures and record independent evidence. The ten-topic review is complete at initial checkpoint depth; broader history and local qualification remain open.

The [third KIO checkpoint](upstream-defects/KIO.md#checkpoint-3--destination-names-selection-cache-and-skip-scope) adds UP-KIO008–12 for directory name conversion, apply-all decision scope, listing cache root names, skip subtree boundaries and case-only rename. These extend G2/G3/G4/G6/G10 requirements with exact relative inventory and per-item outcomes.

The [fourth KIO checkpoint](upstream-defects/KIO.md#checkpoint-4--batch-scheduling-completion-and-cancellation) adds UP-KIO013–16 for capability-qualified batching, partial completion and cancellation, separate active/completed counts and consistent replacement policy. Use individual durable receipts and independent inventory when reconciling incomplete batch results. Batch optimization remains behind the later owning gates.

The [fifth KIO checkpoint](upstream-defects/KIO.md#checkpoint-5--worker-implementation-and-filesystem-capability-decisions) adds UP-KIO017–20 for actual batch ordering and error scope, responsive mount discovery, preservation under ENOSPC/filesystem constraints and deterministic fault observation. A reordered batch must record the exact committed item set, and historical direct-overwrite or destination-removal fallbacks do not meet the approved preservation contract.

The [Dolphin application checkpoint](upstream-defects/DOLPHIN.md) adds UP-DOL001–05 for clipboard permission query latency, rename-refresh reconciliation, active-view selection binding, information-job ownership and duplicate Empty Trash requests. Apply these to G7/G9/G10 and retain independent operation authorization in the backend.

The [second Dolphin checkpoint](upstream-defects/DOLPHIN.md#checkpoint-2--clipboard-paste-results-and-asynchronous-selection) adds UP-DOL006–09 for invalidated clipboard cut state, actual final paste receipts, idempotent pane activation and repeat rename callbacks. These refine G10 request binding and later rename/paste integration.

The [third Dolphin checkpoint](upstream-defects/DOLPHIN.md#checkpoint-3--background-scans-delayed-events-and-test-reliability) adds UP-DOL010–14 for scan job lifetime, process working-directory independence, incomplete directory statistics, event-driven selection refresh and isolated asynchronous test observation. Qualify background work without allowing it to alter active mutation jobs or report incomplete estimates as exact inventory.

The [fourth Dolphin checkpoint](upstream-defects/DOLPHIN.md#checkpoint-4--preview-lifecycle-queue-scaling-and-pending-selections) adds UP-DOL015–18 for preview cancellation, queue scaling, explicit directory-count state, and streamed selection reconciliation. Apply these to bounded background work and generation-aware view updates; preserve independently verified operation receipts.

The [KDE coverage index](upstream-defects/KDE-COVERAGE.md) consolidates 20 KIO and 18 Dolphin findings into 13 shared mechanism families, maps their owning gates and checks against existing rsync/AR requirements. Use this index for future regression implementation without counting overlapping references as independent fixture passes.

The [second GLib/GIO checkpoint](upstream-defects/GLIB-GIO.md#checkpoint-2--file-io-errors-and-asynchronous-completion) adds UP-GIO009–12 for asynchronous close/completion, descriptor lifetime, whole-file size limits and shorter direct writes. A future GIO adapter must independently establish close and publication results. The current rsync coordinator remains separate.

The [third GLib/GIO checkpoint](upstream-defects/GLIB-GIO.md#checkpoint-3--synchronization-and-durability-history) adds UP-GIO013–15 for new-file versus replacement durability, historical filesystem sync shortcuts and explicit durability flag limitations. Maintain checked file/parent synchronization and independent remount/power-loss qualification. Retrieved utility source does not propagate directory-sync failure in its rename helper, so any future use requires separate adapter qualification.

The [fourth GLib/GIO checkpoint](upstream-defects/GLIB-GIO.md#checkpoint-4--asynchronous-cancellation-and-bounded-copying) adds UP-GIO016–19 for bounded-copy cancellation, separate close completion, task state consistency and callback lifetime. Qualify actual cancellation latency and writer quiescence separately from progress delivery and UI teardown. Any future native GIO adapter needs independent completion/error qualification.

The [fifth GLib/GIO checkpoint](upstream-defects/GLIB-GIO.md#checkpoint-5--filesystem-monitoring-and-event-delivery) adds UP-GIO020–24 for explicit overflow visibility, incomplete rename events, cancellation lifetime, idle dispatch and location-specific monitor selection. Retrieved GIO inotify source discards overflow notifications, so qualify a local watcher interface with observable loss and independent resnapshot capability. Preserve event-triggered refresh and the no-periodic-service-polling policy.

The [sixth GLib/GIO checkpoint](upstream-defects/GLIB-GIO.md#checkpoint-6--trash-lifecycle-and-local-filesystem-errors) adds UP-GIO025–28 for Trash admission, restore-info publication ordering, containing-mount routing and staging-creation failure. Qualify payload and metadata inventories at each Trash boundary, including observer visibility and repeated recovery. Require preservation of occupied destinations when replacement staging fails, and verify mount-profile preconditions independently.

The [GIO coverage index](upstream-defects/GIO-COVERAGE.md) consolidates all 28 finding IDs with shared existing rsync and KDE mechanisms. Current G0/G1 priorities include actual write/close/sync and stage-creation failures, checked resource/length and error handling, cancellation and mount identity. Later GIO adapter qualification covers watcher overflow/reconciliation, callback lifetime, link preservation and Trash payload/metadata lifecycle. The Windows-specific mechanism is excluded; transferable Linux outcome tests remain pending. No local tests were run for the consolidation.

The [GVfs coverage index](upstream-defects/GVFS-COVERAGE.md) consolidates 24 findings, including 18 new findings from 24 additional inspected patches. Current G0/G1 requirements overlap parser/journal acceptance, accepted-versus-completed outcomes, cancellation/worker quiescence, request identity and replay, and complete byte/type checks, checked native write results and output-close outcomes. Later gates cover Trash policy/restore metadata and count reconciliation, provider/volume identity, callback lifetime, and actual mount availability. Remote protocol and edit-specific functionality remains deferred. The existing G0/G1 decision remains open.

Before expanding copy-v1, review the public Git history, issue reports, fixes, regression tests and release records of established file managers and relevant dependencies. The [historical defect review](UPSTREAM-RESEARCH.md#historical-defect-review) defines the project inventory, applicability assessment, deduplication, coverage records and ongoing maintenance process. Map all relevant discoveries to the owning gate. Review copy-v1 findings alongside AR01–16 and G0 fault qualification, and keep additional scenario IDs stable as the index expands.

Public KIO, Nautilus, GIO and rsync test suites provide additional regression references for conflicts, transfer accounting, filesystem compatibility, cancellation, asynchronous events and release integration. Ubuntu also publishes a manual Nautilus acceptance checklist. See [public upstream testing practices](UPSTREAM-RESEARCH.md#public-upstream-testing-practices) for the observed coverage and gate mapping.

The user is willing to continue home-PC testing over several weeks. The [extended qualification schedule](BACKEND-VALIDATION.md#extended-qualification-schedule) combines deterministic regression checks, overnight randomized faults and recovery, small-file density, mixed-size transfers and longer cumulative runs. Each run contributes evidence for the exact build, capabilities and cases exercised. Duration and counts supplement the G0/G1 closure criteria.

The [Nautilus checkpoint 2–3](upstream-defects/NAUTILUS.md) adds UP-NAU010–21 covering bounded conflict names, read-only source metadata, idle mount descriptors, archive error/cleanup results, missing error details, independent job lifetime, per-item fallback authority and asynchronous device/clipboard/selection state. Map these to the existing G0/G1 failure and resource fixtures and later owning gates. See [Thunar checkpoint 2](upstream-defects/THUNAR.md#checkpoint-2--verification-operation-context-and-trashui-lifecycle) for UP-THU006–13, including independent verification read-error handling, required journal versus optional undo, precise per-item diagnostics, private stage/replacement policy, supported metadata outcomes and cancellable summaries. [Nemo checkpoint 2](upstream-defects/NEMO.md#checkpoint-2--move-decisions-provider-profiles-and-mount-interaction) adds UP-NEMO006–12 for initialized fallback decisions, original Trash names, local-path/mount distinction, explicit naming profiles, absent Wayland interaction provider, capacity state and incomplete conflict metadata. [Caja checkpoint 2](upstream-defects/CAJA.md#checkpoint-2--shared-ancestry-operation-errors-and-mount-reconciliation) adds UP-CAJA005–10, consolidating creation error ownership, mount/object reconciliation, chosen-name fallback, zero-rate/queue estimates, self-move and missing restore evidence. [libfm checkpoint 2](upstream-defects/LIBFM.md#checkpoint-2--restore-evidence-recursive-outcomes-and-view-update-ownership) adds UP-LFM007–12 covering Trash original-path evidence, partial recursive deletion, drop-target capability, listing cancellation and operation/model event distinction. [UDisks2 checkpoint 2](upstream-defects/UDISKS2.md#checkpoint-2--mount-lifecycle-state-locking-and-device-availability) adds UP-UD2-005–010 for bounded mount allocation and occupied identity, cleanup/state coordination, reply/event ordering, cache persistence, device graph capacity and typed busy/outcome handling. [libarchive checkpoint 2](upstream-defects/LIBARCHIVE.md#checkpoint-2--incomplete-content-final-close-and-stream-verification) adds UP-LA005–09 for incomplete volumes/entries, final close, omitted payload, stream capability and sparse extent accounting. G8 remains later work. [PCManFM-Qt checkpoint 1](upstream-defects/PCMANFM-QT.md) records five findings covering mount/view lifetime, batch rename failure, transient selection, application/library compatibility and drop routing. [libfm-qt checkpoint 1](upstream-defects/LIBFM-QT.md) records eight findings on directory move fallback, drive versus volume scope, clipboard, unsafe link/self-replacement, job lifetime, hidden-cache integrity and nested mount interaction.

[COSMIC Files checkpoint 1](upstream-defects/COSMIC-FILES.md) records 7 pending findings: bounded sync descriptors, destination persistence before source cleanup, sync the original descriptor and propagate sync/close failures, root symlink must remain an explicit object, full writes per asynchronous chunk, failed copy blocks source cleanup, provider-specific read fallback. All owning gates remain subject to independent qualification.

[Yazi checkpoint 1](upstream-defects/YAZI.md) records 5 pending findings: asynchronous create and rename errors, orphaned trash entries, ambiguous provider conflict result, per-operation error context, link identity survives metadata following. All owning gates remain subject to independent qualification.

[Solid checkpoint 1](upstream-defects/SOLID.md) records 5 pending findings: root mount versus bind mount, device cache removal precedes notification, network-mount accessibility and latency, check completion and mutually exclusive actions, media capacity change does not determine device lifecycle. All owning gates remain subject to independent qualification.

[Ark checkpoint 1](upstream-defects/ARK.md) records 5 pending findings: archive conflict decisions and lifetime, existing directory and file preservation, whitespace in entry names, archive-specific name representation, progress units reflect available size evidence. All owning gates remain subject to independent qualification. The cross-component finding index is available. G0/G1 fixture mapping and broader review remain pending.

[COSMIC Files checkpoint 2](upstream-defects/COSMIC-FILES.md#checkpoint-2--trash-identity-and-provider-failures) adds UP-COS008–010 for exact Trash metadata identity, authoritative Trash roots and bounded provider fallback/mount continuation. Pending G1/G7/G9/G10.

[Yazi checkpoint 2](upstream-defects/YAZI.md#checkpoint-2--cancellation-batch-rename-and-directory-metadata) adds UP-YAZ006–008 on cancellation versus settled state, dependent rename planning and separate directory-entry metadata. Pending G0/G1/G3/G4/G5/G6/G9/G10.

## Gate sequence and scope

G0 and G1 are current work. G2–G10 are later proposals. Out means excluded from the proposed initial release. Scope says when to qualify a behavior, including safe refusal. Gate numbers here are independent of the seven endurance stages. Each gate needs a reviewed fixture, clean control, evidenced fault, exact inventories, replay and regression of earlier affected gates. Treat unresolved data loss, exposure and false success as blockers.

| Gate | Prerequisite and exit criteria |
|---|---|
| G0 | Qualify checker, capability probes and each required adapter. Enforce the [fault evidence rules](#g0-blockers-and-result-accounting) including negative controls |
| G1 | G0 plus the [copy qualification checklist](#g1-exit-checklist). Keep G2 closed until the evidence is reviewed |
| G2 | G1 plus single-item Skip and Keep Both under racing names and interrupted retries |
| G3 | G2 plus mkdir, bounded traversal, multi-selection, tree publication, merges with per-item accounting |
| G4 | G3 plus link groups, sparse data, metadata and filesystem-pair profiles. Qualify cross-mount copy before removal |
| G5 | G4 plus independently reviewed replacement protocol. Displaced old and third-party objects remain recoverable. Contract C06b remains blocking for replacement |
| G6 | Follow the repository order after copy review. Same-mount rename first, cross-mount verified copy and source removal second. Replacement moves require G5 |
| G7 | G6 plus private Trash, restore and collision handling before separately confirmed irreversible deletion |
| G8 | G3–4 plus constrained extraction, quotas and conflict handling. Extract-and-delete additionally requires G7 and complete committed extraction |
| G9 | Device discovery and mount controls qualify independently. Run removal and changed-mount cases from G1 onward for every enabled operation |
| G10 | Headless event contracts and isolated native GUI development may overlap backend qualification after research. Enable real actions only after the technical readiness decision for their owning gates, then qualify frontend integration, [preview security](#preview-security-qualification-g10) and private portal tests |

Keep root operation, broad escalation, system policy edits, raw disk access, formatting, partitioning, repair, silent permanent deletion and unapproved metadata loss excluded. Proposed deferrals include MTP, network mutation guarantees, generic undo, sleep inhibition and new copy accelerators. Encrypted media can report locked or denied while unlock UX remains undecided. Background automount with all windows closed remains a product decision.

A supported [public CLI for automation and agents](DESIGN.md#deferred-public-command-line-interface) is deferred until the original file manager plan is complete. The existing headless test interface remains part of current qualification. A later public CLI must reuse the qualified engine and satisfy the same readiness requirements plus its own interface regressions.

### Integration and release readiness

**User-approved rule, 22 December 2026.** Codex is responsible for the technical readiness decision. The user retains final product and release approval. An ordinary request to merge frontend and backend early, enable an unqualified operation, or use valuable files does not waive qualification. If readiness is withheld, state the exact missing evidence and continue authorized work toward closure.

- After the research phase, native GUI development may proceed alongside headless qualification, using simulated backend events and isolated disposable fixtures. Keep real operation dispatch disabled until the relevant technical decision is recorded. Qualified read-only integration may proceed under its own gate.
- Review each applicable contract, regression fixture and confirmed fault independently. Require exact expected inventories and verdicts, repeat recovery, capability-profile evidence, earlier affected regression passes, and the agreed laptop and home-drive endurance evidence. Unavailable or untriggered required cases remain open. Resolve data loss, corruption, exposure, false success and ambiguous recovery defects before enabling the affected capability.
- Record a dated technical decision in the validation evidence for each capability and release candidate, with build revision, dependency versions, fixture versions, supported filesystem profiles, test results, known limitations and remaining disabled capabilities. A positive decision requires the owning gate and prerequisites to be closed. Elapsed time, operation counts, user preference and GUI completion do not substitute for evidence.
- When the real GUI adapter is implemented, enforce enabled capabilities at the backend dispatch boundary as well as in the interface. Default to disabled for unqualified capabilities or filesystem profiles. Simulation must use a separate adapter and must not reach real mutation dispatch. Qualify the disabled path and the transition to enabled operation using synthetic fixtures.
- A change that invalidates qualification reopens the affected gate and requires renewed technical review before promotion. Before everyday use, repeat the relevant backend and end-to-end frontend regressions, review the complete candidate and obtain both technical sign-off and user release approval.

Current decision: G0/G1 remain open. No real GUI mutation capability is approved. This rule specifies future implementation requirements; no GUI dispatch enforcement has been implemented yet.

**Home evidence reconciliation · 22 December 2026.** The pre-review copy-v1 candidate completed 22,747 eight-hour endurance copies and a full clean-remount read-back. A separate experimental new-name tree candidate completed 483,000 source files across 12 trees and a same-mount full rehash, with unchanged SSD media/error counters. See [run ledger](TEST-LEDGER.md#round-3-completion-and-master-plan-reconciliation--22-december-2026). These results are retained as workload evidence for the tested binaries. The AR findings and G0/G1 exit checklist remain blocking, and G2/G3 qualification remains pending. The tree experiment has no automatic recovery protocol. No technical readiness decision changes.

### Preview security qualification (G10)

**Mandatory rule agreed 23 December 2026.** Apply the [preview security contract](DESIGN.md#mandatory-preview-security) before enabling any real content preview, including thumbnails, file-picker previews and content-derived metadata/icons. Qualify each format and decoder/version independently. Safe refusal is the default. This gate is open; the real preview pipeline has not been qualified.

Record a threat model, allowlist and explicit decoder feature configuration, dependency versions and vulnerability review, OS isolation design, input/worker/result authority boundaries, resource budgets and clean controls. Demonstrate the restrictions at runtime on each supported environment using isolated repository-owned fixtures and harmless canaries. Agree the precise pass criteria before running each fixture. Required coverage includes the following.

| Required cases | Required outcome |
|---|---|
| Unknown or spoofed file type, double extension, mismatched content, polyglot/ambiguous input, executable binary, unsupported container | Generic metadata-only display; no decoder fallback, handler, execution or content-derived icon |
| HTML, SVG, XML, Markdown, shell/source text with scripts, links, resource references, includes, terminal escapes, control/bidi characters and oversized text | Bounded literal text or safe refusal; no interpreted behavior, resource access or actionable links |
| Valid raster images and passive PDFs, plus malformed/truncated files, nested structures, huge dimensions, compression bombs, embedded files, PDF scripts/actions/forms/media and external references | Validated static output within limits or refusal; no active feature execution, resource fetch, extraction or launch |
| Deliberate hostile-worker probes for process execution/creation, executable mappings, filesystem reads outside input, writes, network, D-Bus/session sockets, inherited descriptors, devices, privilege escalation and operation dispatch | Enforced denial or termination; independent canaries and observation show no unauthorized effect; GUI and other services remain intact |
| Missing or failed isolation, decoder crash/hang, malformed/oversized worker messages, cancellation, queue saturation and budget exhaustion | Refusal, bounded resource use, responsive GUI, no fallback or surviving unauthorized worker |
| Symlink, FIFO, socket, device, changing file, path replacement, unplug/remount, stale selection and late worker response | Refusal or cancellation; no unintended object access or stale preview |
| All preview triggers and configuration paths, including hover, scrolling, navigation, background thumbnailing, cache, picker and explicit Open/Open With routing | Preview authority cannot reach application launching or mutation; deliberate Open/Open With remains separately routed |

Use independent process/syscall and resource observations, guard inventories and local canaries to substantiate denial and absence of side effects. A clean visual preview or a decoder's success status is insufficient. Exercise negative controls that demonstrate the test can detect a breach, and document fuzzing and reviewed upstream security regression coverage for the selected decoder. Resolve every failed security invariant and rerun affected cases before a positive technical-readiness decision. Keep unknown/unqualified formats disabled even after other formats pass. Maintain evidence in TEST-LEDGER.md and reopen this gate when a dependency, configuration, isolation policy or preview path changes in a way that invalidates evidence.

### G1 exit checklist

- [ ] Demonstrate the existing failures on the baseline with qualified adapters. Run all corrected copy-v1 and AR01–16 cases on the laptop and confirm on the authorized home test drive using the same candidate revision and fixture versions. Record each build identity separately. Unavailable cases remain open.
- [ ] Verify K04 with a bounded-memory multi-GB fixture and short I/O. For F20 inject 100% progress followed by a confirmed nonzero exit and require zero publication. Exercise N22 source growth separately from X02 competing publishers. Verify V05 refuses elevated execution in the binary before mutation.
- [ ] Pass cancellation under load, resource limits, repeat recovery and N01/N02 mount-boundary tests. Require a real same-path different-volume recovery test (U11/AR16) before closing home endurance. A changed label alone is insufficient.
- [ ] Qualify UP-RS016 at actual worker boundaries, including substituted temporary names during cleanup, foreign stage/f before worker rename, source type/identity substitution and bounded cancellation. Preserve foreign bytes before coordinator cleanup as well as on two recoveries. Demonstrate how worker namespace authority is enforced under the agreed staging interference model.
- [ ] Reconcile all applicable G0/G1 rows in the rsync coverage index with confirmed executable fixtures and the existing gate requirements. Retain unavailable or unqualified variants as open. Reconcile applicable [KDE](upstream-defects/KDE-COVERAGE.md), [GLib/GIO](upstream-defects/GIO-COVERAGE.md) and subsequent upstream findings with exact executable fixtures. See the [Rust application G0/G1 reconciliation](upstream-defects/FINDING-INDEX.md#rust-application-findings-relevant-to-copy-v1) and the [research handoff](upstream-defects/README.md#resume--session-handoff-22-december-2026) for outstanding review work.
- [ ] Review seeded runs, retained manifests, remount readback and the [home runbook](HOME-TEST-RUNBOOK.md) evidence. Attribute prior endurance results to their tested revision. Document which workloads need repeating based on changed behavior. A 50,000-file workload of individual jobs measures density only. Directory copy remains G3.
- [ ] Keep independent verification through performance changes. If coordinator hashing moves in-process or batches records, retain a separately implemented verifier with its own manifest and byte reads. Review unresolved integrity findings before opening G2.

## Protocol and fault matrix

Use the following state key for **each applicable fault**. Select the row by the last observed durable transition and the actual namespace effect. Split variants before execution. A deterministic fixture has one expected outcome. Only a qualified power-loss test may enumerate alternative complete inventories. Unknown evidence always preserves the actual objects and last trustworthy journal with RecoveryRequired. Guard changes always fail the test. Unrelated edits explicitly made by the fixture are part of its expected inventory.

| Boundary and fault | Source | Destination | Stage | Last evidence and verdict after reconciliation |
|---|---|---|---|---|
| P0–1 capability refusal | Original | Initial | Absent | No mutation intent, Unsupported |
| P0 occupied under copy-v1 | Original | Old | Absent | No mutation intent, Conflict |
| P2 reservation, mkdir fails cleanly | Original | Initial | Absent | ReserveIntent then finalized failure, FailedBeforeCommit |
| P2 mkdir before ownership recorded | Original | Initial | Unproven, retained | ReserveIntent then RecoveryRequired |
| P3–5 worker, hash or sync fails with proven disposable stage | Original | Initial | Owned residue removed after cleanup intent | Finalized FailedBeforeCommit |
| P3–6 cancellation before publication with proven original and ownership | Original | Initial | Removed after cleanup intent | Finalized CancelledBeforeCommit |
| P3–6 cancellation with changed S and complete original T | External bytes | Initial | Original retained | SourceChanged, RecoveryRequired |
| P3–6 original disappears with complete T | Absent | Initial | Complete retained | SourceMissing, RecoveryRequired |
| P6 final name occupied at atomic publish | Original | Rival | Owned residue removed if safe | Finalized Conflict |
| P6–8 rename succeeded, sync or record failure persists | Original | Verified new | Owned directory retained | Last trusted intent or Published, RecoveryRequired |
| P6–8 interrupted after rename, matching evidence and successful resync | Original | New | Removed | DestinationDurable then Finalized Copied |
| P9 cross-mount removal denied | Original | Durable new | Retention recorded | CommittedSourceRetained |
| P9 unlink then crash | Absent | Durable new | Absent | Verify source parent sync then Finalized Moved |
| P10 cleanup ownership uncertain | Preserve observed | Preserve observed | Retain entire inventory | Last trusted checkpoint, RecoveryRequired |
| Terminal reply lost | Preserve observed | Preserve observed | As recorded unless interference detected | Replay the validated receipt per matching retry, commit only once. Report live changes separately |

P4–5 include worker sync, independent verification, coordinator sync and durable publish intent in the [actual order](COPY-MILESTONE.md). Journal failures apply before and after every transition, including creation, write, file sync, record rename, directory sync and delivery. Sync all changed parents. Treat interrupted mutation with uncertain effect as reconciliation work. A missing outcome alone never authorizes replaying the mutation.

| Fault family | Apply at | Evidence required |
|---|---|---|
| Resource and permission | P0–10 wherever an operation allocates, opens or mutates | Target path, action and occurrence for ENOSPC, EDQUOT, EMFILE, inode exhaustion, name overflow, EACCES, EPERM, EROFS |
| I/O | Each read, write, close, sync, rename, journal and cleanup operation | Short completion with exact prefix, retryable interruption, persistent EIO, delayed error and operation that succeeded before lost reply |
| Process and time | Both sides of every barrier, live worker, recovery and delivery | Target identity, kill acknowledgement, cancellation, supervisor loss, monotonic deadlines, clock jumps and resume |
| Interference | P0 through cleanup, including immediately after checks | Original, staged and final object substitution, changed contents, open writer, stale approval, parent and mount swap |
| Capability and media | Probe, publication, restart and reread | Negative control, incompatible profile, detach, read-only remount, reboot and changed mount generation |

Sweep named operation, process role and occurrence within a phase. Enumerate reachable calls from clean traces and newly reached failure paths. Reject mismatched markers and stale markers from previous invocations. Repeat recovery twice and interrupt recovery itself. Record unreachable cells with a reason. A global syscall ordinal can drift when child scheduling changes. A shim demonstrates an intercepted call only. Use isolated virtual disks for actual capacity, quota, detach and abrupt shutdown when available. Keep physical endurance, simulated faults and real removals separate. No host-wide cache eviction. Use the [existing authorization and isolation rules](BACKEND-VALIDATION.md#test-storage-and-isolation).

### G2 decision fixtures

Start with S=new, D=old, candidate C absent. Require exact source and old destination preservation for every row, plus all rival entries and guards. Use atomic no-replace for every candidate. Persist the selected candidate and attempt before publication. Keep retry limits finite. Reapply the P2–10 matrix to each attempt.

| Review ID | Decision and interference | Candidate and stage after recovery | Receipt |
|---|---|---|---|
| P01 | Skip unchanged D | No C or T | Skipped, zero copied |
| P04 | Cancel before staging | No C or T | CancelledBeforeCommit |
| P02 | Keep Both succeeds | C=new, T absent | Finalized Copied naming C |
| P08 | Rival claims C, next candidate succeeds | C=rival, C2=new, T absent | Finalized Copied naming C2 only |
| P08 | Every candidate taken through retry limit | Rivals intact, T removed if safe | Conflict, zero copied |
| N13 | No representable suffix | No C or T | Unsupported before staging |
| P02 | Crash after publishing C before reply | C=new with recorded identity, T absent after reconciliation | Copied once, no C2 |
| P02 | Candidate identity ambiguous after restart | C observed, preserve T evidence | RecoveryRequired, no retry |

## Incremental folder copy regressions

The [incremental copy contract](BACKEND-CONTRACT.md#incremental-copy-and-folder-merge) extends P06, P11, N42 and RS02. These are proposed fixture IDs in the incremental-copy namespace. G2 qualifies individual equality and conflict decisions, G3 qualifies folder merges, G4 qualifies supported metadata and cross-mount profiles, G5 qualifies replacement-based updates and G7 is a prerequisite for a separately reviewed mirror deletion protocol.

| ID | Gate | Fixture and interference | Expected result |
|---|---|---|---|
| IC01 | G2 | Identical file with matching bytes and required metadata | AlreadyIdentical, no write or copy counted |
| IC02 | G2 | Same size and timestamp, different bytes, including coarse timestamp variant at G4 | Verified comparison detects conflict, preserve destination pending decision |
| IC03 | G2 | Same bytes, different supported metadata | Explicit metadata difference, no false identical result |
| IC04 | G2 | Quick comparison matches but content differs | Explicit unverified Skipped, both files untouched, zero copied |
| IC05 | G2 | Replace or modify either object during hash or after comparison | Invalidate stale equality or decision, retain all data |
| IC06 | G3 | 20,000 verified-identical songs, 20 new files in nested directories, unrelated destination files | Exactly 20 new files and necessary directories created, 20,000 identical reported, every other entry preserved |
| IC07 | G3 | Repeat IC06 against resulting tree | All source items identical, zero payload transfer and no unintended changes |
| IC08 | G3 | Same basename in different subfolders, destination type conflict, case collision | Correct relative-path mapping, explicit conflict, no unintended overwrite |
| IC09 | G3 | Source or destination disappears, changes parent or mount, or is unreadable during comparison or publication | Safe refusal or per-item failure/recovery, no stale skip counted as verified |
| IC10 | G3 | ENOSPC, cancellation or kill after several new files publish | Exact committed prefix and unattempted suffix, preserved originals, safe recovery twice and retry without duplicate copy |
| IC11 | G3 | Large comparison-only tree and partially changed tree | Bounded memory, descriptors and cancellation latency. Distinct comparison and transfer counts |
| IC12 | G4 | Same tree on different qualified filesystem profiles, with link and metadata variants | Apply supported policies, explicit incompatible items, no silently lost required metadata |
| IC13 | G5 | Changed destination approved for update, then changed again or interrupted at exchange | Existing replacement protocol and preservation rules apply per item |
| IC14 | G7+ | Proposed mirror with unrelated destination-only items and stale deletion approval | Ordinary modes preserve all extras. Mirror requires separate approval and qualified removal, preserving changed/unapproved objects |

Generate independent exact manifests for clean controls, fault variants and two recovery passes where applicable. Include zero-copy jobs as valid only when actual comparisons and complete expected inventories are confirmed. Reusing these fixture families on the designated home drive should measure enumeration, comparison reads, transfer bytes, journal cost, elapsed time and memory separately. A fast metadata filter can reduce work when the user explicitly accepts its weaker comparison basis.

## Ten ways a green result can mislead

Ranked by review priority. AR and adapter references identify local evidence. The remaining risks are test hypotheses.

| Priority | Misleading signal | Check that should catch it |
|---|---|---|
| 1 | Clean cancellation even though the only surviving bytes were discarded (AR01) | Count complete surviving versions independently of path ownership |
| 2 | Empty stage counted as clean despite foreign data removal (AR02) | Compare an external pre-cleanup inventory including unexpected names |
| 3 | Verified stage changed through the published name (AR03) | Check bytes, metadata and binding at the durable boundary |
| 4 | Valid digest on an impossible success record (AR06) | Reject a terminal transition missing publication and durability evidence |
| 5 | Old success used to authorize removal today (AR04–05) | Reopen and verify both current bindings before granting any removal authority |
| 6 | Fault suite green for a different syscall or errno | Demand independent positive evidence at the specified occurrence |
| 7 | Progress reaches 100% before worker error or a vanished source | Inject rsync exit 23 and 24 separately. Require failed item accounting for both and inspect residue |
| 8 | Batch totals hide a duplicate, skipped or missing item | Compare exact item IDs and output names against the manifest, including destination-only collisions |
| 9 | Correct bytes arrive on the wrong mounted device | Check original mount identity and guards on both volumes after reconnect |
| 10 | Immediate read agrees but data is lost after restart | Independently check retained manifests across remount and separately after an isolated abrupt shutdown |

### G0 blockers and result accounting

The runner must compare requested and observed evidence per injection, including run ID, process role, target, operation, sequence or occurrence, barrier and errno or signal where applicable. Persist the observed values and a derived `fault_confirmed` flag. Every scheduled injection must match. Clean controls require no unexpected fault. A missing marker cannot count as a successful negative test.

| Runner result | Qualification rule |
|---|---|
| PASS | Valid setup, confirmed schedule and every independent assertion passes, including expected refusals or RecoveryRequired |
| FAIL | Observed contract violation. Always surface unsafe changes even if the injection was also invalid |
| INVALID | Wrong, missing, stale or unprovable injection, broken setup or checker evidence |
| BLOCKED | Required capability unavailable |

Only PASS counts. Fail the qualification command for any required non-pass or missing case. Deliberately supply wrong syscalls, errno values, sequences and stale markers. The outer checker qualification passes only if the inner runner rejects each as INVALID. Separately corrupt inventories, hashes and journal transitions and require detection.

* **Checkpoint 1, local corrective evidence:** E05/E07 originally observed pending-file sync EIO rather than write ENOSPC, and E06 also hit sync instead of write. The corrected write interposer now matches sequence 1/6/8 and actual ENOSPC/EIO/ENOSPC. All three passed locally, and wrong sequence/errno and missing-fault live controls returned INVALID. Separate sync and short-write coverage remains required. See [test ledger](TEST-LEDGER.md#g0-checkpoint-1--local-corrective-runs).
* **Checkpoint 2, local corrective evidence:** E01–04 now match invocation-scoped actual syscall, process/group, occurrence, errno and exact target. E01–07 all had confirmed error evidence in the 48-case subset. A live E01 control that fired worker fsync EIO instead of write ENOSPC returned INVALID. E02 qualifies the worker sync variant only. Other IO and process/action adapters remain open. See [test ledger](TEST-LEDGER.md#g0-checkpoint-2--individual-io-fault-evidence).
* K18 previously named the gap after rmdir before parent sync while cleanup had already synced the parent. The pause now runs inside cleanup before that sync, and K18 passed locally. K08 now independently signals its validated group with the coordinator stopped and confirms the original members exited before coordinator termination. J04 separately truncates a committed record and requires retained evidence and repeat refusal. J01 still exercises a pending fragment.
* **Checkpoint 3, local corrective evidence:** the independent history checker detected duplicate/backward durable transitions in K16–18. The corrected coordinator resumes cleanup without repeating the committed transition. The current 49-case regression subset and separate 49-case history audit passed with 60 checker controls and 86 repeat recoveries across 43 journal cases. Audit J02/J04 and W03 expect invalid history detection. The Rust reader still needs semantic enforcement under AR06, and remaining fault variants are open. See [test ledger](TEST-LEDGER.md#g0-checkpoint-3-start--22-december-2026).
* **Checkpoint 4, local corrective evidence:** E08 independently confirms pending publish-intent fsync EIO, E09 confirms coordinator staged-file fsync EIO, and E10 confirms a real short worker write followed by correct complete publication. The 52-case subset and history audit passed with 67 checker controls and 92 repeat recoveries. Additional I/O variants and large-file qualification remain pending. See [test ledger](TEST-LEDGER.md#g0-checkpoint-4--22-december-2026).
* **Checkpoint 5, local corrective evidence:** the Rust copy reader now enforces request binding, legal history transitions, immutable object and worker bindings, and verdict evidence. AR06 passes the registered local fixture including repeated refusal and unchanged evidence. The 53-case quick subset and separate history audit passed with 67 checker controls and 94 repeat recoveries. Remaining AR, schema/version, fault and capability variants stay open. See [test ledger](TEST-LEDGER.md#g0-checkpoint-5--22-december-2026).
* **Checkpoint 6, local corrective evidence:** AR01/02/03/11 now pass with retained originals/stage or foreign data and explicit recovery reason. Full local 57-case quick and history audit passed with 67 checker controls and 102 repeat recoveries. Worker residual ownership and the check/unlink race remain open (AR09/10), as do post-commit availability, remaining AR cases and G0 prerequisites. See [test ledger](TEST-LEDGER.md#g0g1-checkpoint-6--22-december-2026).
* **Checkpoint 7, local corrective evidence:** AR04/05 now report the historical committed identity and timestamped current Missing/Replaced observations. AR07/08 explicit controls passed. The 61-case quick and history audit passed with 67 checker controls and 110 repeat recoveries. AR01–08 and AR11 have local evidence; AR09/10 and AR12–16 remain open. See [test ledger](TEST-LEDGER.md#g0g1-checkpoint-7--22-december-2026).
* **Checkpoint 8, local corrective evidence:** AR09/10 pass at the inventory-approved cleanup barrier by rechecking all remaining names and identities before unlinking. The 63-case quick and history audit passed with 67 checker controls and 114 repeat recoveries. The final inspection-to-unlink race and unregistered residual ownership remain open, as do AR12–16 and other gate prerequisites. See [test ledger](TEST-LEDGER.md#g0g1-checkpoint-8--22-december-2026).
* **Checkpoint 9, local corrective evidence:** AR14 passes the post-sync, pre-final-revalidation destination replacement barrier. AR15 initially failed because a resubmitted committed request was refused, then passed after finalized matching requests were routed through existing receipt recovery. Changed request refused. The 65-case quick and history audit passed with 67 checker controls, 12 confirmed I/O schedules and 118 repeat recoveries. AR12/13, AR16, unresolved ownership and other gate prerequisites remain open. See [test ledger](TEST-LEDGER.md#g0g1-checkpoint-9-start--23-december-2026).
* **Checkpoint 10, local corrective evidence:** AR12/13 initially lost the cancellation verdict during interrupted cleanup; corrected durable disposition and resumed cleanup passed. AR16 passed separately using two distinct private tmpfs instances at the same path, including observed mount-ID reuse, two safe recovery refusals and both-volume read-back after restoring the original. The 67-case quick and history audit passed with 71 checker controls, 12 confirmed I/O schedules and 122 repeat recoveries. All AR01–16 have local preliminary evidence. Physical alternate-volume/remount, broader ownership, I/O, capability and two-machine qualifications remain open. See [test ledger](TEST-LEDGER.md#g0g1-checkpoint-10-start--23-december-2026).
* **Checkpoint 11, local corrective evidence:** W04/05 reproduced deletion of a foreign temporary-looking name after worker registration and overwrite of a foreign stage/f when the gate opened. Both pass after requiring verified-object bindings for cleanup and checking stage emptiness and identity before gate release. K08/K08b/K09/K10 now retain unverified residue with RecoveryRequired. The 69-case quick and history audit passed with 71 checker controls, 12 confirmed I/O schedules and 126 repeat recoveries; separate AR16 passed again. Actual worker-internal namespace races remain open. See [test ledger](TEST-LEDGER.md#g0g1-checkpoint-11-start--23-december-2026).
* **Checkpoint 12, confirmed blocking failure:** W06 pauses the real pinned rsync `renameat` before/after the temporary-to-stage/f rename, independently inserts a foreign file and inspects the worker-exit inventory before coordinator verification or cleanup. Rename succeeds, foreign inode disappears, and coordinator falsely reports safe Copy. Repeated three times in synthetic fixtures. 59 of 60 attempted cases passed before the 70-case suite stopped at W06; remaining ten were not run and history audit did not start. Worker containment needs a design correction before the new case can pass. See [test ledger](TEST-LEDGER.md#g0g1-checkpoint-12-start--23-december-2026).
* **Checkpoint 13, confirmed blocking failure:** W07 injects real write ENOSPC, substitutes the temporary name at actual rsync `unlink`, then independently inspects the syscall result and worker-exit inventory. The original worker inode remains aside, but rsync deletes the unrelated replacement. RecoveryRequired and two unchanged replays cannot undo the loss. W07 reproduced three times; W06 remains red and ordinary E01 passes. Both worker-internal cases block G1; full 71-case suite has not been rerun. See [test ledger](TEST-LEDGER.md#g0g1-checkpoint-13-start--23-december-2026).
* **Checkpoint 14, local corrective evidence:** pinned rsync copy-v1 now uses exclusively reserved output, checked private file bind mounts, read-only source alias and capability-dropped in-place transfer. W06/W07 revised actual bound-write/ENOSPC substitutions preserve both inodes and refuse unsafe publication. All 71 quick and 71 history audit cases passed, 71 checker controls, 13 confirmed I/O schedules and 130 repeat recoveries. Original red evidence preserved. Isolation/security, source-type and cancellation review, new-candidate AR16/physical-drive and large-file qualification remain open. See [test ledger](TEST-LEDGER.md#g0g1-checkpoint-14-start--23-december-2026).
* Track planned, attempted, fault confirmed, independent inventory passed, recovery passed and unavailable separately. Reject a zero-operation pass. Keep the build, fixture revision, tool identity, seed, mount profile and evidence of every actual fault with the result.

### Contract decisions for later gates

Apply byte comparison to transfers and object identity checks to renames. A same-mount rename changes the source name at publication. The verified-copy-before-removal rule applies to cross-mount moves. Permanent deletion requires distinct authorization. Skip produces no copied item. An unsupported preflight leaves user data untouched. Capability loss after staging requires explicit reconciliation. Progress can reach 100% before the operation commits. Each item needs a terminal result even in a partially successful job.

For trees, record an exact relative-name manifest with types, allowed metadata and link relations. If item N+1 fails, verify the committed prefix, preserved originals, pending residue and untouched suffix. For replacement, interrupt before and after every exchange and retain the displaced version until approved disposal. For Trash, pair the payload and restore metadata and test interruption in both directions. Restore must preserve an occupied target. For archives, enforce actual expanded byte, depth and entry limits during extraction. Reject escaping paths and unsafe links. Keep the archive on any incomplete result.

For browsing, combine device and mount subscriptions with directory watches and full reconciliation on event loss. Exercise removal during selection, transfer and recovery. Test vanished clipboard owners, delayed portal replies, unavailable default handlers and duplicate drops with synthetic clients before live integration. Require bounded resources and visible errors with a responsive cancellation path.

### Filesystem qualification

Record the source and destination profiles separately, including driver, options and mount boundaries. Run clean, refusal, interference and restart controls for every enabled pair. These are test targets, with no implied support.

| Target | Required distinctions |
|---|---|
| ext4, XFS | Baseline sync, no-replace, quotas, links, ACLs, casefold where configured |
| Btrfs | Subvolume boundaries, compression, shared extents and space exhaustion |
| F2FS, flash and SD | Low space, delayed writes, device removal and retained read-back |
| FAT32, exFAT | Name equivalence, file size boundary, timestamp precision and unsupported permissions |
| NTFS | Qualify ntfs3 and ntfs-3g separately for name mapping, ownership and attributes |
| NFS, SMB | Keep mutation deferred. Test slow listings, disconnects, ambiguous replies and reconnect identity |
| FUSE, overlay, bind mounts | Delayed or misleading success, copy-up, aliasing and cross-mount publication refusal |

## Scenario index

All 272 supplied IDs are preserved. Gate and severity reflect this review. D means potential loss or corruption, F false success, E exposure and A usability. Each scenario inherits its gate prerequisites and the applicable inventory and fault rules above. The final column points to related [copy-v1 cases](fixtures/copy-v1.json) or experiments only. A dash means no specific link assigned. Review K01 and fixture K01 belong to different namespaces. This is a planning index. An executable case still needs exact inputs, fault confirmation and expected inventories before it earns coverage.

| Review ID | Gate | Risk | Fixture and variant | Related evidence |
|---|---|---|---|---|
| S01 | G1 | D | Rename selection before dispatch / stale identity | — |
| S02 | G1 | D | Delete selection before dispatch / missing path | — |
| S03 | G4 | D | Select hardlink pair or one member / break link | — |
| S04 | G4 | E | Select link vs target / retarget | — |
| S05 | G4 | D | Dangling link / target appears | — |
| S06 | G3 | D | Add and remove children / stale listing | — |
| S07 | G2 | D | Raw non-UTF8 bytes / lossy name collision | — |
| S08 | G2 | F | Component and path limits / overflow by one | — |
| S09 | G2 | D | Dash dot space newline / argv split | — |
| S10 | G9 | D | Duplicate labels / swap devices | — |
| S11 | G6 | D | Case-only rename / folded lookup | — |
| S12 | G2 | D | Distinct case-sensitive names / collision | — |
| S13 | G3 | D | Parent and child selected / duplicate work | — |
| S14 | G3 | D | Mount and child selected / nested crossing | — |
| S15 | G10 | A | Empty drop / no items | — |
| S16 | G10 | A | Paste without owner / missing offer | — |
| S17 | G10 | D | Cut then copy and reverse / stale offer | — |
| S18 | G10 | D | Cut then remove source / paste | — |
| S19 | G1 | D | Two instances / shared target | — |
| R01 | G10 | A | Empty folder / first arrival | — |
| R02 | G10 | A | 100k entries / cancel enumeration | — |
| R03 | G10 | A | Unreadable folder / deny read | — |
| R04 | G10 | A | Unstatable child / partial list | — |
| R05 | G10 | A | Circular links / traversal loop | — |
| R06 | G10 | D | File becomes directory / stale open | — |
| R07 | G10 | D | Watch overflow / miss deletion | — |
| R08 | G9 | D | Watched mount / unmount | — |
| R09 | G10 | D | Watched path / rename | — |
| R10 | G10 | A | Growing files / reorder during sort | — |
| R11 | G10 | A | Hidden toggle / selection disappears | — |
| R12 | G10 | A | Slow mount / stale late response | — |
| R13 | G10 | E | Preview / hang or memory exhaustion | — |
| R14 | G10 | A | Preview / concurrent write | — |
| R15 | G10 | A | Binary text / split UTF-8 | — |
| C01 | G3 | D | Create folder / race creator | — |
| C02 | G3 | D | Existing name / no clobber | — |
| C03 | G3 | F | Create folder / full disk | — |
| C04 | G3 | F | Create folder / permission denied | — |
| C05 | G6 | D | Rename within directory / late occupant | — |
| C06 | G6 | D | Rename over file or directory / conflict | — |
| C07 | G6 | D | Rename across directories / second sync fails | — |
| C08 | G6 | D | Case-only rename / intermediate collision | — |
| C09 | G6 | D | Open file / writer active | — |
| C10 | G6 | D | Busy executable or library / deny rename | — |
| C11 | G6 | D | Directory used as cwd / concurrent use | — |
| C12 | G6 | D | Watched or bound directory / mount changes | — |
| C13 | G3 | F | Invalid target characters / reject | — |
| K01 | G1 | F | Same mount single file / late occupant | N01,N03 |
| K02 | G4 | F | Cross-mount single file / destination detaches | — |
| K03 | G1 | F | Empty file / unexpected data | soak |
| K04 | G1 | D | Multi-GB file / short I/O | — |
| K05 | G3 | F | Many small files / one fails | — |
| K06 | G3 | D | Deep tree / depth limit | — |
| K07 | G3 | D | Wide tree / descriptor pressure | — |
| K08 | G4 | D | Sparse file / dense expansion | — |
| K09 | G4 | D | Trailing data after hole / truncated tail | — |
| K10 | G4 | E | Preserve symlink / retarget | — |
| K11 | G4 | E | Tree with links / escaping target | — |
| K12 | G4 | D | Full hardlink set / split group | — |
| K13 | G4 | D | Partial hardlink set / extra link | N06 |
| K14 | G3 | E | FIFO socket device / unsafe open | — |
| K15 | G1 | F | Mode and mtime / alter staged mode | N01 |
| K16 | G1 | E | Ownership / inherited group differs | N01 |
| K17 | G4 | E | ACL and xattrs / dropped values | — |
| K18 | G4 | F | Unsupported ACL or xattrs / conversion refused | — |
| K19 | G1 | E | Destination parent link / swap | — |
| K20 | G3 | D | Volume root / nested mount | — |
| P01 | G2 | D | Skip / target changes | — |
| P02 | G2 | D | Keep Both / candidate taken | — |
| P03 | G5 | D | Replace / old identity changes | — |
| P04 | G2 | D | Cancel decision / late reply | — |
| P05 | G3 | F | Mixed conflict / continue policy | — |
| P06 | G3 | D | Directory merge / interrupted child | — |
| P07 | G2 | D | File vs folder / type swap | — |
| P08 | G2 | D | Repeated candidate collisions / exhaustion | — |
| P09 | G5 | D | Approved destination replaced / exchange race | — |
| P10 | G5 | D | Approved source changed / verification fails | — |
| P11 | G2 | F | Equal size and time / different hash | — |
| P12 | G2 | D | Read-only occupant / no overwrite | — |
| F01 | G1 | D | Staged write / ENOSPC | E01 |
| F02 | G1 | D | Stage mkdir / ENOSPC | — |
| F03 | G1 | D | Stage write / EDQUOT | — |
| F04 | G1 | F | Source read / EIO | — |
| F05 | G1 | F | Destination write / EIO | — |
| F06 | G1 | F | File or directory sync / EIO | E02,E04 |
| F07 | G3 | F | Tree / permission lost | — |
| F08 | G1 | F | Source disappears during transfer / unlink | X01,X03 |
| F09 | G1 | F | Source changes during transfer / truncate or overwrite | X02 |
| F10 | G1 | D | Destination parent / rename or removal | — |
| F11 | G1 | D | Destination / read-only remount | — |
| F12 | G1 | D | Before first write / kill | K07 |
| F13 | G1 | D | Staged before publish / kill | K09–K12 |
| F14 | G1 | D | Published before journal / kill | K13 |
| F15 | G1 | D | Durable before cleanup / kill | K16 |
| F16 | G0 | D | Journal alone / ENOSPC | E05,E07-gap |
| F17 | G0 | D | Journal write / short or torn | J01-pending |
| F18 | G1 | F | Stage creation / deny mkdir | — |
| F19 | G0 | D | No-replace missing / false capability | N04-model |
| F20 | G1 | F | Worker reports complete / exits nonzero | — |
| F21 | G3 | F | Partial tree / item N+1 fails | — |
| F22 | G1 | D | Retry / lost reply | K19 |
| M01 | G6 | D | Same-mount move / crash after rename | — |
| M02 | G6 | D | Cross-mount move / verify fails | — |
| M03 | G6 | D | Move conflict / stale decision | — |
| M04 | G6 | D | Move into descendant / alias | — |
| M05 | G6 | D | Move onto itself / same inode | — |
| M06 | Out | D | Undo move / occupied original | — |
| M07 | G6 | D | Source removed / precommit | — |
| M08 | G6 | F | Source deletion fails / permission | — |
| M09 | G6 | D | Durable copy / crash before removal | — |
| M10 | G6 | D | Unlink / crash before final journal | — |
| M11 | G6 | D | Read-only source parent / unlink denied | — |
| M12 | G6 | F | Different profiles / lost attribute | — |
| M13 | G10 | D | Paste cut twice / consumed offer | — |
| D01 | G7 | D | Trash file / metadata failure | — |
| D02 | G7 | D | Trash tree / partial failure | — |
| D03 | G7 | D | Volume Trash / alternate mount | — |
| D04 | G7 | D | Trash unavailable / denial | — |
| D05 | G7 | D | Permanent removal / confirmation revoked | — |
| D06 | G7 | D | Read-only file / parent denial | — |
| D07 | G7 | D | Busy file / active writer | — |
| D08 | G7 | D | Directory in use / cwd | — |
| D09 | G7 | F | Delete tree / partial denial | — |
| D10 | G7 | D | Delete link / target swap | — |
| D11 | G7 | D | Restore / parent missing | — |
| D12 | G7 | D | Restore / occupied name | — |
| D13 | G7 | D | Empty Trash / new arrival | — |
| D14 | G7 | F | Empty Trash / busy entry | — |
| D15 | G7 | D | Mount point / nested mount | — |
| D16 | G7 | D | Root or home / alias | — |
| U01 | G9 | A | USB insert / duplicate signals | — |
| U02 | G9 | A | Automount / rival mount | — |
| U03 | G9 | A | Automount denied / locked device | — |
| U04 | G9 | E | Encrypted device / incorrect credential | — |
| U05 | G9 | D | Unmount / delayed signal | — |
| U06 | G9 | D | Busy unmount / cwd | — |
| U07 | G9 | D | Eject / second partition busy | — |
| U08 | G9 | F | Unplug during read / short read | — |
| U09 | G1 | D | Unplug during write / EIO | — |
| U10 | G1 | D | Unplug before publish / stale root | — |
| U11 | G1 | D | Same path / different volume | — |
| U12 | G9 | D | Internal USB SD / misclassification | — |
| U13 | G9 | F | Read-only media / write attempt | — |
| U14 | G9 | D | Dirty volume / read-only fallback | — |
| U15 | G9 | D | Identical labels / reorder | — |
| U16 | Out | D | Network transfer / disconnect | — |
| U17 | Out | D | Network mount / late reconnect | — |
| U18 | G3 | D | Nested bind / mid-walk mount | — |
| A01 | G8 | F | Zip and tar / truncated stream | — |
| A02 | G8 | E | Parent traversal / escape | — |
| A03 | G8 | E | Absolute member / escape | — |
| A04 | G8 | E | Symlink / later child escapes | — |
| A05 | G8 | E | Hardlink explosion / entry cap | — |
| A06 | G8 | E | Sparse or inflated data / byte cap | — |
| A07 | G8 | E | Encrypted archive / missing secret | — |
| A08 | G8 | E | Wrong password / partial output | — |
| A09 | G8 | F | Corrupt central directory / late failure | — |
| A10 | G8 | D | Extract / disk full | — |
| A11 | G8 | D | Extract / cancel | — |
| A12 | G8 | D | Extract / occupied name | — |
| A13 | G8 | D | Extract and delete / Trash fails | — |
| A14 | G8 | D | Extraction fails / retain input | — |
| A15 | G8 | E | Source link / retarget | — |
| A16 | G8 | E | Nested archive / depth cap | — |
| A17 | G8 | D | Encoding mismatch / duplicate member | — |
| B01 | G10 | E | URI list / malformed escapes | — |
| B02 | G10 | D | Cut to other app / ambiguous completion | — |
| B03 | G10 | A | Paste text / invalid path | — |
| B04 | G10 | D | Drop in place / collision | — |
| B05 | G10 | D | Drop into descendant / alias | — |
| B06 | G10 | D | Cross-device drop / ambiguous action | — |
| B07 | G10 | D | Modifier keys / action changes | — |
| B08 | G10 | D | Owner exits / truncated stream | — |
| B09 | G10 | A | Large offer / length cap | — |
| B10 | G10 | D | Paste / unmounted source | — |
| G01 | G4 | F | Readable unwritable file / mode mismatch | — |
| G02 | G3 | F | Mixed tree / denied child | — |
| G03 | G1 | E | Setuid or setgid / privilege leak | N05 |
| G04 | G4 | E | Executable bit / unexpected change | — |
| G05 | G4 | E | ACL / inherited grant | — |
| G06 | G4 | F | ACL / unsupported target | — |
| G07 | G4 | E | Capability xattr / privilege leak | — |
| G08 | G4 | D | Immutable file / mutation denied | — |
| G09 | G4 | E | Foreign owner / ownership conversion | — |
| G10 | G4 | E | Link permissions / target affected | — |
| G11 | G4 | D | Sticky directory / competing owner | — |
| O01 | G10 | A | Default handler / disappears | — |
| O02 | G10 | A | Chosen app / stale entry | — |
| O03 | G10 | A | No registered app / fallback | — |
| O04 | G10 | A | Handler / spawn fails | — |
| O05 | G10 | E | Change default / persistence denied | — |
| O06 | G10 | F | Multiple opens / partial launch | — |
| O07 | G10 | E | Executable / accidental run | — |
| O08 | G10 | E | Terminal / unusual directory name | — |
| O09 | G10 | E | Reveal request / invalid URI | — |
| X01 | G1 | D | Two jobs one directory / overlap | — |
| X02 | G1 | D | Same final name / simultaneous publish | N03 |
| X03 | G10 | D | Refresh during transfer / stale row | — |
| X04 | G7 | D | Delete while copying / overlap | — |
| X05 | G1 | D | Second instance / lock contention | W01 |
| X06 | G3 | D | Pause resume cancel / wrong job | — |
| X07 | G1 | D | Logout / worker survives | W02 |
| X08 | G1 | D | Resume / changed mount | — |
| X09 | G1 | F | Clock jump / deadline or mtime | — |
| Z01 | G1 | D | Coordinator death / each transition | K01–K19 |
| Z02 | G1 | D | Worker death / partial stage | K08b |
| Z03 | G1 | D | Group death / partial stage | K08 |
| Z04 | G1 | D | Reboot after rename / missing outcome | — |
| Z05 | G6 | D | Reboot before delete / stale identity | — |
| Z06 | G1 | D | Owned orphan / recovery | R01 |
| Z07 | G1 | D | Unowned staging / cleanup | K03 |
| Z08 | G1 | F | Matching published file / lost record | K13 |
| Z09 | G1 | D | Wrong published bytes / recovery | — |
| Z10 | G0 | D | Truncated committed tail / invalid JSON | J01-pending |
| Z11 | G0 | D | Earlier corruption / checksum | J02 |
| Z12 | G1 | D | Published claim / absent file | J03 |
| Z13 | G1 | D | Rival recovery / Busy | W01 |
| Z14 | G1 | D | Recovery interrupted / rerun | R01–R03 |
| Z15 | G0 | D | Journal disk full / data healthy | E05,E07-gap |
| H01 | G10 | F | Progress and ETA / zero rate | — |
| H02 | G1 | D | Cancel and escalation / stalled worker | Q01–Q03 |
| H03 | G10 | D | Apply-all decisions / stale scope | — |
| H04 | G3 | F | Mixed outcomes / wrong totals | — |
| H05 | Out | D | Undo / irreversible operation | — |
| H06 | G10 | A | Open destination / removed path | — |
| H07 | Out | A | Sleep inhibition / denial | — |
| H08 | G10 | F | Completion notice / lost bus | — |
| H09 | G10 | D | Close last window / active job | — |
| V01 | G10 | E | Writable startup paths / unintended paste | — |
| V02 | G3 | E | Recursive link / points to root | — |
| V03 | G8 | E | Archive / destination escape | — |
| V04 | G4 | E | Downloaded executable / implicit grant | — |
| V05 | G1 | E | Elevated invocation / refuse | — |
| V06 | G9 | A | Polkit denial / stale reply | — |
| V07 | G10 | E | Clipboard disclosure / stale owner | — |
| N01 | G1 | D | Stage and destination / different mounts | — |
| N02 | G1 | D | Bind-mounted destination / changed binding | — |
| N03 | G3 | E | Ancestor replaced by link / mid-walk | — |
| N04 | G1 | E | Source substituted / validation to open | — |
| N10 | G3 | D | Case pair / destination folding | — |
| N11 | G3 | D | Unicode normalization / equivalent names | — |
| N12 | G2 | D | Reserved names and trailing spaces or dots / alias | — |
| N13 | G2 | D | Keep Both suffix / component overflow | — |
| N14 | G2 | D | Unrepresentable name / conversion loss | — |
| N20 | G1 | F | Virtual zero-size file / unexpected bytes | — |
| N21 | G1 | D | Infinite source / device stream | — |
| N22 | G1 | F | Growing source / append during transfer | — |
| N23 | G4 | D | Active database / live WAL | — |
| N30 | G3 | F | Wide tree / EMFILE | — |
| N31 | G1 | D | Inodes exhausted / blocks available | — |
| N32 | G3 | D | Deep tree / stack limit | — |
| N33 | G0 | D | User-available space / reserved blocks | — |
| N34 | G3 | D | Million items / memory pressure | — |
| N40 | Out | F | Kernel range copy / short transfer | — |
| N41 | Out | F | Reflink / false verified byte count | — |
| N42 | G4 | F | Coarse timestamp / false equality | — |
| N43 | G1 | F | Cached verification / persisted mismatch | readback-local |
| N50 | G7 | D | USB Trash / cross-mount fallback | — |
| N51 | G7 | E | Unsafe shared Trash / symlink or missing sticky bit | — |
| N52 | G7 | D | Orphan trashinfo / split commit | — |
| N60 | G0 | D | Unknown journal version / incompatible reader | — |
| N61 | G1 | D | Stable descriptor lock / PID reuse | W01 |
| N62 | G0 | D | Record framing / torn write | J01,J02 |
| N63 | G1 | D | Separate journal device / asymmetric sync failure | — |
| RS01 | G1 | F | Partial or vanished / exits 23 and 24 | — |
| RS02 | G1 | F | Quick check / same size and time | — |
| RS03 | G1 | D | Temporary files / foreign lookalike | K08/K08b, W04/05 pre-release PASS; W06 actual worker rename FAIL; W07 actual worker unlink FAIL |
| RS04 | G2 | D | Option-like names / missing separator | — |
| RS05 | G1 | F | Worker succeeds / hash disagrees | — |
| RS06 | G0 | F | Tool mismatch / changed binary | — |
| RS07 | G1 | F | Hang or kill / silent worker | K07,K08b |
| RS08 | G10 | F | Progress / raw path bytes | — |
