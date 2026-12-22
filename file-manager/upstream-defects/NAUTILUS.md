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
