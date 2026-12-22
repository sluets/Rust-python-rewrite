# GLib / GIO defect review

## Checkpoint 1 · 22 December 2026

- Public mirror: https://github.com/GNOME/glib
- Local partial clone: `raw/glib`, no checkout.
- Retrieved HEAD: `e712095f35f4f4d6398eece956869268b8c7c17c`, 21 December 2026.
- 33,905 commits reachable from HEAD. Initial two searches limited to GIO and selected filesystem/monitor paths, with at most 60 results each. Examined eight selected patches and their included tests where present. No tests executed.
- GIO is planned for desktop associations and Trash. Copy-v1 uses rsync plus our Rust coordinator. GVfs has a separate repository and remains pending. No installed GIO version or patch ancestry has been established in this review, so historical bugs are candidate adapter tests rather than claims about the laptop runtime.

## Findings and proposed regression coverage

### UP-GIO001 — failed write followed by implicit publication on close

Source: [fd3c6a067d843771643bfcc2b581680319ce233a](https://github.com/GNOME/glib/commit/fd3c6a067d843771643bfcc2b581680319ce233a), 15 December 2026.

The synchronous and asynchronous replace-contents helpers reported a write error but closed their output stream normally, which could publish a partially written replacement and destroy the previous contents. The fix uses cancellation when closing after a failed write. The added tests establish a 100,000-byte original, constrain the replacement write using RLIMIT_FSIZE and ignored SIGXFSZ, require a write error, and check the exact old bytes and absence of extra files.

Applicability: D, G0 fault adapter, G1 failure-path review and G5 replacement. Related F01, F05–06, E05–07, AR02 and contract replacement cases. Our earlier libfm/GIO tests also found overwrite failures, recorded in [upstream research](../UPSTREAM-RESEARCH.md#failure-injection-follow-up--21-december-2026). The current coordinator does not use these GIO replacement helpers.

Proposed fixture: impose a child-local file-size limit after establishing the original, to force a partial write and EFBIG. Test that real error separately from ENOSPC, EDQUOT and EIO injection. Check that closing/freeing/aborting the worker or stream cannot trigger publication after write failure, and that old bytes, original binding and unrelated entries are preserved. Test synchronous and callback-driven failure paths if such a GIO adapter is introduced. Confirm fault and inventory independently, including two recoveries. Pending.

### UP-GIO002 — Trash metadata write failure

Source: [95c43129413f7b1a02599507c4799d9e414920d6](https://github.com/GNOME/glib/commit/95c43129413f7b1a02599507c4799d9e414920d6), 29 December 2022.

The prior implementation ignored the return of the Trash information-file write and continued. The fix aborts the operation and removes the information-file residue if that write fails. Missing valid restore metadata can leave a payload without its expected restoration path.

Applicability: D/F, G7, related D01–04, D11–12 and N52.

Proposed fixture: fail metadata creation, partial write, final metadata replacement and metadata sync separately, while original payload is intact. Independently inspect both payload and metadata directories. Require the source to remain recoverable, prevent false successful Trash verdicts, and remove only proven owned metadata residue. Include journal-volume full, occupied metadata names, malformed metadata and interrupted rollback/recovery. A successful GIO return alone is insufficient. Pending.

### UP-GIO003 — cancelling a shared inotify watch

Source: [3457cf66426dc48eee1f61b1b2818d2f4feec01b](https://github.com/GNOME/glib/commit/3457cf66426dc48eee1f61b1b2818d2f4feec01b), 20 September 2026; linked [GLib issue 4055](https://gitlab.gnome.org/GNOME/glib/-/issues/4055).

Multiple path aliases resolving to the same inode can share an inotify watch descriptor. Cancelling the monitor for one alias removed the shared kernel watch and silently stopped events for another active monitor. The fix removes the watch only when its existing subscriber list is empty. The added test opens a real directory and symlink alias, cancels the alias monitor and requires a subsequent creation event on the surviving monitor.

Applicability: A/F/D for stale destructive selection, G9/G10, related R07–09, S06, S19 and X03.

Proposed fixture: monitor two tabs pointing to the same directory via direct and symlink paths, then close one tab. Confirm remaining create/delete/rename notifications and exact listing contents. Also exercise file hardlinks and bind aliases where supported; reverse cancellation order, rapidly reopen aliases, invalidate the watch and test descriptor reuse and reconnect/overflow. Check that closing the last subscriber releases the watch, while stale selections cannot operate on a replacement inode. Pending.

### UP-GIO004 — move fallback follows a symlink

Source: [f17055f5933d3b4e8c14bc4c71aa603ccabb1b35](https://github.com/GNOME/glib/commit/f17055f5933d3b4e8c14bc4c71aa603ccabb1b35), 7 June 2019; linked [GLib issue 986](https://gitlab.gnome.org/GNOME/glib/-/issues/986).

Copy-and-delete fallback for a move could follow a symlink while copying, then remove the link itself. This produced a copy of the target object instead of moving the link. The patch forces no-follow behavior in this fallback.

Applicability: D/E, G4 symlink qualification and G6 cross-mount moves, related K10–11, S04–05, M02, M12 and V02.

Proposed fixture: move relative, absolute, dangling and directory-pointing symbolic links between qualified distinct mounts. Check exact link target bytes, type and metadata policy, and ensure both reachable and unreachable target trees are untouched. Test source-link substitution between validation, copy and removal, and unsupported symlink representation on the destination. Refuse or retain the source if link semantics cannot be preserved. Pending.

### UP-GIO005 — Trash cancellation status on Windows

Source: [373fd1079af311a8723ac448eeeff6703a8df9f8](https://github.com/GNOME/glib/commit/373fd1079af311a8723ac448eeeff6703a8df9f8), 18 November 2025.

The Windows Trash adapter interpreted a user-cancelled native confirmation as a generic failure for one return-code variant. The patch classifies that cancellation explicitly. Windows is outside our Linux product scope. Record as excluded implementation-specific issue, with transferable test idea for G7/G10: distinguish cancellation, denial and failure from desktop/portal adapters, and check actual inventory after each result. No automatic permanent-delete fallback. No local fixture for the Windows API.

### UP-GIO006 — long multibyte Trash names

Source: [d5827e9b42083f3715795720a0e976fbfa8e2256](https://github.com/GNOME/glib/commit/d5827e9b42083f3715795720a0e976fbfa8e2256), 25 August 2026.

Appending temporary or information-file suffixes can exceed name limits even when the original filename is valid. The old truncation could split a UTF-8 sequence. The fix trims at character boundaries under UTF-8 filename encoding and adds ASCII and multibyte boundary tests.

Applicability: D/A, G7, related S07–09, N13–14 and D11–12. Internal Trash name shortening must never lose the lossless original relative path or overwrite a distinct entry.

Proposed fixture: near-limit names with ASCII, multibyte characters, invalid UTF-8 bytes, and two names that produce the same shortened stem. Include repeated Trash collisions and both suffix allocation forms. Require distinct payload/info pairings, valid UTF-8 internal names where appropriate, exact original raw filename recovery and preservation of occupied restore paths. If the adapter cannot safely represent a name, fail without removing its original. Pending.

### UP-GIO007 — Trash mount policy missing from mount metadata

Source: [ab97195a83373801f0ebd93939af74a99982173f](https://github.com/GNOME/glib/commit/ab97195a83373801f0ebd93939af74a99982173f), 3 August 2026.

User-space Trash-related mount options may be present in fstab without appearing in kernel mount information. A fallback that considered fstab only when mount options were null missed policy in some system-internal mount configurations. The fix expands the lookup for those configurations and limits repeated expensive parsing in the enumeration path.

Applicability: D/A, G7/G9 policy capability and G10 enumeration, related D03–04, U11, N50–51. Preserve explicit refusal and user-space mount policy. No host fstab editing.

Proposed fixture: synthetic mount records for allow, deny, missing, stale and conflicting policy, with kernel options present but no corresponding user-space option. Test changed mount identity and policy after discovery. Ensure controls reflect availability and a rejected Trash operation leaves the source untouched. Test large enumeration with policy caching and invalidation on relevant events; actual mount integration needs isolated authorized fixtures. Pending.

### UP-GIO008 — stale errno after retrying an open

Source: [c4413016de6230e83aa4ec778b2b92639895a9b4](https://github.com/GNOME/glib/commit/c4413016de6230e83aa4ec778b2b92639895a9b4), 18 November 2026.

An initial no-follow open could fail with ELOOP, then a retry following the link could fail for permissions. The saved first errno hid the later actual cause. The fix saves errno again and tests replacement through a link to a read-only file.

Applicability: F/E, G1 error mapping and G4/G5 explicit link handling, related G10, F07, P12 and V06. Shell Lab will not automatically escalate privileges.

Proposed fixture: script distinct errors for successive attempts, including ELOOP then EACCES in an explicitly allowed link-following adapter, and ENOSYS followed by an allowed non-destructive capability fallback. Preserve the history of relevant errors and the actual terminal cause. Require unchanged link/target/old destination in refusal cases. Verify no unauthorized retry with weaker containment or privileges. Pending.

## Resume

Next inspect 375b6994c (overwrite-open refactor), 493753425 (error handling), 181992ccb (ability to delete from Trash), 8ece2de96 (metadata ordering), e2fcb77cb (metadata cleanup), 1152d99de (overlayfs Trash), b1ebb7252 and 87e19535f (symlink replacement), and historical fsync fix 6cff88ba1. Continue with GVfs repository and its trash, mount and operation backends before marking this component group reviewed. Check installed version/patch compatibility during future adapter qualification. Review linked issue threads and additional relevant changes rather than treating search results as complete coverage.

Reproduce initial searches:

```sh
git -C file-manager/upstream-defects/raw/glib log HEAD --format='%h %cs %s' --regexp-ignore-case --grep='data loss\|disk full\|ENOSPC\|overwrite\|truncate\|partial file\|copy.*fail\|move.*fail' -n 60 -- gio
git -C file-manager/upstream-defects/raw/glib log HEAD --format='%h %cs %s' --regexp-ignore-case --grep='symlink\|same file\|mount point\|trash\|cancel.*copy\|copy.*cancel' -n 60 -- gio/glocalfile.c gio/gfile.c gio/glocalfileoutputstream.c gio/inotify gio/gfilemonitor.c
```

Eight reviewed source changes, seven applicable proposed fixture families and one excluded platform implementation. No local test results yet.


## Checkpoint 2 · File I/O errors and asynchronous completion

Six additional patches inspected (14 total across GLib/GIO checkpoints), including the predecessor to UP-GIO001 and the added truncation regression changes. Checked the synchronous/asynchronous replacement code at retrieved HEAD e712095f. No local GLib version/patch equivalence or executable test result established. The copy-v1 worker remains rsync.

### UP-GIO009 — asynchronous completion must include close outcome and occur once

Sources: [85b42a39d84f5b4eab3ed9e81fd822c9a8b2f0d4](https://github.com/GNOME/glib/commit/85b42a39d84f5b4eab3ed9e81fd822c9a8b2f0d4), 15 December 2026, and [e908b50371a5052d7a9690b3409ae028d46540b4](https://github.com/GNOME/glib/commit/e908b50371a5052d7a9690b3409ae028d46540b4), 21 January 2013. The first defers asynchronous replacement's write-error callback until closing finishes, storing the original error. Ancestry confirms it precedes UP-GIO001's cancelled-close fix. The older change prevents duplicate completion when asynchronous content loading fails and a subsequent close is scheduled. These are distinct read/write task lifetime issues.

At retrieved HEAD, synchronous replacement returns the output-close result, while replace_contents_close_callback calls the asynchronous close finish function without using its result and returns success when no earlier write error exists. This is a source-level concern for a future adapter because close can be a publication boundary. It is not an observed local failure, and the current coordinator does not call these helpers.

G0/G1/G5/G10, D/F, F06/F20, H02/H08, AR15, UP-GIO001, UP-RS004/025. In a future GIO adapter, confirm separate successful write, failed write, failed final close and cancelled close outcomes. Require exactly one terminal result, preservation of the original failure, no success from an unsuccessful close and independent inventory verification. Include delayed close completion and shutdown of consumer views. Pending.

### UP-GIO010 — descriptor ownership on error paths

Sources: [7a1b581ceb31674f78e725ffc4175e2881e49675](https://github.com/GNOME/glib/commit/7a1b581ceb31674f78e725ffc4175e2881e49675), 23 July 2026, and [2401e1a090dcaac7614a8984cd3e3832a2a476ab](https://github.com/GNOME/glib/commit/2401e1a090dcaac7614a8984cd3e3832a2a476ab), 16 September 2022. One fix closes a temporary-file descriptor when permission setting fails in g_file_set_contents_full; the other clears an already closed descriptor so subsequent cleanup does not close it twice after an unlink error. Both are normal resource ownership failures on unsuccessful file operations.

G0/G1/G5, D/F/A, F07/F18, N30, UP-RS017. Keep explicit descriptor ownership and release once on every exit path. Qualify repeated permission-setting errors, cleanup errors and low descriptor budgets, with independent resource counts and a separate unrelated open file to confirm it remains usable. Current Rust ownership review remains applicable; any native GIO adapter needs its own lifetime qualification. Pending.

### UP-GIO011 — whole-file size conversion can under-read large files

Source: [cf5e371c6787747c0440c341407fe5317ea7136b](https://github.com/GNOME/glib/commit/cf5e371c6787747c0440c341407fe5317ea7136b), 23 November 2023. Reviewed gfileutils.c patch. The regular-file reader assigned filesystem length to gsize without first ensuring the length plus its terminating byte was representable. The fix rejects a length exceeding the addressable buffer size, and uses size-appropriate formatting for diagnostics. This principally affects configurations with narrower size types, but is a useful model for bounded preview and verifier resource policies.

G0/G1/G10, F/A, K04, N34, R13/R15. Verify checked length conversion and allocation arithmetic at configured limits, and refuse or stream large inputs rather than load the whole file without a budget. Check complete byte count and digest for verification; previews may be intentionally bounded but must distinguish a partial view from a full read. Include empty inputs and large logical-size sparse fixtures under authorized storage limits. Pending.

### UP-GIO012 — shorter in-place write must not leave old trailing data

Source: [3f705ffa1230757b910a06a705104d4b0fee2c05](https://github.com/GNOME/glib/commit/3f705ffa1230757b910a06a705104d4b0fee2c05), 22 October 2023. The direct-write branch of g_file_set_contents_full omitted truncation. The fix explicitly truncates before writing, retries EINTR and propagates truncation failure. Reviewed the added regression changes using a longer original string and checking the old value remains intact in the expected failure case. Our data file replacement contract requires independently verified private staging; this historical direct-write policy does not meet that contract by itself.

G1/G5, D/F, F05/F09, P03/P09, RS05. Qualify accepted output length and complete bytes, including zero length, shorter and longer content, and injected truncation/write failure where an approved adapter performs such operations. Existing destination bytes must remain recoverable when replacement fails. Keep direct in-place file replacement outside the current copy-v1 operation. Pending.

### Resume

Review historical synchronization changes 6cff88ba1, 9d0c17b50 and its revert 4829e02c0, Btrfs optimization removal d9e001e2c, and the explicit GFileSetContentsFlags implementation f3cea1c46. Then inspect bounded-copy cancellation 3daf62b37 and file-monitor behavior. Remaining replacement, Trash and metadata candidates from checkpoint 1 remain open. No local test result or dependency change.


## Checkpoint 3 · Synchronization and durability history

Six additional commits inspected (20 across GLib/GIO checkpoints), including one explicit revert and the retrieved HEAD's file/directory synchronization implementation. No local durability experiment or runtime-version equivalence established.

### UP-GIO013 — replacement data synchronization and new-file durability are distinct policy choices

Sources: [6cff88ba18b3bc0d118308f109840cb163dcea03](https://github.com/GNOME/glib/commit/6cff88ba18b3bc0d118308f109840cb163dcea03), 16 March 2009, GNOME bug 575555, and [d20a188b1250ab3cf211d684429127d99378e886](https://github.com/GNOME/glib/commit/d20a188b1250ab3cf211d684429127d99378e886), 11 August 2009. Reviewed the historical introduction of file synchronization before replacement, and the later decision to skip it when the existing file is empty or absent. The retrieved local GIO output-stream replacement path still distinguishes creation of a new file from replacement of an existing file when selecting sync-on-close. These policies reflect utility-specific performance and crash guarantees; the file manager's accepted durable copy contract includes newly created files.

G0/G1/G5/G6, D/F, F06/F14–15, RS05, M02, Z04–05. Independently qualify file flush, file close, publication and parent-directory synchronization, including empty originals, absent destination, zero-byte new files and nonempty replacements in their owning gates. A successful data comparison or utility return must not substitute for the required synchronization evidence. Keep old originals recoverable through the approved commit boundary. Pending.

### UP-GIO014 — filesystem-specific sync shortcuts failed on real configurations

Sources: [9d0c17b50102267a5029b58b1f44efbad82d8f03](https://github.com/GNOME/glib/commit/9d0c17b50102267a5029b58b1f44efbad82d8f03), 4 June 2013; [4829e02c09c9faa5a312bac04bbaaccb82fa7981](https://github.com/GNOME/glib/commit/4829e02c09c9faa5a312bac04bbaaccb82fa7981), 20 June 2013; and [d9e001e2cd3e8e88fbe877f9b529d703e9a816c8](https://github.com/GNOME/glib/commit/d9e001e2cd3e8e88fbe877f9b529d703e9a816c8), 11 January 2022. The 2013 change omitted fsync for ext-family filesystem magic, then was reverted 16 days later following reported failures on ext4 over LVM. The 2022 change removed an older Btrfs shortcut after upstream reported that its assumed overwrite-by-rename guarantee had ceased to apply since Linux 3.17. The commit identifies possible empty application files after crashes. These findings concern the reported historical configuration and the code's removed assumptions, rather than proving a defect in present Linux filesystems.

G0/G1/G4/G5, D/F, F06, Z04–05, N43, filesystem matrix. Do not infer crash durability from filesystem type alone. Preserve explicit file and directory synchronization across supported filesystem/mount/storage profiles. Record exact kernel, filesystem options, storage configuration and worker build in qualification. Demonstrate clean remount readback and separately qualified abrupt-power-loss behavior; one does not establish the other. Performance changes must pass the same integrity oracle. Pending.

### UP-GIO015 — explicit durability flags still require observable synchronization errors

Source: [f3cea1c46407bf66f8caea3f6a7245a21dd20bab](https://github.com/GNOME/glib/commit/f3cea1c46407bf66f8caea3f6a7245a21dd20bab), 26 July 2020. Reviewed the relevant flag implementation and documentation changes. The new API distinguishes consistent replacement, durability, and an option limiting synchronization to existing nonempty files. Combining consistent and durable adds parent-directory fsync after rename; durability alone can use direct writes. At retrieved HEAD e712095f, rename_file calls g_fsync on the parent when enabled, but does not propagate failure to open the parent or failure of that fsync/close before returning true. This is a source-level qualification concern for any adapter relying on that utility as its complete durability contract. The current coordinator has its own journal and checked directory synchronization.

G0/G1/G5/G7, D/F, F06/F16–17, E04–07, N52, UP-GIO009, UP-RS004/025. For an adopted helper, qualify file sync, parent open, directory sync and close error paths independently. Capture actual namespace effect and durable intent before returning the terminal result. If publication occurred but synchronization failed, preserve all surviving objects and report the appropriate unresolved result. Metadata such as Trash information and journal records also need independently qualified ordering and synchronization. Do not infer a durable receipt solely from an API flag or return value. Pending.

### Resume

Continue with 3daf62b3744b7e4e0e6ddba5f92905ce519b5510 (bounded copy_file_range cancellation), asynchronous cancellation and GIO stream state handling, then monitor/overflow/history and Trash adapter behavior. Prioritize actual API contracts and related source tests; linked issues and installed-version qualification remain open.


## Checkpoint 4 · Asynchronous cancellation and bounded copying

Six additional patches inspected (26 across GLib/GIO checkpoints). Reviewed actual bounded-copy, splice completion, task state and cancellation callback changes. No local runtime tests or version qualification.

### UP-GIO016 — large copy calls delay progress and cancellation

Source: [3daf62b3744b7e4e0e6ddba5f92905ce519b5510](https://github.com/GNOME/glib/commit/3daf62b3744b7e4e0e6ddba5f92905ce519b5510), 9 October 2026, GLib issue 4069. GIO previously passed the full remaining byte count to copy_file_range, checking cancellation and reporting progress between calls. The reported FreeBSD behavior allowed one call to copy an entire large file before cancellation could take effect. The patch bounds each call to 8 MiB. This caps the requested bytes, not elapsed time of a blocked syscall. The current copy-v1 worker uses rsync, and no new copy accelerator is proposed.

G0/G1/G4/G10, F/A, K04, H01–02, RS07. Measure cancellation latency during large transfers, slow storage and an unresponsive worker, including actual cooperative stop and forced escalation. Independently verify no surviving controlled writers before cleanup. Future copy accelerators require bounded chunks, short/zero-copy handling and full verification. Preserve the current no-periodic-service-polling approach; worker progress reporting is distinct from service discovery. Pending.

### UP-GIO017 — asynchronous stream completion must wait for both required close callbacks

Source: [c033450f9369a50c91fa957da280c02c050093d6](https://github.com/GNOME/glib/commit/c033450f9369a50c91fa957da280c02c050093d6). The splice implementation previously tested the input/output objects' generic closed flags. The patch records individual close-callback completion, allowing the output close result to be collected before returning. This corroborates UP-GIO009 but covers the two-stream operation rather than replacement contents.

G0/G1/G5/G10, D/F, F06/F20, H02/H08, AR15. Qualify both close completion orders, read failure, write failure, output-close failure and cancellation after data transfer. Return exactly one terminal result based on required completion and verification, while retaining the original failure and any secondary error detail. Do not let a consumer close/reopen or early progress completion determine the operation verdict. Pending if such an adapter is introduced.

### UP-GIO018 — task flags and asynchronous cancellation need a consistent state transition

Sources: [b4fbca70886530268b06397e4aec5657955c97e1](https://github.com/GNOME/glib/commit/b4fbca70886530268b06397e4aec5657955c97e1), and [6f3d57d2ee271017f37ebdceb1e15efa7ce0ac49](https://github.com/GNOME/glib/commit/6f3d57d2ee271017f37ebdceb1e15efa7ce0ac49). The first separates adjacent task state bitfields to avoid concurrent writes sharing storage. The second prevents an already cancelled task from returning synchronously in the cancellation signal handler, instead deferring its completion to the main context. These are library-specific state/lifetime fixes; Rust ownership alone does not establish application-level exactly-once result semantics.

G0/G1/G10, F/A/D, H02/H09, AR15, X05–07. Test cancellation before dispatch, while executing, at completion, and after the terminal receipt; repeated cancellation and duplicate/late completion must be harmless. The coordinator's durable operation state determines whether cancellation can still change the outcome. Ensure callbacks do not recursively dispatch mutation work and all views receive consistent terminal state. Pending.

### UP-GIO019 — cancellation callback cleanup and lock lifetime

Sources: [a2f98c86ffa3b00194585a691e6be18f6a853798](https://github.com/GNOME/glib/commit/a2f98c86ffa3b00194585a691e6be18f6a853798), and [ec2fee555f05c3e24cb11bfe2410f251cc5d3fe1](https://github.com/GNOME/glib/commit/ec2fee555f05c3e24cb11bfe2410f251cc5d3fe1). The patches keep extra references during cancellation signalling so a reference-release notification cannot run while the internal mutex is held, and defer the user-data destroy callback until after unlocking. These are lifetime and reentrancy changes important for any native GIO boundary.

G0/G9/G10, A/F, R13, H02/H09, UP-DOL004/010/015. Qualify cancel/disconnect while a callback, job teardown or observer removal is pending. Keep callback data valid for its documented lifetime, avoid invoking arbitrary application callbacks while holding shared state locks, and bound cancellation/teardown. No stale callback may recreate an obsolete worker or act on a new view. A blocked task must not be silently treated as cancelled. Pending for future GIO integration.

### Resume

Next inspect shared watch/event delivery, inotify queue overflow, move/rename events and monitor shutdown. Remaining candidates include older overwrite-open and Trash metadata fixes from checkpoint 1. The source claims remain unqualified against the installed runtime.


## Checkpoint 5 · Filesystem monitoring and event delivery

Seven additional patches inspected (33 across GLib/GIO checkpoints). Checked current retrieved inotify event handling and local monitor selection code. No installed-runtime equivalence or live watch test established.

### UP-GIO020 — queue overflow is not necessarily visible through the high-level monitor API

Source: [9853842c53a37bb6c83615e6e3744b3c4d22f6c6](https://github.com/GNOME/glib/commit/9853842c53a37bb6c83615e6e3744b3c4d22f6c6), 28 November 2017, GNOME bug 776147. The patch drops inotify overflow events because they did not map cleanly to a GFileMonitor event and could cause assertions. The retrieved HEAD still explicitly discards IN_Q_OVERFLOW in inotify-path.c. This is concrete source evidence that reliance on that high-level event stream alone does not establish observable notification of every lost event. It is not a live reproduction on the laptop.

G0/G9/G10, D/F/A, R07–09, S06, X03, UP-GIO003. The local listing/watch adapter must make event loss observable where supported and invalidate/reconcile its affected snapshots. Consider direct inotify integration for Linux browsing if the higher-level abstraction cannot provide the required overflow signal. Qualify overflow, watcher failure and reconnect, with independent snapshot comparison and active-generation checks. Subscribe before initial enumeration, reconcile buffered changes and avoid authorizing mutations from stale listings. Pending.

### UP-GIO021 — rename events can be incomplete or match either endpoint

Sources: [ac78d14125a39f1677a5a5d77bb8ab4cb5f2d3c9](https://github.com/GNOME/glib/commit/ac78d14125a39f1677a5a5d77bb8ab4cb5f2d3c9), 19 August 2015, and [7ed76a4eca245edbf3149815a06795065164cb1f](https://github.com/GNOME/glib/commit/7ed76a4eca245edbf3149815a06795065164cb1f), 6 July 2015. One fix handles atomic replacement events whose destination matches a watched name even when the old name differs. The other avoids emitting a fully paired MOVED event when the other endpoint is unknown. These are notification semantics, not proof of namespace identity or mutation completion.

G9/G10, D/F/A, R06–09, S01/S06, X03, UP-DOL002. Test ordinary rename inside a directory, move in/out of a watched directory, atomic replacement, missing/unpaired rename information and reordered refresh events. Update affected snapshots and identity bindings; an unpaired move is an observed disappearance or appearance until independently reconciled. Preserve selection only for the intended object; changed names do not authorize operations on new objects. Pending.

### UP-GIO022 — monitor cancellation and source destruction are distinct stages

Sources: [175e02f15c817f1b0b3b0ac93868c70fe685b085](https://github.com/GNOME/glib/commit/175e02f15c817f1b0b3b0ac93868c70fe685b085), 13 February 2025, and [8e9f238667d376d3a7bb0b25814d5ad78d6f38d9](https://github.com/GNOME/glib/commit/8e9f238667d376d3a7bb0b25814d5ad78d6f38d9), 31 May 2022. The former separates cancelling from cancelled state so the backend cancellation method finishes before the final state is exposed, while suppressing new events during cancellation. The latter prevents queueing further events after the source is destroyed; its commit describes a potential unbounded queue if a source was detached separately. These refine shared watch ownership and callback lifetime already covered by UP-GIO003/019.

G9/G10, A/F, R07–09, X03/X05, UP-DOL004/010/015. Test rapid watch creation, cancellation, last-subscriber removal, source destruction while events remain queued, and reattach/reopen with a new generation. Require bounded event queues, no stale result delivery to a new view and no loss of monitoring for still-active subscribers. Cancellation completion and observed handle disposal need their own evidence. Pending.

### UP-GIO023 — empty dispatch queues must preserve correct idle behavior

Source: [1f972f6e4e952b12b0de2f851840366379f6cbff](https://github.com/GNOME/glib/commit/1f972f6e4e952b12b0de2f851840366379f6cbff), 16 December 2025. The dispatch calculation converted a signed negative idle sentinel into a large unsigned value. The author explains that the historical result happened to be correct because of the subsequent minimum calculation; the patch represents signed values correctly and handles the no-event case explicitly. This is a code clarity and scheduling robustness lesson, not a demonstrated busy-loop defect.

G0/G10, A/F, R07/R12, X09. Qualify idle/no-work dispatch, timer deadlines, event bursts, cancellation and arrival of new events after idle. Keep scheduler time arithmetic checked and signedness/optional deadlines explicit. Verify an idle application consumes bounded CPU and no event-triggered refresh is starved. No periodic directory/service polling is introduced. Pending.

### UP-GIO024 — monitor API selection can introduce polling for remote files

Source: [3edc50498f6e51376789b7a062a1f9efcf40f554](https://github.com/GNOME/glib/commit/3edc50498f6e51376789b7a062a1f9efcf40f554). The historical patch adjusts monitor selection to permit polling fallback for remote files rather than use a local watcher that may miss remote changes; the retrieved local-monitor code still contains the relevant conditional, now using its NFS-home detection helper. This does not mean every GIO monitor polls. It means runtime backend choice and event coverage must be checked for the location and API in use.

G9/G10, F/A, R12, U16–17, UP-KIO018. Preserve the project's event-driven service policy. Determine whether a chosen monitor can deliver supported change/invalidation events without periodic probing. Where reliable remote events are unavailable, expose unavailable/stale state and explicit refresh rather than silently promising live updates. Separate direct Linux local watches from any later network-provider feature. Pending.

### Resume

Continue with Trash and local filesystem metadata/error handling from checkpoint 1, then consolidate GIO before deeper GVfs review. Remaining monitor candidates include shared hardlink watch accounting, monitor destruction/deadlock fixes, root path representation, and relevant testfilemonitor.c regressions. No full monitor-history review or local test execution is implied.


## Checkpoint 6 · Trash lifecycle and local filesystem errors

Six additional patches inspected (39 across checkpoints), including changes to Trash implementation, overwrite handling and upstream test expectations. All proposed local regressions remain pending.

### UP-GIO025 — Trash admission must consider later removal

Source: [181992ccb5d7f321d1b67877ec0ed8f6f4649279](https://github.com/GNOME/glib/commit/181992ccb5d7f321d1b67877ec0ed8f6f4649279), GLib issue 1665. The patch checks descendants of a user-owned directory before moving it to Trash, rejecting a nonempty directory owned by another user and propagating enumeration errors. The implementation depends on assumptions about what the later Trash daemon can remove. A successful preflight does not guarantee future permissions or availability.

G7, D/F, D02/D04/D09/D13–14, G02/G08–09. Qualify mixed ownership and permissions, incomplete enumeration, cancellation during preflight and permission changes after admission. Use controlled fixtures and synthetic permission failures where the ownership profile is unavailable. Preserve the source on failed admission and verify payload and metadata inventory. After admission, Empty Trash must record actual per-item failures and retain recoverable entries. No implicit privilege changes or permanent-delete fallback. Pending.

### UP-GIO026 — restore information and Trash payload have separate publication boundaries

Sources: [8ece2de964c01b3428f16766f199b58f0bc67212](https://github.com/GNOME/glib/commit/8ece2de964c01b3428f16766f199b58f0bc67212), GNOME bug 749314, and [e2fcb77cb04b4b86768d56d8fccfb36f1a5d9451](https://github.com/GNOME/glib/commit/e2fcb77cb04b4b86768d56d8fccfb36f1a5d9451), bug 687202. Earlier GIO moved the payload before filling its information file, so faster filesystem notification could expose a trashed item without its original location. The patch writes the restore information first. An older patch removes metadata residue after unsuccessful rename. These changes complement UP-GIO002, which addresses the unchecked metadata-write result. Ordering alone does not establish durable completion or safe rollback.

G7/G10, D/F, D01–04/D11–12, N52, Z01/Z14, UP-GIO002. Require complete checked restore information before publishing the payload. Exercise an observer arriving at each boundary: reserved metadata name, completed metadata, payload move, synchronization and final receipt. Inject failed rename and interruption between metadata and payload publication. Inspect source, payload, restore record and journal independently, then repeat recovery. An information-only residue must never appear as a successfully trashed item. Remove residue only with established ownership; mismatched or missing records require explicit recovery. Pending.

### UP-GIO027 — Trash routing depends on the containing mount

Source: [1152d99dedd8f5105c81745d8a91fa660de736c9](https://github.com/GNOME/glib/commit/1152d99dedd8f5105c81745d8a91fa660de736c9), GLib issue 1027. On overlayfs the file device ID can refer to a backing filesystem while the containing directory reports the overlay device. The fix uses parent-directory device information for non-directory Trash routing. The upstream test was also adjusted to compare the parent device with the home directory and skip when its required distinct-device precondition was absent.

G0/G7/G9, D/F, D03–04, U11/U18, N01–02/N50. Qualify Trash location on supported filesystem profiles using the actual containing mount, including distinct mount points sharing a device number. Exercise overlay lower/upper objects if qualified, and parent directory resolution and changed mount identity. Validate the fixture topology independently; an unavailable profile remains open. A failed rename or unavailable same-mount Trash must leave the source intact. Pending.

### UP-GIO028 — failed staging creation must terminate explicit replacement

Sources: [375b6994c7dddbd7e2221c6ea88cd65475236d7f](https://github.com/GNOME/glib/commit/375b6994c7dddbd7e2221c6ea88cd65475236d7f) and [493753425734e16eefba0cd53b1e6d5a26db5bc0](https://github.com/GNOME/glib/commit/493753425734e16eefba0cd53b1e6d5a26db5bc0). The earlier change corrects invalid-descriptor handling in a failed replacement and adds read-only-directory tests. The later change removes an unsuitable fallback for explicit replacement after temporary-file creation failure and propagates the original creation error. Its test expects permission denial and preservation of the existing symlink. Shell Lab already requires a separately qualified staging and replacement protocol.

G0/G1/G5, D/F, F18/F19, P03/P12, C06b, UP-GIO008/010. Extend staging-creation failure qualification to permission, read-only mount and resource errors. For future replacement, verify that the occupied destination and referenced data remain intact under staging failure, with backup requested and without. Preserve the actual failing operation and error; verify successful handle ownership before file operations. No fallback to an unqualified mutation path. Pending.

### Resume

Consolidate the 28 GLib/GIO findings into a mechanism-to-gate coverage index, reconcile overlapping G0/G1 requirements with the rsync and KDE indexes, then begin deeper GVfs review. The remaining broader GIO history, including symlink replacement candidates b1ebb7252 and 87e19535f, stays open. No live Trash or replacement tests have been performed in this batch.

## Checkpoint 7 · coverage consolidation

All 28 finding IDs from the six patch-review checkpoints are mapped in [GIO-COVERAGE.md](GIO-COVERAGE.md), including the Windows-specific exclusion and shared rsync/KDE mechanisms. This is an index of the previously recorded research, with no new GIO patch or test execution. Broader history and installed-runtime qualification remain open. Deeper GVfs review resumes next.
