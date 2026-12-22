# GNOME Nautilus defect review

## Checkpoint 1 · 22 December 2026

- Public mirror: https://github.com/GNOME/nautilus
- Local partial clone: `raw/nautilus`, no checkout.
- Retrieved HEAD: `46ddf262b21c963629d6f38396cac26a512cd4bd`, 21 December 2026.
- 27,804 commits reachable from HEAD. Two initial searches scoped to file operations and undo source, capped at 65 entries each. Ten selected commit patches examined, including a fix and its revert. Linked issue discussions remain pending. No upstream or local tests executed.
- Reference project only. Compare operation-level behavior and test requirements with our own coordinator contract.

## Findings and proposed regression coverage

### UP-NAU001 — moving onto source or its ancestor

Source: [40fc03110623ccd622140d58529a0eb13b87b17c](https://github.com/GNOME/nautilus/commit/40fc03110623ccd622140d58529a0eb13b87b17c), 26 December 2021.

An earlier self-move guard covered the fallback implementation but omitted the direct move path. A move-to-current-location could show replacement or merge decisions even when inappropriate. The fix applies the guard to move preparation as well.

Applicability: D/A, G1 preflight and G6 move, related M04–05, S13–14 and N03. The local contract already refuses same-file and descendant operations.

Proposed variant: exercise the same-object and ancestor/descendant cases through every enabled entry point, including explicit move destination, clipboard, drag/drop and rename-to-copy fallback. Include hardlink and bind/symlink alias variants as qualified. Reject before prompting for destructive replacement or creating stage. Test both direct and forced EXDEV paths. Pending.

### UP-NAU002 — cancellation cleanup fix and subsequent revert

Sources: [e4bc182d4b4d8cfd7e7155c029d8bf5ffb8bca88](https://github.com/GNOME/nautilus/commit/e4bc182d4b4d8cfd7e7155c029d8bf5ffb8bca88), 11 August 2023, and [545e0d3e72ca346eb4ecc5c7846d31259d15e223](https://github.com/GNOME/nautilus/commit/545e0d3e72ca346eb4ecc5c7846d31259d15e223), 1 September 2023. Linked [issue 1063](https://gitlab.gnome.org/GNOME/nautilus/-/issues/1063) and [MR discussion](https://gitlab.gnome.org/GNOME/nautilus/-/merge_requests/1106#note_1831385).

The first change deleted the final destination name when a copy (excluding move) returned cancellation. The second reverted exactly that change. The patch pair establishes a historical attempt and reversal; the linked discussion is needed to establish the specific reported regression motivating the revert. Path-based deletion after cancellation can threaten pre-existing or externally substituted data under our preservation contract.

Applicability: D, G1/G5, related AR01–02, AR09–14 and UP-KIO007.

Proposed variant: cancel before worker destination creation, during partial writing, after verified staging, after publication and after durable commit. Include an existing destination, another process installing a destination during cancellation, and the source disappearing. Require correct stage ownership checks, original and third-party file preservation, unique surviving complete version retention and historical committed receipt. No final-name deletion on the basis of cancellation alone. Pending; deduplicate into AR cases where exact timing and inventory match.

### UP-NAU003 — emptying volume Trash follows untrusted directory links

Source: [0aa4ddabb73287612c3effa3b84955e0afca2e14](https://github.com/GNOME/nautilus/commit/0aa4ddabb73287612c3effa3b84955e0afca2e14), 29 October 2026.

Emptying Trash during unmount could traverse a symlink in a Trash path and remove the target's contents. The patch walks directory descriptors with O_NOFOLLOW, uses unlinkat and compares device numbers to restrict traversal. Its protection is relevant but device numbers alone do not distinguish all bind mount boundaries. The root path binding, renamed directories and per-entry mutation errors need their own review under our contract.

Applicability: D/E, G7/G9, related D13–15, N03, N50–51, U18 and V02.

Proposed fixture: create synthetic shared and private Trash roots with symlinks at every directory level, including files/info and nested children, pointing to guarded sibling trees. Swap a directory during traversal and test nested/bind mounts of the same filesystem as well as distinct devices. Require exact preservation of external trees and unfamiliar entries, validate mount identity and authorization, and report errors or partial completion explicitly. Exercise both explicit Empty Trash and any future unmount-associated Trash action with the same containment checks. Pending.

### UP-NAU004 — extraction callback returns outputs on failed job

Source: [b3b628d69015ea2dc437de194db76ee0087ddcf1](https://github.com/GNOME/nautilus/commit/b3b628d69015ea2dc437de194db76ee0087ddcf1), 8 March 2026.

The extraction completion callback previously returned its output list even when cancelled or failed. The fix returns a null list on unsuccessful completion. An output list alone is an ambiguous success signal.

Applicability: D/F, G8 extraction and G10 callback contracts, related A10–14, H02, H04.

Proposed fixture: extract several entries, inject failure or cancellation before later entries finish, and observe the actual completion response and independent inventory. Report any surviving committed outputs and pending residue individually, but never authorize extract-and-delete unless all requested extraction work is verified and durable. Test failure after the last write but before sync and journal completion, loss of callback and recovery twice. Keep the archive on unsuccessful or ambiguous results. Pending.

### UP-NAU005 — chosen destination lost when move falls back to copy/delete

Source: [16f92d9db84d95cd1159cdee9491257cf81b55e8](https://github.com/GNOME/nautilus/commit/16f92d9db84d95cd1159cdee9491257cf81b55e8), 15 May 2026.

A native move conflict could be resolved with a new name, then the cross-filesystem fallback recomputed the destination and prompted again. The patch retains the precomputed destination across fallback. Our later fallback must also preserve authorization scope, revalidate identity and handle a late collision without assuming prior permission applies.

Applicability: D/A, G2/G6, related P02, P08, M03, IC08 and AR15.

Proposed fixture: occupied target, user selects a second distinct name, native move returns EXDEV, copy/delete fallback uses the chosen name. Late rival occupies the chosen name before publication. Apply atomic no-replace and a valid new decision or retry as appropriate, with both existing entries preserved. Test lost response/recovery and verify one committed output under the actual chosen name and source retention until verified durable success. Pending.

### UP-NAU006 — FAT individual file-size boundary

Source: [23ef5c681d45976029d673c159bbd0c16cfefd24](https://github.com/GNOME/nautilus/commit/23ef5c681d45976029d673c159bbd0c16cfefd24), 29 October 2023; linked [issue 1899](https://gitlab.gnome.org/GNOME/nautilus/-/issues/1899).

Previously a file exceeding FAT's maximum size could transfer until the limit and fail, despite sufficient volume space. The patch tracks the largest source file and warns in advance when it exceeds UINT32_MAX, while offering a force option. Shell Lab should refuse a known unrepresentable individual item under its capability policy.

Applicability: D/F/A, G1 large-file handling and G4 filesystem profiles, related K04, K08–09, N33, N42 and filesystem matrix.

Proposed fixture: files of size 4,294,967,294; 4,294,967,295; and 4,294,967,296 bytes on qualified source/destination pairs using an authorized virtual image or test drive. Include sparse apparent size and a mixed tree whose aggregate exceeds 4 GiB while individual items fit. Reject an unrepresentable item before mutation; preserve old destination and source even when free space is plentiful. Qualify actual maximum-size behavior and bounded streaming. Use a synthetic preflight size oracle before real large-volume runs. Pending.

### UP-NAU007 — unknown capacity misreported as zero

Source: [4c9aaf9a1ef6773ba90cf7d5eb6ac6483e65898a](https://github.com/GNOME/nautilus/commit/4c9aaf9a1ef6773ba90cf7d5eb6ac6483e65898a), 14 December 2026; linked [work item 4207](https://gitlab.gnome.org/GNOME/nautilus/-/work_items/4207).

An absent free-space attribute from certain backends was interpreted as zero during extraction checks. The fix distinguishes a missing attribute and skips that capacity comparison. Our approved workloads need explicit space and resource budgets even when estimates are uncertain.

Applicability: F/A, G0 capability adapter, G1 resource handling, G8 archive limits; related N33, F01–03 and A06, A10. Remote mutation still deferred.

Proposed fixture: capacity probe reports unknown, actual zero, insufficient, sufficient or stale capacity, including missing filesystem information and concurrent allocation. Distinguish unknown from full in diagnostics. If mandatory reservations cannot be established, refuse under the configured policy; otherwise enforce actual bounded writes and handle ENOSPC safely. For archives, independently limit expanded bytes and entry count even when compressed size and available space are known. Pending.

### UP-NAU008 — recursively deleting directory to resolve file conflict

Source: [1349a35c54dabe8db63af99898962b65e6566c10](https://github.com/GNOME/nautilus/commit/1349a35c54dabe8db63af99898962b65e6566c10), 28 August 2017; linked [GNOME Bugzilla 773671](https://bugzilla.gnome.org/show_bug.cgi?id=773671).

The earlier copy operation could recursively delete an existing directory when attempting to place a file at that name. The patch removes this recursive-deletion fallback and relies on the filesystem backend to reject incompatible types. An ordinary file-replacement approval must not authorize deleting a whole tree.

Applicability: D, G2/G3/G5, related P07, D09, IC08 and C06b.

Proposed fixture: regular source vs nonempty destination directory, empty directory, directory symlink, and changed destination type after approval. Include Replace All previously chosen for regular files. Require that incompatible types receive explicit conflict/refusal, no subtree deletion or link traversal, and exact preserved inventory. Repeat via native move and forced fallback when qualified. Pending.

### UP-NAU009 — cancellation accidentally selects apply-to-all

Source: [6434e7c4c0afd2e5c28ec8469a874b7eae8af52b](https://github.com/GNOME/nautilus/commit/6434e7c4c0afd2e5c28ec8469a874b7eae8af52b), 18 July 2016.

An OR instead of AND made the response filter always true for two distinct excluded response codes. Cancellation therefore populated the apply-to-all field even though the cancellation path made it harmless in the observed implementation.

Applicability: F/D if later state is reused, G2 and G10, related P04–05, H03, IC13. Treat as a conflict decision state-machine test.

Proposed fixture: enumerate every supported response including cancel, window close, malformed or stale reply, timeout and no response. Confirm cancellation clears or leaves inactive all destructive policy choices, and that apply-to-all survives only an explicit compatible decision in the same job/scope. Test replay, response duplication and interleaved prompts. Pending.

## Resume

Next candidates include 028664793 (unique-name counter), ba4e3e10f (long filenames), fd7ce3d1f (permissions from read-only mounts), bf4ce1704 (file descriptor release for unmount), d09b34cde (extraction cleanup), 513a7f6cd (archive error classification), 6f363f005 (compression cancellation) and 7626fd568 (Trash failure without error object). Inspect linked issue discussions, particularly the cancellation cleanup revert, and regression tests before deeper fixture implementation. Additional review of directory view, selection and clipboard code remains open.

Reproduce initial searches:

```sh
git -C file-manager/upstream-defects/raw/nautilus log HEAD --format='%h %cs %s' --regexp-ignore-case --grep='data loss\|disk full\|ENOSPC\|overwrite\|truncate\|partial file\|copy.*fail\|move.*fail\|conflict' -n 65 -- src/nautilus-file-operations.c src/nautilus-file-undo-operations.c
git -C file-manager/upstream-defects/raw/nautilus log HEAD --format='%h %cs %s' --regexp-ignore-case --grep='cancel\|symlink\|trash\|extract\|mount' -n 65 -- src/nautilus-file-operations.c
```

Ten reviewed patches grouped into nine proposed fixture families. Local applicability and exact coverage against executable fixtures remain pending.

## Checkpoint 2 · File-operation follow-ups and independent audit

All ten named handoff/audit commits were verified as ancestors of recorded HEAD `46ddf262b21c963629d6f38396cac26a512cd4bd` and inspected, including the filename helper's added displayless tests. The home raw clone was restored with the recorded 27,804 reachable commits. Twenty selected patches reviewed across the two checkpoints; no local or upstream executable tests.

### UP-NAU010 — candidate-name retry and filename length accounting

Sources: [02866479395e0c2179f759c0f63cf9d9e960fe92](https://github.com/GNOME/nautilus/commit/02866479395e0c2179f759c0f63cf9d9e960fe92), 31 January 2024; [ba4e3e10fef45ef08a55c67e42ccadd6bef08f61](https://github.com/GNOME/nautilus/commit/ba4e3e10fef45ef08a55c67e42ccadd6bef08f61), 31 October 2023. The retry path failed to advance its name counter, so a conflict could loop indefinitely. The filename utility change trims only the base while retaining the generated suffix and extension. Its tests compare the complete resulting name with a length budget. These are different aspects of the same candidate-generation policy; preserve raw-byte names and avoid ambiguous transformations.

G2/G3, D/F/A, P02/P08, N13–14, S07–09, UP-GIO006, UP-KIO005/008. Qualify multiple occupied candidates, finite retry limit, cancellation, maximum byte length, suffix/extension retention and multibyte or unrepresentable names. Atomically claim each new name, preserve rivals and report the actual committed name. Pending.

### UP-NAU011 — source read-only status incorrectly changes copied permissions

Source: [fd7ce3d1f7c5fbe7aea5d6a4d634989dc06d395a](https://github.com/GNOME/nautilus/commit/fd7ce3d1f7c5fbe7aea5d6a4d634989dc06d395a), 30 March 2024, linked GNOME issue 2873. The old copy logic applied destination default permissions whenever the source filesystem was read-only. The patch limits this workaround to ISO filesystem type and notes that even this is approximate because POSIX extensions cannot be determined there. Read-only mount status alone says nothing about individual file metadata; the first-source filesystem policy also needs per-item qualification for mixed selections.

G1/G4, D/E/F, K15–16, G03–09, UP-RS008/028/030, UP-NEMO005. Exercise ordinary 0600/0644 source on read-only and writable mounts, destination group inheritance, mixed source profiles, missing capability information and deliberate normalization decisions. Verify mode/owner/group independently; unsupported metadata must be refused or disclosed under an approved policy. Optical/ISO conversion remains deferred. Pending.

### UP-NAU012 — idle directory enumerators can block user-requested unmount

Source: [bf4ce1704eba35b510e05152c33b0717e8ae6be4](https://github.com/GNOME/nautilus/commit/bf4ce1704eba35b510e05152c33b0717e8ae6be4), 4 December 2023, linked issue 3203. Directory tabs retained enumerators with open descriptors. The patch releases cached enumerators within the requested mount before calling unmount. The underlying mount operation still determines success, and path-prefix membership is not sufficient to establish all mount boundaries in our design.

G9/G10, A/F/D, U05–11/U18, R12–15, UP-GVFS004/011. Create multiple views and cached directory handles on the requested filesystem and an unrelated one. Release authorized idle handles, preserve active mutation ownership, confirm busy unmount or success from actual state, and invalidate affected views without closing unrelated handles. Test nested mount and changed identity. Pending.

### UP-NAU013 — archive cleanup and error classification must be independently checked

Sources: [d09b34cde210c4f817d2442cc9378b1ddf73aee9](https://github.com/GNOME/nautilus/commit/d09b34cde210c4f817d2442cc9378b1ddf73aee9), 25 October 2021, linked issue 1954; [513a7f6cd7fcf01a313f326c7dfb92897778638c](https://github.com/GNOME/nautilus/commit/513a7f6cd7fcf01a313f326c7dfb92897778638c), 14 December 2026, related work item 4207. The first patch tracks whether the current archive's output location was decided before discarding failed extraction output. The second removes an obsolete interpretation of unsupported I/O as encrypted content; the old early return also bypassed failure bookkeeping and cleanup. A decided destination is not itself proof of ownership, and a generic error must not authorize a different operation.

G8/G10, D/F/A, A06/A10–14, AR02/09–10 preservation principle, UP-NAU004. Exercise failure before/after stage ownership, wrong password, unsupported entry/profile, cancellation, write/sync error, multiple archives with previous committed outputs and externally introduced objects. Keep the archive and earlier committed outputs. Never remove an ambiguous or foreign tree; report exact failed item and actual remaining inventory. Pending.

### UP-NAU014 — an existing output archive does not prove successful compression

Source: [6f363f005c21ce92bbce9b0af67392cd9c039e5c](https://github.com/GNOME/nautilus/commit/6f363f005c21ce92bbce9b0af67392cd9c039e5c), 8 March 2026. Compression previously accepted output existence and absence of a recorded error as success, even if the job had been cancelled. The patch additionally checks actual source work and cancellation when delivering the result. Existence alone cannot establish archive validity or durability.

G8/G10, D/F, A10–14, F20, H02/H04, UP-NAU004, UP-GIO009. Verify cancelled, empty-selection, incomplete-output, closed-but-invalid and successful archive creation with independent archive inventory/hash and checked durability. Do not permit removal of inputs on incomplete or unverified output. Pending.

### UP-NAU015 — failure without a usable error object

Source: [7626fd5685ccbc82d83136aeea6a0e3cc6d637a2](https://github.com/GNOME/nautilus/commit/7626fd5685ccbc82d83136aeea6a0e3cc6d637a2), 25 January 2026, linked issue 4100. The patch changes how the Trash failure is classified to use the error helper. Inspection of the retrieved HEAD still shows a subsequent branch using the error message; the missing-error case needs independent qualification rather than assuming the commit subject establishes completeness. No live failure reproduced.

G0/G7/G10, F/A/D, F07/F20, D04/D09, UP-GVFS015. Inject failure with a missing, malformed or contradictory error field and a normal error control. Produce a bounded truthful failure with original payload retained and no automatic permanent-delete fallback. Confirm no panic, leaked job or false success. Pending.

### UP-NAU016 — non-window operations need an independent job lifetime

Source: [e613a10b8860f762bac8e88fb7b21fcff987742a](https://github.com/GNOME/nautilus/commit/e613a10b8860f762bac8e88fb7b21fcff987742a), 7 August 2018. Operations invoked through D-Bus could outlive the application inactivity timeout and be interrupted without a resident window. The patch adds application holds in selected operations and releases them in completion callbacks; the historical Empty Trash handler explicitly remained unfinished. The shared principle is independent job supervision, regardless of launch entry point or view lifetime.

G1/G10, D/F/A, H02/H09, X05–07, AR15, UP-GVFS016. Run an accepted job without a window, close the last view, lose client and progress consumer separately, then request controlled shutdown. Verify worker ownership and persistent recovery, one terminal result and bounded release after completion. No destructive operation depends on a UI callback to keep its state alive. Pending.

### UP-NAU017 — fallback must carry each item's actual overwrite authorization

Source: [62a4f09390781afd66715eca568f045dcb840801](https://github.com/GNOME/nautilus/commit/62a4f09390781afd66715eca568f045dcb840801), 28 March 2008. The move preparation path collected fallback files without recording the individual overwrite decision, then invoked copying with blanket overwrite authority. The fix records each item's own decision with its fallback descriptor. Compare UP-NAU005, KIO's conflict scope and Thunar's fallback cases; this is distinct from retaining the newly selected output name.

G2/G3/G5/G6, D/F, P03–09, M03/M08–09, IC08/13, UP-NAU005/009, UP-THU003/005. Mixed batch with a confirmed replacement, skipped item, Keep Both and an initially absent name; force only allowed move fallback, then introduce late destination changes. Require per-item authorization and preserved third-party data, no source removal before independently verified durable target. Pending.

## Checkpoint 3 · Follow-up fixes and application selection/device lifecycle

Seven additional patches inspected (27 total). Two are corroborating follow-ups: [a9151a1e810e8f604befadc8f7513bc8badc36e7](https://github.com/GNOME/nautilus/commit/a9151a1e810e8f604befadc8f7513bc8badc36e7) corrects filename allocation/termination after the shortening helper (UP-NAU010); [2c68cc2fe9d3721b6afa7529161a903fe4db88b3](https://github.com/GNOME/nautilus/commit/2c68cc2fe9d3721b6afa7529161a903fe4db88b3) records compression errors and suppresses failed output references, with a displayless test adjustment (UP-NAU014). Include checked length arithmetic and native string termination when adopting any foreign API. No execution of these tests.

### UP-NAU018 — device menu capability intersection and identity

Source: [e4c18676f61293a8708785121e16420a8056e0ac](https://github.com/GNOME/nautilus/commit/e4c18676f61293a8708785121e16420a8056e0ac), 17 December 2026. The change derives device action availability from file and drive capabilities, intersects multi-selection capabilities, and has displayless tests for mountable objects without a current mount and distinct removal actions. UI action availability is a precondition snapshot that must be refreshed and checked at dispatch.

G9/G10, F/D, U01/U05–11/U15–18, UP-GVFS001/004/011. Test single and multiple selections with different mount/eject/stop capabilities, unavailable drive object, permission change, stale binding and service loss. Keep unsupported actions unavailable and verify actual operation outcome; do not implement periodic media polling or unapproved device operations. Pending.

### UP-NAU019 — superseded asynchronous clipboard reads

Source: [8ac3ffed46510306aac99b697591ca18914b51dc](https://github.com/GNOME/nautilus/commit/8ac3ffed46510306aac99b697591ca18914b51dc), 27 October 2026. The view previously reused the same clipboard cancellable for action-state reads; the patch cancels old action reads and assigns a fresh cancellable, including view disposal cleanup.

G10, D/F/A, B01–10, S17–18, X05–07, UP-DOL001/006, UP-GIO019. Test rapid clipboard ownership/offer changes, stale cut versus new copy, old callback after newer completion, view disposal and malformed/unavailable offer. Reject outdated generations at dispatch and revalidate clipboard/file identities. Pending.

### UP-NAU020 — delayed operation results and model reordering can replace newer selection

Sources: [8abde5d68015eac9a8682d3526b9d96583330cd7](https://github.com/GNOME/nautilus/commit/8abde5d68015eac9a8682d3526b9d96583330cd7) and [37ba2c3f96e7a1d8477ef879b49fc258a8ed5069](https://github.com/GNOME/nautilus/commit/37ba2c3f96e7a1d8477ef879b49fc258a8ed5069), 21 June 2026, linked issue 3399. The first distinguishes selection made at operation start from later intentional user selection, so completion cannot override it. The second prevents index changes from model insertion/removal from being classified as user actions. These refine asynchronous view reconciliation rather than the durable operation outcome.

G3/G10, D/F/A, S01/S06/S19, R06–09, H04/H06, UP-DOL002/003/018. Test delayed completion during navigation, manual selection after operation start, resorting/insertion/removal, same-name replacement and multiple panes. Bind selection to stable identity/generation, preserve newer user intent, and reveal only actual verified outputs under the appropriate view policy. Pending.

### UP-NAU021 — batch dialog selection ownership is explicit

Source: [8a6d3701bc993ded14cb8d24a0d00026423db9ab](https://github.com/GNOME/nautilus/commit/8a6d3701bc993ded14cb8d24a0d00026423db9ab), 5 June 2025. The dialog constructor changes from making its own list copy to accepting ownership of the selected list; the caller transfers ownership explicitly. This is an ownership/API refinement, not evidence of a prior data-loss bug. For future batch rename, accepted selection must be immutable or explicitly updated under the conflict contract.

G3/G6/G10 conditional, F/A/D, S01/S13/S19, H03/H04, UP-KIO010. Test opening a batch dialog, changing selection/navigation, discarding view, external name/identity changes and cancelling before dispatch. Keep selection and request lifetimes separate, validate actual identities at acceptance and mutation, and avoid unqualified bulk rename. Pending if feature adopted.

### Resume

Twenty-one finding IDs recorded, with 12 new findings from 17 additional patches. All named initial Nautilus handoff and independent audit candidates are inspected, including relevant follow-ups to filename and archive result changes. Continue additional history and linked issues when the corresponding gates are approached; the cancellation cleanup revert discussion remains open. Compare shared conflict, cancellation and Trash mechanisms against Thunar next. No local test result or gate closure.
