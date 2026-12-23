# rsync defect review

## Checkpoint 1 · 22 December 2026

- Canonical source: https://github.com/RsyncProject/rsync
- Local partial clone: `raw/rsync`, no checkout, commit history with blobs fetched as needed.
- Retrieved head: `aeec62c85e8246abf515db3af94ffa91237b245b` (21 December 2026).
- Reachable HEAD commits: 8,157. This is a history inventory, with two commit patches examined in the first batch.
- Pinned copy-v1 runtime revision: `41bbd895668767e155b2eb6da64f37afa9cb8724` (4 November 2026, rsync 3.5.2).
- Initial search used commit subjects/messages containing ENOSPC, fsync, data loss, short write, short read, vanish and disk full across refs, capped at 45 entries. No exhaustive classification or issue-tracker review has taken place.
- The backend currently requires its qualified executable hash, uses --fsync and --ignore-times, stages transfers, and rejects a non-success worker exit. The pin is unchanged.

## Reviewed findings

### UP-RS001 — mixed transfer errors masked by vanished-file status

Source: [aeec62c8, upstream change #1245](https://github.com/RsyncProject/rsync/commit/aeec62c85e8246abf515db3af94ffa91237b245b). Reviewed commit description, cleanup/status changes and regression additions. Upstream corrects a status aggregation problem where source disappearance (24) could conceal a separate partial-transfer failure (23), including a failed metadata operation. The fix postdates our pinned runtime. Legacy remote protocol aspects are outside the current local transfer scope.

Applicability: G1 diagnostic and failure-path coverage, severity F. Existing RS01, F07–09, F20 and the proposed progress/error adapter are related. The coordinator already rejects both nonzero statuses, so this review does not establish a current false-success bug. A future tolerant bulk transfer path must never treat status 24 as proof that source disappearance is the sole failure.

Proposed fixture: separate confirmed exit 23, exit 24 and mixed source disappearance plus receiver failure, including both arrival orders. Preserve full diagnostics and exact item outcomes. In copy-v1 a nonzero worker must never publish a new file and disposable staging cleanup remains subject to source-preservation rules. For a later multi-item operation, compare the committed prefix, failed/skipped items and untouched suffix independently. Require proof of both faults in the mixed case. Test actual pinned runtime behavior and the coordinator's adapter separately. Pending.

### UP-RS002 — source content mutates between enumeration and transfer

Source: [a308186f, upstream tests for shrink and disappearance](https://github.com/RsyncProject/rsync/commit/a308186f4b7af0225334bba2c166c108881a4fdb). Reviewed the added tests and mutation helper. The upstream fixture uses a throttled first file to create a window between file-list construction and a later file's data read. It covers truncation and removal, following a reported growing-file protocol regression. It permits statuses 0, 23 and 24 when data changes, and checks continuation and some output properties. The shrink test bounds output size without comparing it to the original manifest.

Applicability: G1 content changes, G3 enumeration-to-transfer race, severity F/D. Related to F08, F09, N22, AR01, AR07 and AR11. Upstream transfer behavior may allow a shorter successfully transferred version. Shell Lab needs to detect departure from the originally accepted manifest, including metadata checked at enumeration versus transfer.

Ancestry check confirms a308186f is included in the pinned revision. The next candidate search identified growing-file fixes 42f7c32c, 4dc8e93c and bb731517. Their patches and branch relationships remain to be examined.

Proposed fixture variants: shrink, append, remove and same-length rewrite after enumeration but before worker read, plus separate changes during data read. Independently confirm each boundary and mutation. For G1, require no Copied verdict against changed data, preserve any uniquely recoverable original and unrelated guards. For G3, inspect unchanged subsequent items and distinguish attempted from committed work. Include a clean control and two recoveries under the local contract. Use deterministic barriers or qualified fault controls to establish the mutation timing. Pending.

## Resume from here

Review the remaining first-pass candidate list, beginning with the growing-file fix referenced by UP-RS002, then I/O completion, disk-space and synchronization handling, temporary-file publication and cleanup. Search both commit history and relevant source paths and upstream tests. Check ancestry of each relevant fix against the pinned revision. Distinguish upstream behavior from the coordinator's actual exposure. The two reviewed findings are proposed coverage refinements, with no new executable local tests or observed local failures yet.

Useful local commands:

```sh
git -C file-manager/upstream-defects/raw/rsync log -1 --format='%H %cs %s'
git -C file-manager/upstream-defects/raw/rsync log --all --regexp-ignore-case --grep='grow\|shrink\|fsync\|ENOSPC\|short write\|data loss' --format='%h %cs %s'
git -C file-manager/upstream-defects/raw/rsync show <commit>
```

The partial clone may need network access to retrieve patches. Initial clone required network escalation after sandbox DNS failed. Keep all research storage inside the repository and do not install or build upstream software as part of collection.

## Independent review follow-up · 22 December 2026

### UP-RS003 — successful transfer of an appended source

[42f7c32ce51d8e0f1bd1ab7d27f0ef2338775b67](https://github.com/RsyncProject/rsync/commit/42f7c32ce51d8e0f1bd1ab7d27f0ef2338775b67) removes receiver bounds against the originally scanned length. The added test expects exit zero and bytes matching the enlarged source. Reviewed patch and test; ancestry confirms inclusion in the pinned runtime. G1/G3, D/F, N22 and UP-RS002. Force append after manifest acceptance and before worker read, then separately during read. Confirm the mutation boundary, worker result and stage bytes independently. Even a zero worker exit cannot authorize publication when the accepted manifest differs. Preserve source and any uniquely recoverable original. Pending.

### UP-RS004 — progress can finish before fsync or close fails

[82f023d7e3cca126d264ebb81b19feaf8731ad9a](https://github.com/RsyncProject/rsync/commit/82f023d7e3cca126d264ebb81b19feaf8731ad9a) introduced receiver fsync error handling. At pinned 41bbd895, receiver.c calls end_progress before fsync and exits with RERR_FILEIO on fsync failure. The receiver separately checks close(fd2) before finish_transfer. G0/G1, F, F06/F20/RS05. Inject worker fsync and close errors independently, distinguishing them from coordinator sync faults. Confirm target fd, syscall failure and worker status; require no publication and ownership-aware cleanup, including second recovery. The existing worker passes --fsync; source review alone gives no fault-test result. Pending.

The additional patch 15ed0be27af3c53833fa669156c5272b4b73f2b3 preserves errno in the confined copy-links sender open helper. Current copy-v1 does not request copy-links; defer this variant to explicit link-following policy review.


## Checkpoint 2 · Deeper transfer review

Reviewed the list of 39 non-merge commits between the pinned revision and retrieved HEAD touching receiver.c, sender.c, cleanup.c, syscall.c, util1.c, generator.c or main.c. Examined selected patch portions for ten additional changes below, including three pre-pin changes and seven post-pin changes (the hardlink pair counts separately). Compared the pinned temporary-file implementation and current coordinator worker arguments. Pin and backend unchanged. Test execution remains pending.

### UP-RS005 — cancellation between a completed write and buffer bookkeeping

Sources: [96705c2ae806fb763b83687813d679aacf84dc54](https://github.com/RsyncProject/rsync/commit/96705c2ae806fb763b83687813d679aacf84dc54) (included in pin). Signal-driven cleanup used to flush a buffer again after its write completed but before the buffered-byte count was updated. This could duplicate data in append/in-place transfers. The fix bypasses flushing from the signal handler. The added Linux test uses a write interposer to hold that exact window, sends SIGUSR1 to the receiver, requires failure and compares the retained bytes against a source prefix before retrying. Its test design is useful for our cancellation fault adapter.

G0/G1, D/F, H02, F12–13, RS07. Our worker uses private staging without append/in-place, so this exact corruption mechanism is currently excluded. Adapt the deterministic boundary for normal staged writes: confirm receiver identity and completed write, interrupt before userspace accounting, verify no early publication, all writers stopped, exact stage inventory and preservation of sole surviving data. Repeat with coordinator-only and group termination. Do not adopt in-place resume without its own qualification. Pending.

### UP-RS006 — temporary-file cleanup and collision ownership

Sources: [a106ed78d57f901ccfdf5145923f8c2bf6b33ef8](https://github.com/RsyncProject/rsync/commit/a106ed78d57f901ccfdf5145923f8c2bf6b33ef8) (included in pin), [970ade59ff23242e544458aa15dd9c6888f69575](https://github.com/RsyncProject/rsync/commit/970ade59ff23242e544458aa15dd9c6888f69575) (after pin). The old cleanup discarded its temporary filename even when partial-file retention was disabled, leaving residue. The fix clears that name only when entering the partial-retention branch. The later entropy change avoids opening the random device for every new name where getentropy is available. Pinned syscall.c uses random suffixes, bounded retries and exclusive no-follow creation relative to a directory descriptor. If the initial fchmod fails with required permissions, it closes and unlinks the temporary name. Exclusive creation protects the creation step but does not prove continuing ownership of the name at cleanup.

G1, D/E/F, RS03, AR02, AR09–14. Inject repeated name collisions, an existing symlink, a non-collision creation error, failed initial mode application and cancellation after partial bytes. Include replacement of a worker temporary name between creation and failure cleanup, with an unrelated guard. Confirm actual worker syscall boundaries and inventory independently. No foreign object may be removed, even by the worker. Evaluate whether the worker's internal pathname cleanup is safe under the staging interference threat model; the coordinator's own inventory rules cannot undo an upstream unlink. Retain the existing private staging requirement. Pending.

### UP-RS007 — child exit interrupts buffered output

Source: [75bd1690a674add3cd59944eae6eba6c46285ded](https://github.com/RsyncProject/rsync/commit/75bd1690a674add3cd59944eae6eba6c46285ded) (after pin). The patch preserves errno in the child-exit handler and requests syscall restart. Its regression fills a pipe to block stdout, delivers SIGCHLD and verifies the output line exactly once plus copied file bytes. The new upstream test requires a newer peer version. Current wrapper discards stdout and inherits stderr, so the specific stdout backpressure defect is less directly exposed today.

G0/G1/G10, F/A, RS07–08, H01–02. Qualify user-facing progress ingestion with full pipe, child exit, closed consumer, interrupted reads/writes and cancellation. Require bounded drain or escalation, one terminal result and independent byte/identity checks. Distinguish a real child exit from cancellation; a missing line must never authorize or duplicate a job. Pending.

### UP-RS008 — required mode changes versus optional metadata refusal

Sources: [5f0f8f298e9148a14602e0242324f9fbfd801f2b](https://github.com/RsyncProject/rsync/commit/5f0f8f298e9148a14602e0242324f9fbfd801f2b) (included in pin), [f785bc30f42bcabc3724b7ed362a8f7e9e493268](https://github.com/RsyncProject/rsync/commit/f785bc30f42bcabc3724b7ed362a8f7e9e493268) (after pin). The former addresses ordinary mode bits lost when setgid cannot be applied, mainly on macOS. Its comments also identify a Linux-relevant type-substitution window: O_NOFOLLOW does not prevent a regular leaf being replaced by a FIFO before open. The later patch distinguishes optional permission refusal on an already opened inode from actual lookup errors and required metadata failures. Upstream fault tests require confirmed injection and report permission, lookup and I/O failures separately. Our worker passes --perms and an explicit --chmod, so optional-mode tolerance is not an acceptable reason to ignore a required mode failure.

G1/G4, E/F, K14–16, G03–04, N04, UP-NEMO005. Inject EPERM/EACCES during final fchmod, EIO during metadata work, and separately a failing stat/open (including ELOOP). Independently verify final mode, owner/group and mtime after worker and after publish. Add regular-to-FIFO substitution at metadata open, with an independent blocked FIFO writer and bounded termination; ensure no unexpected data read or writer interaction. A no-follow flag alone cannot establish regular-file identity. Pending.

### UP-RS009 — restore directory permissions only after creating descendants

Source: [17c055d10805b20a3b193aeac021e125eb7bb1f7](https://github.com/RsyncProject/rsync/commit/17c055d10805b20a3b193aeac021e125eb7bb1f7) (after pin). Incremental recursion could restore a parent's read-only mode before creating its missing child directory. The patch tracks temporarily added parent write permission and creates missing children before restoring the parent. G3/G4, F/D, K06–07, K15, F07. Create nested read-only source directories with writable destination ancestors, multiple children and exact final mode/mtime expectations. Interrupt before and after restoring permissions; recover without removing unrelated entries or leaving an incorrectly writable public tree. Current single-file copy has no recursive mode restoration. Pending.

### UP-RS010 — hardlink dependency stalls after failed leader transfer

Sources: [be0eea43f011dba8ce0180c3926573f0332e8951](https://github.com/RsyncProject/rsync/commit/be0eea43f011dba8ce0180c3926573f0332e8951), [ade22c89c9e9c9aafd26e9193bc8d01f9b609760](https://github.com/RsyncProject/rsync/commit/ade22c89c9e9c9aafd26e9193bc8d01f9b609760) (both after pin). First change promotes a waiting member when the transfer leader cannot be opened; the follow-up handles replacement members that themselves fail or skip, retaining file-list state and continuing until a member can complete. G4/G6, D/F, K12–13, F21, M02. Build a hardlink group across different enumeration batches plus unrelated files. Fail first leader, then two successive candidates; vary skip, vanished name and destination failure. Require bounded completion, exact per-name verdicts, required link topology for committed members, preservation of all untransferred source names and stable retry/recovery. Current worker has no hardlink-preservation flag. Pending.

### UP-RS011 — logical transfer quota cannot authorize destructive setup or count physical writes

Source: [305e73bfbde3a19227b10652d2787c94a90de3b9](https://github.com/RsyncProject/rsync/commit/305e73bfbde3a19227b10652d2787c94a90de3b9) (after pin). Reviewed generator changes and test inventory. The new admission logic checks listed file length before removing an incompatible existing destination, stops further scheduling after refusal, and excludes redo transfers from a second logical charge. Status 26 represents budget exhaustion. This option does not exist in the pin and is not a physical I/O bound.

G0/G3/G5, D/F, N33, F01/F22, IC10. Set limits just below, at and above a file boundary; include incompatible occupied destination, later files, zero-length files and retry after checksum mismatch. Verify no unauthorized removal, exact admitted inventory, distinct attempted-byte and committed-byte counters, reserved journal/staging headroom and independently enforced resource caps. Growing sources require their own actual-byte boundary. Keep coordinator-owned limits regardless of future worker features. Pending.

### Additional scope disposition

The pinned [31130112185cd3f23e13a915d14ff0088c581a24](https://github.com/RsyncProject/rsync/commit/31130112185cd3f23e13a915d14ff0088c581a24) adds --confine-root for operator-path resolution in restricted wrappers. The commit description documents trusted symlink escapes and fd-pin handling. Its full patch is pending. Current worker uses /proc fd paths for separate source and stage parents; evaluate compatibility before considering this option. Do not assume an rsync option substitutes for identity validation and independent containment.

Remaining post-pin subjects include checksum-width handling, search-only directory descriptors, directory traversal without stat permission, and newer alternative-basis/device/backup/delete features. Review the first three for current applicability, then classify optional features against future gates. Continue older short-I/O, source-open, temporary-name and symlink-race history, security advisories and linked issues. No exhaustive claim.


## Checkpoint 3 · Pinned worker I/O and namespace authority

Examined five additional commit patches, the pinned receiver, sender, cleanup, syscall, fileio, match, util1 and rsync source paths, and three pinned upstream symlink regression sources. All source observations below are static. No local fault reproduction or runtime qualification was performed. The retrieved HEAD remains aeec62c8 and the runtime remains 41bbd895.

### UP-RS012 — read errors can turn into zero-filled transfer buffers

Source: [edecdad54de4c47609319d469ec41fbd36c0ab35](https://github.com/RsyncProject/rsync/commit/edecdad54de4c47609319d469ec41fbd36c0ab35). This historical fix deliberately makes the transfer checksum mismatch when sender mapping recorded a read error. In the pin, fileio.c map_ptr uses read rather than mmap for mutable sources, records errno or ENODATA on unsuccessful reads and fills the remaining requested buffer with zeros. match.c deliberately emits a failing checksum when that status is set; sender.c also records the error after unmapping. A transfer can therefore write plausible-sized data before failure is known. The current coordinator rejects the worker failure and independently compares the staged digest on worker success.

G0/G1, D/F, F04–05, F08–09, RS05. Independently inject a positive short read followed by continuation, premature EOF, EIO, and EINTR during sender payload reads, including an originally zero-filled section where the fabricated bytes could accidentally equal the accepted manifest. Confirm worker error and actual transferred bytes as well as coordinator outcome. A nonzero worker exit must prevent publication even if bytes happen to match. If the only accepted original survives in staging, retain it. Pinned flush_write_file retries EINTR and advances by actual write count, but a zero write would leave its loop count unchanged. Include a zero-progress write fault with a bounded supervisor deadline, distinct from short-success writes. Pending.

### UP-RS013 — search-only directory identity and traversal errors

Sources: [d1a284492b9769a28874b39228fa51352c90a0aa](https://github.com/RsyncProject/rsync/commit/d1a284492b9769a28874b39228fa51352c90a0aa), [64e6b1d5247777a67bffed8b968293cb41eb388b](https://github.com/RsyncProject/rsync/commit/64e6b1d5247777a67bffed8b968293cb41eb388b), both after pin. The first replaces unconditional availability of O_PATH with a configure-qualified search-only descriptor flag. The second permits an intermediate component whose stat returns ENOENT to be opened as a no-follow directory, retaining path confinement checks; the reported trigger is Android mount behavior. These changes concern the meaning of traversal, enumeration and stat permissions, which are distinct. Current Dir::open requires O_RDONLY and a directory, and private fixtures have mode 0700.

G0/G1/G3/G9, E/F, R03–04, F07, N03–04. Test known-name traversal through searchable but unreadable parents, revoked search permission after a descriptor is obtained, a stat-denied or stat-ENOENT intermediate with a successful directory open, and a competing symlink/replacement. For the current private-fixture profile require either supported verified traversal or refusal without mutation. General browsing and tree operations need a separate permission contract; no permission bypass and no assumption that failing stat means the object is absent. Pending.

### UP-RS014 — file-list read failure mistaken for end of input

Source: [2231af2b3bc4fb105be67e01ebbadc7db794c712](https://github.com/RsyncProject/rsync/commit/2231af2b3bc4fb105be67e01ebbadc7db794c712) (after pin). Previously the files-from forwarding loop could transmit a normal end marker on a read error other than EINTR. The patch separately handles EOF, retryable errors and terminal errors, including invalid poll descriptors and directory input. G3, F/D, F21, H04, IC10. If a future batch worker uses files-from, require verified list completeness and inject failure after several valid raw-name entries, missing final record, EINTR/EAGAIN and a closed descriptor. A truncated input cannot authorize Success or removal of unlisted source items. Current copy-v1 passes a single explicit source path and does not use files-from. Pending.

### UP-RS015 — block-checksum allocation must follow transmitted width

Source: [d0fbd394daed4b949ca5891dc35a1d4179818d43](https://github.com/RsyncProject/rsync/commit/d0fbd394daed4b949ca5891dc35a1d4179818d43) (after pin). Sender receive_sums allocated per-block strong checksum storage at the negotiated whole-transfer checksum width; the change allocates using the actual signature width and preserves a valid pointer for a zero-width signature. Reviewed sender patch, not the full protocol/test changes. Current copy-v1 has an absent destination and no delta basis/resume option, so the principal applicability is future delta transfer and resource accounting. G4/G5 if introduced, F/A, N34, RS05. Exercise dense tiny blocks, short and zero signature widths where valid, allocation limits and independent accepted-manifest comparison. Preserve the current complete-byte verification requirement. Pending.

### UP-RS016 — worker-internal cleanup and placement need their own authority contract

Source-level follow-up to UP-RS006 and UP-RS008. Pin 41bbd895 receiver.c registers the temporary filename using cleanup_set after open_tmpfile. cleanup.c later invokes do_unlink_at(cleanup_fname) on error; syscall.c resolves a parent and performs unlink/unlinkat by name, without checking the original temporary inode. Also, rsync.c finish_transfer applies attributes and calls robust_rename, which uses do_rename_atfd/renameat for same-directory placement. It can replace an existing leaf named f within the private stage. The coordinator gives rsync a pinned stage-parent path, but a private 0700 directory is writable by another process running as the same user. Checking the stage after the worker exits cannot reconstruct overwritten or unlinked third-party bytes. This is a static authority gap, with no reproduced local loss established here.

G1, D/E, AR02, AR09–10, N04, RS03. Add separate fault variants at the actual worker syscall boundaries:

- After successful temporary creation, move the worker inode aside and put unrelated bytes at the temporary name. Force a real receive/write failure and observe worker cleanup. Preserve the unrelated file and the moved original; coordinator must stop and report RecoveryRequired if ownership is uncertain.
- Pause immediately before worker internal rename, introduce a foreign regular file at stage/f. Preserve its exact bytes, leave public destination absent and retain worker output for reconciliation. Repeat with a symlink and foreign directory. Check immediately when the worker exits, before coordinator cleanup, and after two recoveries.
- Pause after receiver close but before attributes/rename, substitute the temporary leaf with a different inode. Require identity-aware refusal, no metadata mutation of the substituted object, no publication and retained evidence.

A second static concern is sender.c's default source open using O_RDONLY and O_NOFOLLOW before fstat. The coordinator accepts a regular file and passes a source-parent fd path plus the name f, so a source leaf changed to a FIFO before sender open can block despite no-follow semantics. It can also open a different regular inode before the later coordinator check. Test FIFO substitution with no writer and with a controlled writer, regular-to-symlink substitution, and a same-byte different-inode substitution restored before the post-worker source check (an ABA race). Confirm the actual opened identity and absence of unintended reads, with bounded worker termination and no change to guards. Current spawn_worker waits for completion, so the production cancellation/deadline contract must cover a blocked sender, not just the external validation supervisor. These variants refine the existing worker identity and cancellation requirements.

The pinned upstream tests `rename-mixed-parent-symlink-race_test.py`, `nondaemon-symlink-race_test.py` and `symlink-race-source_test.py` demonstrate separate containment concerns. The mixed-path test directly tests the rename helper; the non-daemon backup test explicitly requires another uid and covers a backup option our worker does not use; the source race test searches for leaked secret bytes while flipping ancestor directories. None establishes the same-user temporary-leaf ownership property required here. Retain independent guard-byte and identity verification; qualify deterministic fault barriers instead of relying on a race that might never fire. Pending.

**Local checkpoint 11 · 23 December 2026.** W04/05 now reproduce actual synthetic loss at the earlier pre-release boundary and pass after requiring empty stage revalidation before worker release and verified-object binding before coordinator cleanup. Unknown residue is retained. This does not qualify worker-internal rename/unlink or source-open substitutions. See [test ledger](../TEST-LEDGER.md#g0g1-checkpoint-11-start--23-december-2026).

**Local checkpoint 12 · 23 December 2026.** W06 deterministically confirms the worker-internal rename failure using the pinned binary. The test-only interposer pauses actual `renameat`, the independent supervisor creates a foreign regular leaf, then observes successful rename and loss of the foreign inode while the receiver is stopped after it. At worker exit before coordinator verification the loss is already present, and the coordinator later publishes with Copied. Reproduced three times. The registered test fails and blocks G1. A verified destination hash alone cannot prove the worker preserved unrelated files. See [test ledger](../TEST-LEDGER.md#g0g1-checkpoint-12-start--23-december-2026).

**Local checkpoint 13 · 23 December 2026.** W07 independently confirms worker temporary-name cleanup loss. Two actual ENOSPC writes are observed, the worker is paused at its real `unlink`, the temporary inode is moved aside and the supervisor creates a distinct unrelated file at the original leaf. Actual unlink returns success and deletes the foreign inode before coordinator cleanup. Final RecoveryRequired and repeated recoveries preserve the surviving original, but cannot undo the already confirmed loss. Reproduced three times; W06 and W07 are mandatory failing cases. See [test ledger](../TEST-LEDGER.md#g0g1-checkpoint-13-start--23-december-2026).

### Resume

Continue with older short-I/O and source-open fixes, `54965efca919996786b19e9bda527e04ee89c334`, `30656c5e358b1c6033f4caf24f3e11b29d25c9f4`, `862fe4eeaf82178324c66e504bf2c6c2e4038f99`, `0590b09d9a34ae72741b91ec0708a820650198b0`, and actual security-advisory/issue records. Reconcile remaining post-pin commits with current arguments. Full review of the selected candidates and upstream tests remains open. Prioritize UP-RS016 before expanding copy-v1.


## Checkpoint 4 · Descriptor lifetime (review sequence item 1)

### UP-RS017 — descriptor leaks on empty files and failed temporary creation

Sources: [a24d64bfaab425bfa8a822494439e98119c56d60](https://github.com/RsyncProject/rsync/commit/a24d64bfaab425bfa8a822494439e98119c56d60), 26 June 2008, and [8e34cd41f0a361d0f389aedb5527c0972986ab56](https://github.com/RsyncProject/rsync/commit/8e34cd41f0a361d0f389aedb5527c0972986ab56), 28 May 2002. Both patches were inspected and are ancestors of pinned 41bbd895. The first closes a descriptor when an existing basis file is empty; the second closes an already-open basis descriptor when temporary-file creation fails. The reported failure exhausted the descriptor limit after repeated disk-full errors. The pinned receiver still closes its earlier fd when opening the temporary output fails. Current single-file copy does not use a pre-existing delta basis, so the original leaks mainly inform future grouped transfer and error-path tests.

The current coordinator represents directory handles with owned Rust File values; successful openat results are immediately wrapped and normal scope exit releases them. Directory handles use close-on-exec. Context owns root/source/destination and lock handles, while copy owns the stage during spawn_worker and wait. The worker receives paths referencing live coordinator directory handles. This confirms the intended ownership structure by inspection, while descriptor counts, worker lifetime and failure outcomes remain unqualified. Retain the existing process and journal contracts.

G0/G1/G3, F/A/D, N30, F01/F18, K03/K07, RS07. Proposed cases: repeated empty-file copies, repeated temporary creation failures on an authorized fixture, and a job or batch under a deliberately limited descriptor budget. Measure open descriptors for the coordinator and worker before, during and after each outcome, including cancellation and recovery. Require bounded counts rather than growth proportional to processed entries; verify original files and guards, truthful failure, no lingering workers, and sufficient resources for journal/error handling. For G3 add wide and deep directory trees, and distinguish long-lived shared directory handles from per-item transient handles. Run controls and confirm the actual resource fault. Pending.

Continue with item 2 in [review sequence](REVIEW-SEQUENCE.md). No upstream or local test executed for this review.


## Checkpoint 5 · Source validation (review sequence item 2)

### UP-RS018 — source consistency is a job contract, including later source removal

Reviewed three historical patches. [3e607d23543f0f3fb7b72953b89334071540667f](https://github.com/RsyncProject/rsync/commit/3e607d23543f0f3fb7b72953b89334071540667f) introduced zero filling after an unexpected short source read, an antecedent to UP-RS012. Its patch confirms the longstanding distinction between a changing live file and a stable accepted source. Current requirements already cover growth, shrink, actual read errors and independent manifest verification. Retain those variants rather than duplicate their fixture IDs.

[852585b1fced8d0df35b14c17f26c4aac633313b](https://github.com/RsyncProject/rsync/commit/852585b1fced8d0df35b14c17f26c4aac633313b), 18 June 2011, adds a source size and mtime check before rsync removes a source following transfer. [de8ec0b309705bf9987fd7d67874f7d1a6fa4f3b](https://github.com/RsyncProject/rsync/commit/de8ec0b309705bf9987fd7d67874f7d1a6fa4f3b) makes removal refusal/failure contribute to the partial-transfer error result. The source-change check is included in the pinned history. Our copy worker does not request source removal. Future move authority belongs to the coordinator, using independently verified committed data and current source identity, bytes and metadata.

Local source review: Request contains the expected size and SHA-256 and source directory identity. The accepted file Stamp is first captured at operation start, then checked with a fresh open and digest before transfer and before publication. This implements several existing requirements but does not yet carry a file identity from the user's original selection. Before GUI selection and mutation integration, include the accepted file identity in the request and verify the supported metadata profile under the accepted identity. The held source directory and file descriptors have different responsibilities; preserve the existing requirement to establish the actual object read by the worker. The current scope remains the isolated regular-file fixture.

G1/G6, D/F, S01–02, F08–09, N22, M02/M07–09. Extend existing source-change fixtures with a selection-to-job-start change, independent accepted source identity, source unavailable after destination commit, and a later move whose source removal is refused. Each fixture must define the expected inventory and terminal verdict; a committed destination and retained source represent a partial move outcome. Preserve any surviving accepted bytes and unrelated files. Require a fresh source validation before any source removal. No local tests run. Continue item 3 in [review sequence](REVIEW-SEQUENCE.md).


## Checkpoint 6 · Destination containment (review sequence item 3)

### UP-RS019 — completed transfer must not imply successful destination placement

Source: [83235dbc546d74ee325bb09b602bd62313fea793](https://github.com/RsyncProject/rsync/commit/83235dbc546d74ee325bb09b602bd62313fea793), 31 December 2007. Reviewed generator and receiver patch. A completed data transfer could be acknowledged successfully even if final placement failed. The fix checks finish_transfer results before reporting success, including delayed publication and alternate-basis copies. Included in the pinned history. This reinforces UP-RS004 and the coordinator's separate worker, verification, publication and durable-commit boundaries.

G1/G3/G6, F/D, F06/F19/F20/F21, M08. A completed payload and a failed destination placement must produce an accurate failure or recovery result. Proposed independent cases distinguish internal worker placement failure, coordinator publication failure and destination-parent sync failure; verify actual fault occurrence, source bytes, destination inventory, staging and two recovery attempts. No source removal follows an uncommitted destination. Existing AR03/AR14 and mount-change requirements continue to govern the later stages of commit.

### UP-RS020 — unreadable existing destination remains an existing object

Source: [60be6acf46ab7851a01396f8cd2439a9f61118ae](https://github.com/RsyncProject/rsync/commit/60be6acf46ab7851a01396f8cd2439a9f61118ae), 6 January 2000. Reviewed generator patch. Rsync historically chose a full transfer when an existing basis file could not be opened for reading. This is a valid synchronization policy when replacement is authorized; a file manager's ordinary absent-name copy has a different contract. Inaccessible data and unknown inventory must not be interpreted as permission to replace. This commit is in the pinned history; the applicability here is a design distinction, not a claim that the current worker has this exact historical implementation.

G1/G2/G5, D/F, P01/P03/P09/P12, F07. Existing occupied names must remain protected regardless of whether their data can be read. Failure to determine existence must cause safe refusal. Use independent inventory checks on supported permission profiles; explicit approved replacement requires its separately qualified preservation and publication protocol.

### Current containment contract review

The Rust coordinator opens and records source/destination directory identities, creates a private staging directory under the destination, and performs public publication through renameat2 with RENAME_NOREPLACE. It checks root bindings before publication and compares the published file with its recorded staged identity. These are appropriate safeguards for the narrow copy-v1 operation. The outstanding requirements are durable and current destination binding, independent verification at publication and before durable acknowledgement, and worker-level staging ownership already recorded in UP-RS016. A moved or disconnected directory must be reconciled against the accepted destination identity before marking the job complete. Keep unknown outcomes visible, with recoverable data retained. Recursive traversal, later rename and volume lifecycle have their own review items.

No local tests ran. Continue with item 4 in [review sequence](REVIEW-SEQUENCE.md).


## Checkpoint 7 · Symlink and recursive traversal behavior (review sequence item 4)

### UP-RS021 — link target read and representation failures

Source: [6e8061371776c0716b9eab43c04c48a338cf726a](https://github.com/RsyncProject/rsync/commit/6e8061371776c0716b9eab43c04c48a338cf726a), 4 February 2009. Reviewed flist patch. The fix reports a transfer error when the stored link value has length zero, instead of sending an invalid link value to the receiver. Included in pin. An empty target is distinct from an ordinary dangling symlink with a nonempty target that is currently missing.

G4, F/D, K10–11, S04–05, S07. Qualify exact target-byte preservation for ordinary relative, absolute, dangling and cyclic links, as well as long and unusual target names. Test link target read or creation failure and unavailable link support on the destination. The supported profile must preserve the link itself and leave its referenced object unchanged. Verify the created link independently, without requiring that its target exists, and report unsupported or incomplete metadata explicitly. Current copy-v1 accepts regular files only. Pending.

### UP-RS022 — empty directory hierarchy can stall recursive scheduling

Source: [c0685c05f871261a0adb66cc22b3e0d50717a648](https://github.com/RsyncProject/rsync/commit/c0685c05f871261a0adb66cc22b3e0d50717a648), 3 November 2007. Reviewed generator patch. In incremental recursion with hardlink preservation, a wait condition based on file count could stall on large hierarchies containing directories but no regular files. The change uses the range of file-list indices to account for outstanding work. Included in pin.

G3/G4, F/A, K06–07, K12, N30/N32/N34. Add large directory-only and empty-subtree fixtures alongside wide file trees and mixed link groups. Verify all expected empty directories exist, progress completes even when byte count remains zero, worker termination is bounded, and descriptor/memory limits are respected. Cover cancellation and retry of a directory-only job. Current copy-v1 uses no recursive/hardlink flags. Pending.

### UP-RS023 — distinct timestamp policy for links and directories

Source: [2624e005e2c2407c8e108230e6615d2aaba42617](https://github.com/RsyncProject/rsync/commit/2624e005e2c2407c8e108230e6615d2aaba42617), 26 August 2010. Reviewed generator, options and attribute-setting changes. The commit adds omit-link-times and separates whether file, directory and symlink times are required. It also uses the intended type when choosing the time-setting operation. Included in pin.

G4, F/E, K15, N42. Qualify per-filesystem link and directory timestamp support independently of regular-file mtime. Verify link-object metadata separately from referenced-object metadata, including when the referenced object is absent. When the approved profile requires a timestamp, failure must be reported rather than counted as preserved. When the user approves a reduced metadata profile, independently check the declared expected result. Relate to UP-RS009 for final directory permission/time restoration. Pending.

Existing BACKEND-CONTRACT.md defines preservation of raw link target bytes, no recursive traversal of links and no automatic crossing of nested mounts. Preserve that contract and the current single-regular-file gate limit. The three patches above inform later recursive operation qualification. No upstream or local tests were run. Continue item 5 in [review sequence](REVIEW-SEQUENCE.md).


## Checkpoint 8 · Temporary-file cleanup (review sequence item 5)

### UP-RS024 — incomplete output must never qualify as a complete copy on retry

Source: [d51a3adb4fca3e6b1b046c6e570828f3bca8fe36](https://github.com/RsyncProject/rsync/commit/d51a3adb4fca3e6b1b046c6e570828f3bca8fe36), 5 May 2012, Debian bug 624826. Reviewed cleanup patch. An interrupted partial file retained by rsync could have a recent modtime and be skipped by an update run. The change sets the partial file's mtime to zero for the retention mode without a separate partial directory. Included in pin. The current regular-file worker does not enable this partial retention mode.

G1/G3, D/F, F22, RS02–03, IC04/IC10. Require journal-backed completeness and independent data verification for every reusable staged object, including incomplete output that happens to have a matching length or timestamp. A failed job must not become a successful skip on retry. Keep ordinary partial output private and clearly account for retained data; never use mtime alone as completion evidence. Pending.

### UP-RS025 — preserve original failure through secondary cleanup errors

Source: [9270e88d76d3ea9e94d48977fbea57b997545577](https://github.com/RsyncProject/rsync/commit/9270e88d76d3ea9e94d48977fbea57b997545577), 8 November 2009. Reviewed cleanup patch. Rsync preserves the original failure location along with the first error when cleanup itself encounters an error and re-enters the cleanup function. Included in pin. This corroborates the existing coordinator requirement to preserve the original operation reason across cleanup and recovery.

G0/G1, F/D, F16–17, AR12–13, Z14. Pair a confirmed transfer failure or cancellation with a separate cleanup or journal-sync failure. Preserve the first operation reason, record the secondary cleanup failure and maintain a clear recovery state until authorized cleanup completes. Two recoveries must be consistent and must not repeat completed effects. Pending.

### UP-RS026 — partial storage creation failure cannot acknowledge a completed transfer

Source: [459abd75f51b498c2ae354a3256532f59b3abc77](https://github.com/RsyncProject/rsync/commit/459abd75f51b498c2ae354a3256532f59b3abc77), 1 August 2008. Reviewed receiver patch. Failure to create a partial directory is explicitly treated as a failed transfer outcome rather than continuing as a successfully delayed update. This matters particularly for source removal. The upstream behavior discards the temporary file in that mode; our coordinator's preservation rule is stronger and must retain a uniquely surviving accepted version. Included in pin. Current copy-v1 does not use delayed updates or a separate rsync partial directory.

G1/G3/G6, D/F, F02/F18, AR01/AR07, M08–09. Qualify lack of storage or permissions for recovery/staging setup before accepting completion. If a transfer produced good data but later storage/cleanup handling fails, the verdict must describe what actually committed, and preservation follows the existing complete-inventory and source-availability contract. Pending.

Current coordinator review confirms the existing AR findings are still relevant: clean_stage checks and removes entries within one loop, and finalize_failure persists RecoveryCleanupIntent before the final result. Preserve the already documented full-inventory, ownership, first-failure and worker-quiescence requirements. UP-RS006/016 and AR01–16 remain open; this topic adds the retry classification, original-error reporting and partial-storage failure variants rather than duplicating existing fixtures. No local test ran. Continue item 6 in [review sequence](REVIEW-SEQUENCE.md).


## Checkpoint 9 · Permission and metadata updates (review sequence item 6)

### UP-RS027 — timestamp changes within the same second

Source: [5b34561cf77962fe1286a5cb20f6bc25f7b6e345](https://github.com/RsyncProject/rsync/commit/5b34561cf77962fe1286a5cb20f6bc25f7b6e345), 31 December 2014. Reviewed rsync.c patch. The earlier time-setting condition could skip an update when the whole-second time matched but the nanoseconds differed. The fix checks the finer precision where supported. Included in pin.

G1/G4, F, K15, N42, IC01–04. Qualify files whose contents are equal but nanosecond mtimes differ, files with equal length/time but different content, and copies to a filesystem with reduced timestamp precision. Verify the accepted metadata profile independently from content comparison. Current copy-v1 requires exact seconds and nanoseconds in staged_matches; coarse-resolution destinations require their own explicit profile before use. Pending.

### UP-RS028 — metadata operations can invalidate previously written attributes

Source: [0e3152febdaf5b14bb4d3597a5fc8256d61ce3f2](https://github.com/RsyncProject/rsync/commit/0e3152febdaf5b14bb4d3597a5fc8256d61ce3f2), 23 December 2013, bug 10163. Reviewed rsync.c patch. Reordering ownership/group changes before extended attribute updates avoids the loss of attributes already set earlier in the sequence. Included in pin. Current copy-v1 explicitly disables owner/group preservation and rejects unsupported source attributes. This is most relevant to future ordinary user metadata and ACL profiles.

G4/G6, D/F/E, K16–18, G03/G05–07/G09. Verify the complete final metadata inventory after all allowed updates, not only immediately after each individual setter. Keep privileged attributes outside the ordinary copy policy; tests can use ordinary user attributes and supported group inheritance. Required metadata failure prevents destructive follow-up. Pending.

### UP-RS029 — metadata equality and partial enumeration need independent validation

Sources: [740551d6576f28b42bc53c3e7e7e150adafa20e4](https://github.com/RsyncProject/rsync/commit/740551d6576f28b42bc53c3e7e7e150adafa20e4) (in pin) and [f921dd8ef39a220ace819812f7f23ca96bc962f3](https://github.com/RsyncProject/rsync/commit/f921dd8ef39a220ace819812f7f23ca96bc962f3), 21 November 2026 (after pin). The first reverts an optimization that suppressed some hardlink xattr requests. Its exact original failure report remains pending. Reviewed the later patch portions for Cygwin partial attribute-list results, BSD metadata representation and stat-xattr change reporting. Cygwin and NetBSD-specific behavior is outside our Linux scope, but reinforces that a returned partial list cannot count as a complete inventory. The later commit description also records expanded large-name-list coverage; full added tests remain pending.

G4, D/F, K12/K17–18, G05–06, N34. Compare independent complete attribute manifests including names and binary values, hardlink groups, absent and empty attribute values, large total name lists and a read/write failure. Verify ordinary Linux xattr enumeration failure is reported rather than treated as an empty list. The current regular-file restriction queries attribute names and rejects all except its explicitly allowed btrfs.compression property; full attribute preservation remains a later feature. Pending.

### UP-RS030 — expected destination group depends on the approved inheritance profile

Current coordinator source observation, related to UP-NEMO005 and UP-RS008. staged_matches independently checks the final mode, uid via regular_supported, size, mtime, hash and gid. It compares gid directly to the destination parent's gid. Ordinary group assignment depends on filesystem and parent inheritance behavior; a parent without setgid need not supply its own group to a new file. The current fixture profile expects matching groups, so this observation does not demonstrate an existing copy-v1 failure. Before expanding supported destination directories, derive the expected group from a qualified filesystem/parent profile and verify the actual stage and published file. Do not infer expected metadata from worker output.

G1/G4, F/E, K16, G05/G09. Add ordinary same-group, inherited-group, differing parent-group and default-ACL directory cases where accessible without elevated privileges. Verify that supported output matches the declared profile, and require explicit refusal where the profile cannot be established. Pending.

Four historical patches inspected (three included in pin, one later patch in relevant portions). Existing UP-RS008, UP-RS009 and UP-RS023 cover required permission failures, read-only directory restoration and link timestamp policy. No local test ran. Continue item 7 in [review sequence](REVIEW-SEQUENCE.md).


## Checkpoint 10 · Directory rename and removal during jobs (review sequence item 7)

### UP-RS031 — delayed deletion queue failure must remain visible

Sources: [62735c689aad009eaeb48372be9a418facf693ff](https://github.com/RsyncProject/rsync/commit/62735c689aad009eaeb48372be9a418facf693ff), 20 December 2026 (after pin), and [bc40a305032db262e72b92c938203fd2bd42e4c9](https://github.com/RsyncProject/rsync/commit/bc40a305032db262e72b92c938203fd2bd42e4c9), 17 January 2009 (included in pin). Reviewed generator changes. The recent patch counts queued entries, distinguishes incomplete queue reads from completion, checks rewind and spill failures, and restricts fallback rescans to cases where deletion has not started and the complete list remains available. The older fix corrects premature deletion statistics before the delayed deletion phase. Current copy-v1 uses no delete or mirror options.

G6/G7 and separately approved mirror work, D/F, D09, F16–17/F21–22, H04, IC10. For a future authorized destructive batch, require a complete durable work inventory and independently verified per-item outcomes. Storage, read and completion failures must report the actual completed subset and preserve untouched items. A retry or recovery must not repeat already completed effects or enlarge the approved selection. Keep deletion counters tied to observed committed outcomes. Pending.

### UP-RS032 — backup preservation includes empty directories, metadata and incomplete-copy refusal

Source: [ebe5e2d01f69fa53a59a133443f992f2ded7adaa](https://github.com/RsyncProject/rsync/commit/ebe5e2d01f69fa53a59a133443f992f2ded7adaa) (after pin). Reviewed commit description and selected backup.c directory preservation, access restoration and copy-related changes. The upstream change covers directories missing from backups, failure to preserve required attributes, incomplete backup copies and restoration of temporary access changes. Full patch/test review remains pending. Current copy-v1 does not enable the backup or delete options.

G5/G6/G7, D/F, K15, D02/D09/D11, M08, C06b. Future replacement, move and Trash recovery must inventory directories themselves as well as descendants. Require independent verification of any retained complete original before releasing the previous version. Include empty directories, read-only modes, unsupported metadata, interrupted backup and failure to restore temporary permissions. A partial backup cannot grant authority for removal. Pending.

### Directory lifecycle in the current coordinator

Source review: Dir holds open directory descriptors and check_root compares the current fixture root, source and destination identities with the retained descriptors. Publication and cleanup continue to require identity revalidation and durable parent synchronization. An ordinary rename of a directory during a job, removal of an empty parent, and a failed nonempty-directory removal are distinct outcomes. Existing F10, C11–12, D09 and M07–09 require explicit outcomes in their owning gate; retain the actual committed inventory and report ambiguity without further removal. The current copy-v1 fixture does not implement directory rename, tree deletion or move. No local tests were run for this review. Continue item 8 in [review sequence](REVIEW-SEQUENCE.md).


## Checkpoint 11 · Filesystem and mount identity (review sequence item 8)

### UP-RS033 — filesystem boundaries and mount boundaries differ

Sources: [0c5f37d9dbd05edc48a135eb809af0a31c8c73e3](https://github.com/RsyncProject/rsync/commit/0c5f37d9dbd05edc48a135eb809af0a31c8c73e3), [ebec5eb689e9b01509b6507d23478548cbc117e8](https://github.com/RsyncProject/rsync/commit/ebec5eb689e9b01509b6507d23478548cbc117e8), and [53ec55a88e932bee3f0a7ee9b95d2671602544b0](https://github.com/RsyncProject/rsync/commit/53ec55a88e932bee3f0a7ee9b95d2671602544b0). All three patches are included in pinned history. Reviewed flist.c changes concerning inclusion of mount-point directories, historical mount recognition logic and multiple explicitly selected filesystems during incremental recursion. The later change resets the filesystem reference for each relevant directory scan. The pinned flist.c uses st_dev comparison for its one-filesystem decision, and pinned rsync.1.md explicitly says a same-device bind mount counts as the same filesystem. An old commit description about bind mounts does not establish current behavior.

G1/G3/G6, D/F, K20, U18, N01–02. Our approved tree contract excludes automatic crossing of nested mounts. A filesystem device comparison alone cannot establish that property. Require distinct per-root mount ownership and a defined visible result for excluded mount contents. Qualify independent selected roots on separate filesystem instances, nested mounts, same-device bind mounts and inaccessible mount points. Verify no unplanned recursive transfer or removal and no false success for incomplete selection. Current worker copies a single regular file and does not use recursive flags. Pending.

### UP-RS034 — distinguish live mount identity from durable volume evidence

Local source and harness review. backend/src/main.rs Identity stores device, inode and mount ID read from the open descriptor's fdinfo. check_root compares retained handles with freshly opened fixture paths. The harness separately obtains filesystem UUID, mount path and device information through mount_info. Its retained-run readback deliberately allows a changed mount ID after a clean remount, provided the recorded volume/path and device/inode checks pass, followed by manifest readback. This is useful read-only evidence for retained fixtures. It does not establish authority for destructive recovery after remount or reboot. Worker identities already include boot ID; the file/directory Identity record itself does not carry a boot ID or volume UUID.

G0/G1/G9, D/F, U08–11/U15/U18, AR16, N01–02. Make the distinction between active-job mount identity, persistent volume evidence and read-only remount comparison explicit in the recovery contract. Qualify same label on different volumes, changed mount IDs for a clean remount, different volume at the former path, disconnected or read-only media, and restart with stale identity evidence. Require independent source/destination inventories on the authorized synthetic storage and preserve ambiguous state. A readback outside the original mounted instance is evidence of readable content, not authorization to resume removal. Device events should invalidate live location bindings and trigger reconciliation; actual sync and inventory determine outcomes. Existing AR16 remains required for G1 and no local drive changes or tests were performed here. Pending.

Three historical patches and pinned source/manual reviewed. Continue item 9 in [review sequence](REVIEW-SEQUENCE.md), then consolidate gate mappings. Broader UDisks2/Solid investigation remains on the upstream queue.


## Checkpoint 12 · Upstream regression tests (review sequence item 9)

The pinned tree at 41bbd895 contains 376 paths under testsuite matching `_test.py` or `.test`. This is a script inventory, including tests for features we do not use, and is not a run count or comprehensive test classification. Reviewed the six additional scripts below in source form. No upstream test script, build, or local qualification run was executed. The current local oracle is `fixtures/copy-v1.json`; `verify_checkpoint` checks journal state and exact expected inventory independently of the worker's exit alone.

| Pinned test source | Upstream assertion and applicability | Local requirement |
|---|---|---|
| [source-change-size-continues](https://github.com/RsyncProject/rsync/blob/41bbd895668767e155b2eb6da64f37afa9cb8724/testsuite/source-change-size-continues_test.py) | Confirmed source-read mutation, exit 23, sender diagnostic, and a later unrelated file completes | G1/G3, UP-RS002/012/018. Preserve the accepted manifest and verify changed-item inventory as well as later committed items. Separate fault adapter loaded from fault actually applied. |
| [readonly-partial-abort-mode-regression](https://github.com/RsyncProject/rsync/blob/41bbd895668767e155b2eb6da64f37afa9cb8724/testsuite/readonly-partial-abort-mode-regression_test.py) | Interrupted update leaves original mode intact; successful control verifies new bytes and mode | G5/G4, UP-RS008/028. Current staging profile excludes in-place and remote transfer; use this as a reference for independent old-file byte and metadata preservation checks. |
| [sparse](https://github.com/RsyncProject/rsync/blob/41bbd895668767e155b2eb6da64f37afa9cb8724/testsuite/sparse_test.py) | Proves source is sparse, compares bytes and allocated blocks after sparse copy, checks bytes only for ordinary copy | G4, K08–09. Require independent logical size, complete digest and allocation checks on a qualified filesystem. Plain copy may be sparsified or compressed by the filesystem. |
| [dir-sgid](https://github.com/RsyncProject/rsync/blob/41bbd895668767e155b2eb6da64f37afa9cb8724/testsuite/dir-sgid_test.py) | Tests setgid parent inheritance with an alternate ordinary group when available, with capability checks and a controlled umask | G4, UP-RS030. Distinguish genuinely discriminating group tests from same-group cases. Verify the Linux-specific approved no-setgid behavior separately. Unsupported group/ACL configurations remain explicit gaps. |
| [hardlinks-emlink-recovery](https://github.com/RsyncProject/rsync/blob/41bbd895668767e155b2eb6da64f37afa9cb8724/testsuite/hardlinks-emlink-recovery_test.py) | Confirms EMLINK fault, expects exit 23, checks all three output bytes and a fallback link relationship | G4/G6, UP-RS010. The approved profile must independently verify the entire selected link topology; byte equality alone cannot meet required relationship preservation. Retain source on an incomplete move. |
| [longdir](https://github.com/RsyncProject/rsync/blob/41bbd895668767e155b2eb6da64f37afa9cb8724/testsuite/longdir_test.py) | Copies two files at three levels of long directory components, skips when fixture creation is unsupported | G3, S08/N30/N32. Qualify component and full-path length, exact raw names, bounded resources and failure without unexpected inventory changes. Include boundary and clean controls. |

### UP-RS035 — distinguish regression assertions from coverage evidence

The inspected upstream tests provide useful practices: explicit capability checks, independent assertions on bytes and metadata, fault markers, clean controls, and skip reporting for unsupported cases. Some upstream success conditions intentionally differ from our contract, especially continuation after a changed source and partial hardlink recovery. Preserve our expected manifest, stage inventory, durable journal, verdict and second-recovery requirements rather than copying an upstream expected exit code into our oracle.

G0/G1 and owning future gates, D/F. Each adopted case needs a recorded upstream test revision, exact applicable local behavior, independently confirmed fault, deterministic expected inventory and terminal state. Unsupported, skipped or untriggered cases cannot count as covered. Extend the existing runner's evidence rules rather than creating a separate weaker test path. Add the six mappings above to future fixture implementation priorities; they refine existing findings and are not six independent new backend defects. Pending.

Continue item 10 in [review sequence](REVIEW-SEQUENCE.md) to consolidate topic and gate mappings. Remaining upstream test scripts and issue histories are outside this bounded batch.

## Checkpoint 13 · Gate mapping (review sequence item 10)

The [coverage index](RSYNC-COVERAGE.md) maps UP-RS001–35, consolidates overlapping current mechanisms and identifies related registered copy-v1 cases and remaining requirements. The ten-topic initial review is checkpointed. Full source and issue review and executable qualification remain open.
