# GVfs defect review

## Checkpoint 1 · 22 December 2026

- Public source mirror: https://github.com/GNOME/gvfs
- Local partial clone: `raw/gvfs`, no checkout.
- Retrieved HEAD: `7d620adb12409c0d5bda9557b5b3f51985206c17`, 22 December 2026.
- 6,834 commits reachable from HEAD. Two bounded commit-message searches (55 and 65 maximum results), six selected patches examined. Issues referenced below are linked by upstream commits; their full discussion has yet to be reviewed. No upstream or local executable tests ran.
- GVfs may implement some GIO desktop operations, including the virtual Trash view. It is a reference for device integration; the planned direct device interface is UDisks2. Remote mutation and MTP remain deferred. Actual installed dependency version/patch ancestry awaits adapter qualification.

## Findings and proposed regression coverage

### UP-GVFS001 — unregistering one mount removes sibling mounts

Source: [bfe0698d4a391e9d87ace934dbba1a5954f9aca1](https://github.com/GNOME/gvfs/commit/bfe0698d4a391e9d87ace934dbba1a5954f9aca1), 31 July 2026.

A mount-unregistration request was handled as if the whole D-Bus client had disconnected. It removed all mounts sharing the sender's ID, including unrelated mounts in the same process. The fix removes just the matching mount, identified by sender and object path; full connection disappearance still removes the sender's registrations.

Applicability: A/F, G9/G10, related U01, U05, U11, U15, R08. The transferable principle is to distinguish device, filesystem, mount object and service-owner identities.

Proposed fixture: mock a service with two mounts sharing a sender and identical display labels. Unregister one and require the remaining device, listing, job and subscription state to survive. Then lose the service owner, require all of its identities to become unavailable, and resnapshot after reconnect. Test delayed replies and reused object paths with a new connection generation. Ensure no action targets the wrong mount or a fallback directory. Pending.

### UP-GVFS002 — restore overwrites an occupied destination

Source: [bffa8a049d7d1ce681af3b0288684a0e64a56a0b](https://github.com/GNOME/gvfs/commit/bffa8a049d7d1ce681af3b0288684a0e64a56a0b), 8 October 2009; linked [GNOME Bugzilla 596618](https://bugzilla.gnome.org/show_bug.cgi?id=596618).

The ordinary restore implementation passed an unconditional overwrite flag to the move operation. The fix passes through the caller's selected conflict flags and retains explicit overwrite in a separate internal expunge operation. A restore request must not implicitly grant replacement authority.

Applicability: D, G7, related D11–12, P03, P09 and the replacement contract.

Proposed fixture: trash a file, then create an unrelated file at its original path. Restore without overwrite approval must preserve the new destination, trashed payload and restore metadata. Repeat with Keep Both, Skip and cancellation. Separately test approved replacement once qualified, including destination substitution after approval and interruption before Trash metadata cleanup. Verify link restore semantics and prevent internal expunge privileges from leaking into public restore. Pending.

### UP-GVFS003 — incorrect relative original path for volume Trash

Source: [b77ad0a77df1acec5e5113338de7f48a49c8cd6d](https://github.com/GNOME/gvfs/commit/b77ad0a77df1acec5e5113338de7f48a49c8cd6d), 13 December 2017; linked [GNOME Bugzilla 789328](https://bugzilla.gnome.org/show_bug.cgi?id=789328).

The relative-path restoration calculation assumed the Trash directory occupied one path component beneath the volume root, which was incorrect for the shared .Trash/UID layout. The fix passes the actual volume top directory through both initial enumeration and live monitor additions.

Applicability: D/E, G7 and G9, related D03, D11, N50–52, U11.

Proposed fixture: trash and restore identical relative path names on two simulated volumes, testing both .Trash/UID and .Trash-UID layouts. Verify independent original paths, metadata escaping for unusual raw names, correct topdir binding for existing and newly monitored items, and safe handling of missing original parent. Reject invalid relative paths that escape the original volume context. Remount a different volume at the same path and ensure restore cannot target it silently. Pending.

### UP-GVFS004 — false safe-to-unplug notification

Source: [1758ee7778cf60533494eb455e32b6d91f4b87fa](https://github.com/GNOME/gvfs/commit/1758ee7778cf60533494eb455e32b6d91f4b87fa), 7 December 2015; linked [GNOME Bugzilla 746769](https://bugzilla.gnome.org/show_bug.cgi?id=746769).

The eject/unmount notification path could announce safe removal despite an error being reported to the user. A device could remain mounted. The fix propagates failure state through unmount, eject, power-off and encrypted-volume lock completion paths and suppresses the success notification when an error occurred.

Applicability: D/F, G9/G10, related U05–10, V06 and UP-KIO001.

Proposed fixture: inject busy unmount, permission denial, user cancellation, missing device, encrypted lock failure, eject failure and power-off failure separately. Require actual remaining mount state, correct operation status and absence of any safe-to-unplug claim. Include a device with multiple filesystems, one unmounted and one still busy. Check that the successful notification occurs only after relevant writes and required unmount/eject steps finish and the verified target identity has the expected service/mount state. Test disconnect or reconnect during the operation, duplicated and out-of-order replies, and loss of the service owner. Pending.

### UP-GVFS005 — callback lifetime after unmount notification

Source: [70d5ff3c52820840344df1a3e3b83a07dfb8e672](https://github.com/GNOME/gvfs/commit/70d5ff3c52820840344df1a3e3b83a07dfb8e672), 14 July 2023; linked [Red Hat Bugzilla 2219172](https://bugzilla.redhat.com/show_bug.cgi?id=2219172).

Notification state could be freed while signal handlers still referenced it, causing sporadic crashes. The fix disconnects the handlers before freeing their data.

Applicability: A/F and potential loss of job supervision, G9/G10, related U06, X07 and H09. Our Rust implementation should audit callback ownership and lifetime at any native or D-Bus boundary.

Proposed fixture: complete or cancel a device operation, close its view, then deliver a queued callback and expire its timeout. Exercise repeated cancel/complete and device removal at each boundary, and reconnect with reused identifiers. Assert stale callbacks cannot access released state or affect new jobs. Verify no duplicate notification, surviving subscriber or leaked task and that active filesystem work remains owned according to policy. Pending.

### UP-GVFS006 — malformed journal entry length causes hang

Source: [21811b3ae17ec705327484c1ce0be75fec95bb0e](https://github.com/GNOME/gvfs/commit/21811b3ae17ec705327484c1ce0be75fec95bb0e), 13 May 2013; linked [GNOME Bugzilla 637095](https://bugzilla.gnome.org/show_bug.cgi?id=637095).

The GVfs metadata journal could contain corrupt variable-sized records, particularly when shared NFS home directories allowed concurrent writers. Zero-length or inconsistent entries could leave the parser stuck or cause invalid traversal. The patch detects undersized records and stops iteration, retaining older committed tree data. GVfs metadata journals have different semantics from the Shell Lab operation journal, but bounded parser behavior and conservative recovery are transferable requirements.

Applicability: D/F/A, G0/G1, related Z10–11, N60–63, AR06. Our journal uses checksummed JSON and separate sequence records rather than the same binary format.

Proposed fixture: zero-byte record, empty object, oversized record, oversized length/sequence values, missing, duplicate and out-of-order records, deeply nested JSON and invalid field types. Independently distinguish a legitimately incomplete pending record from invalid committed history. Bound parser time and memory and require no filesystem mutation or lost journal evidence on invalid history. Test two recovery attempts, two cooperating instances and an unsupported shared-journal filesystem profile without enabling network operations. Pending.

## Resume

First-pass candidates include 677eda89 (Trash mount policy), c07e51b1 (Trash metadata), 431f5389 (subscriber-list race), dc21a094 (monitor cancellation deadlock), a1e85eda (job cancellation deadlock), 0024e34c (disappeared optical drive), 7d0ef036 (rescan before Trash operations), 41862c01 (Trash state updates), 31061e66 (FUSE init failures). Also review relevant remote-backend error handling as capability/refusal evidence; defer remote mutation implementation. Check related historical GLib/GIO findings before introducing duplicate fixture families.

Reproduce the initial searches:

```sh
git -C file-manager/upstream-defects/raw/gvfs log HEAD --format='%h %cs %s' --regexp-ignore-case --grep='data loss\|disk full\|ENOSPC\|overwrite\|truncate\|partial file\|copy.*fail\|move.*fail' -n 55
git -C file-manager/upstream-defects/raw/gvfs log HEAD --format='%h %cs %s' --regexp-ignore-case --grep='trash\|mount.*race\|disconnect\|unmount.*fail\|mount.*monitor' -n 65
```

Six proposed fixture families. All await local test creation and qualification. The broader GVfs history and linked issue threads remain open.

## Checkpoint 2 · Trash policy, metadata and lifecycle races

The ignored GVfs clone was missing on the home PC after synchronization. Retrieved the public partial clone without a checkout and verified that the original recorded revision `7d620adb12409c0d5bda9557b5b3f51985206c17` remains available with 6,834 reachable commits. The six handoff patches below were checked as ancestors of that revision and inspected in source form. The linked issue messages and current installed runtime remain unreviewed. No upstream build or local regression execution.

### UP-GVFS007 — Trash watcher policy differs from operation availability

Source: [677eda89ab2ba3c5dbd77142f80d99c7dc8f019e](https://github.com/GNOME/gvfs/commit/677eda89ab2ba3c5dbd77142f80d99c7dc8f019e), 27 August 2026; related [GLib issue 1885](https://gitlab.gnome.org/GNOME/glib/-/issues/1885). The trashwatcher used its fstab lookup only when mount options were null. On the reported Linux mounts, the kernel supplied options but omitted the userspace Trash policy, so the watcher could skip allowed system-internal mounts. The patch mirrors the GIO policy lookup, indexes mount-point policy once per remount, and keeps the mount-point object alive while reading its option string.

G7/G9/G10, D/F/A, D03–04, U11/U18, N50, UP-GIO007/027. Consolidate with the existing containing-mount and policy fixture family. Test the same synthetic policy through admission and Trash listing, with system-internal/external profiles, missing userspace metadata, stale cache and remount. Require agreement between available actions and observable payload inventory; bound lookup costs and retain sources on refusal. No host fstab edits. Pending.

### UP-GVFS008 — restored or removed payload retains the wrong desktop metadata

Source: [c07e51b170e93e21a78529a3ce0933c44e12700b](https://github.com/GNOME/gvfs/commit/c07e51b170e93e21a78529a3ce0933c44e12700b), 27 August 2026. The patch changes the trash backend build definition to enable its GVfs-aware VFS. The commit explains that the previous local VFS selection omitted the move/remove metadata hooks, so desktop attributes were not reassociated after restore or removed after Empty Trash. Reviewed the one-line build change and its stated mechanism; actual distribution instantiation has not been verified.

G7/G10, F/D, D09/D11–14, K17–18, UP-GIO002/026, UP-GVFS002/003. Treat virtual desktop metadata as a separate supported profile from filesystem xattrs and Trash restore-info. Test a uniquely identified synthetic payload with declared desktop metadata, occupied restore target, successful restore to a new name, failed restore, partial Empty Trash and recreation at the old path. Preserve unrelated entries and ensure metadata follows only the committed object; unsupported attributes must be explicitly reported. Pending if this metadata profile is adopted.

### UP-GVFS009 — concurrent notification subscriber changes during emission

Source: [431f53895f5ebf5fb02ab88c2eb5d1e7718ecd8e](https://github.com/GNOME/gvfs/commit/431f53895f5ebf5fb02ab88c2eb5d1e7718ecd8e), 27 February 2026; linked [GVfs issue 839](https://gitlab.gnome.org/GNOME/gvfs/-/issues/839). The worker could iterate the monitor subscriber list while the main thread subscribed, unsubscribed or disconnected a client. The patch adds a mutex around list lifetime and traversal, including backend death and connection closure. The commit names a preceding thread-use regression.

G9/G10, A/F, R07–09, X03/X05–07, UP-GIO003/019/022, UP-GVFS001/005. Qualify overlapping emit, subscribe, unsubscribe, connection close and backend termination with controlled barriers. Verify survivors still receive events, each closed subscriber is removed exactly once, new generations cannot receive stale events, and locks or callback lifetime cannot stall dispatch. Cross-reference the existing shared-watch and event-loss family. Pending.

### UP-GVFS010 — cancel and teardown can deadlock across library callbacks

Sources: [dc21a0948bcbe8a6d79d674bd1e4d63ded57d340](https://github.com/GNOME/gvfs/commit/dc21a0948bcbe8a6d79d674bd1e4d63ded57d340), 11 December 2020, linked GVfs 485 and GLib 1941; [a1e85edaa95d5f69c1aa4a883fb1d308e2ad8a3a](https://github.com/GNOME/gvfs/commit/a1e85edaa95d5f69c1aa4a883fb1d308e2ad8a3a), 11 November 2019, linked GLib 1023. The first patch explicitly cancels a file monitor before releasing it during recursive watch teardown. The second avoids blocking on proxy creation and cancellation D-Bus calls from inside a cancellable signal handler by posting owned connection/serial data to an idle callback. The upstream explanation identifies opposing connection-lock and cancellation-disconnect lifetimes.

G0/G1/G9/G10, A/F/D, H02/H09, R13, X05–07, UP-GIO018/019/022, UP-RS007. For adopted asynchronous adapters, test shutdown/unsubscribe while cancellation is delivered across threads, completion before deferred cancel, stale connection/serial with new generation, duplicate closure and a delayed or unavailable daemon. Bound teardown, maintain message ownership, verify quiescence independently of UI cancellation and retain the original operation outcome. No blocking remote work or arbitrary callback invocation while holding shared state locks. Pending.

### UP-GVFS011 — a disappearing drive can leave stale dependent volume objects

Source: [0024e34c5498db47eca6ffeae5b5c03e08739bad](https://github.com/GNOME/gvfs/commit/0024e34c5498db47eca6ffeae5b5c03e08739bad), 13 April 2018; linked GNOME bug 719423. The optical-disc path used its drive association to identify existing volumes/mounts. If the drive disappeared before reconciliation, those objects could be omitted from removal processing. The patch compares cached/current block-volume identities, and looks up the drive association only when creating a new entry. The specific optical/audio disc feature is outside the current product scope; this dependency-identity mechanism is relevant to the direct UDisks adapter.

G9/G10, A/F/D, U01/U08–11/U15, UP-GVFS001, UP-RS034. Use synthetic UDisks object graphs with one drive and multiple blocks/filesystems. Deliver drive removal before block removal, block removal first, service-owner disappearance, then reconnect and repeat with reused paths and unchanged display labels. Reconcile from independently observed identities, invalidate stale dependent jobs and verify no leaked listings, duplicate rows or fallthrough to underlying mount paths. Pending.

## Checkpoint 3 · Trash reconciliation and failed mount initialization

Three further named handoff patches inspected (15 patches total across three checkpoints). Checked each commit as an ancestor of the recorded HEAD. A bounded commit-message search covering partial operations, read/write/close failures and job cancellation returned additional remote-operation and shared job-layer candidates. No test execution or runtime equivalence established.

### UP-GVFS012 — incomplete Trash snapshots and divergent aggregate counts

Sources: [7d0ef03610164e80d15897134d82a8e82bd006a3](https://github.com/GNOME/gvfs/commit/7d0ef03610164e80d15897134d82a8e82bd006a3), 31 March 2016, linked GNOME bug 711459; [41862c0179f834d8bc3bd84ce78ee495050f2676](https://github.com/GNOME/gvfs/commit/41862c0179f834d8bc3bd84ce78ee495050f2676), 31 March 2023. One patch adds rescanning before a Trash operation or information lookup when no monitor is active; without a preceding enumeration the cache might return zero count or missing files. The second maintains per-directory item lists as create/delete events change the aggregate Trash inventory, so removal of a mounted volume can reconcile its cached entries too. The reported symptom was disagreement between query count and enumeration after unmount.

G7/G9/G10, D/F/A, D09/D11–14, R02–04/R07–11, H04, U11/U15, UP-DOL011/012/017, UP-GIO020/021. Qualify cold-start query/restore/delete without prior listing, active and inactive watchers, event-triggered insertion/removal, unmount with retained Trash items, reconnect and changed-volume identity. Independently compare count and full payload/metadata inventory, check duplicate or missing events and reject stale targets. Reconcile before a destructive action; a cached zero count cannot establish an empty Trash. Empty Trash must account only for items explicitly in scope, retaining inaccessible items. Pending.

### UP-GVFS013 — startup failure can leave an unusable mount present

Source: [31061e66c5abd76700e116c065c8f3ee7d74779c](https://github.com/GNOME/gvfs/commit/31061e66c5abd76700e116c065c8f3ee7d74779c), 10 December 2026. Two initialization errors in the FUSE bridge (session bus connection or mount-tracker proxy creation) returned without exiting the FUSE loop; according to the commit this could leave a dead mount indefinitely. The correction funnels those errors and the inactive VFS case through a common failure path that exits the loop and causes the daemon to unmount and return failure.

G9/G10, F/A/D, U08–11/U15–18, N01–02, UP-GVFS001/004, UP-RS034. Separate an observed mount from verified usable provider or filesystem state. Exercise provider absent, registration/proxy failure, incomplete mount initialization, disconnect, normal unmount failure and a new generation following recovery. Report unavailable state, refuse file work until identity and capability are established, and never write to an underlying directory on mount loss. Actual FUSE and remote-backend implementation remains deferred; service simulations and authorized mount fixtures qualify the transferable contract. Pending.

## Checkpoint 4 · Job completion, cancellation and request boundaries

Six additional patches inspected (21 total), selected from the pinned-history candidate search. The SFTP protocol mechanism itself is outside the current Linux local-filesystem implementation. The shared job and request-lifetime patterns apply to headless coordination and future qualified service adapters. No execution of the upstream tests or remote operations.

### UP-GVFS014 — a reply may be too short to contain its claimed identity

Source: [79badf590c05dfa67306abf0e761fe79754525e2](https://github.com/GNOME/gvfs/commit/79badf590c05dfa67306abf0e761fe79754525e2), 16 December 2026. The synchronous SFTP reader could use a partially initialized length after a short read. Both reply readers previously checked only the upper length bound, allowing a packet too small for its mandatory type and request ID. The patch verifies the full length field and both size bounds before payload processing.

G0/G1/G10, F/E/A, Z10–11, N60–63, AR06/15, UP-GVFS006. Protocol-specific SFTP parsing is deferred. Transfer the bounds and correlation principle to local worker results, journal records and future typed event dispatch: reject missing type/ID, partial header/frame, unknown or oversized input, mismatched job/generation, and truncated final record. Preserve unfinished state and exact inventory; never generate a success receipt from malformed or uncorrelated output. Include clean controls, bounded parsing and repeat recovery. Pending.

### UP-GVFS015 — marked cancelled, replied and actually finished are different job states

Sources: [5e65aa2bffc6fc55cd03021f2fcdb64492cc42fe](https://github.com/GNOME/gvfs/commit/5e65aa2bffc6fc55cd03021f2fcdb64492cc42fe), 14 December 2015, linked GNOME bug 759061; [fcffe33ba57f968e2cb0073cb201007808155702](https://github.com/GNOME/gvfs/commit/fcffe33ba57f968e2cb0073cb201007808155702), 27 September 2014, linked GNOME bug 720860. The SFTP transfer callbacks could free their handles for jobs marked cancelled without actually finishing the job, leaving a blocker for unmount. Separately, a shared job guard rejected cancel once a reply had been sent even if mount/unmount/enumeration remained active. The patches explicitly finish cancelled jobs and allow cancellation until true job completion, respectively. The distinction is particularly important for an accepted asynchronous request whose durable mutation outcome has not yet been established.

G0/G1/G9/G10, F/D/A, H02/H08–09, U05–10, F12–13/F20, AR15, UP-GIO009/016–18, UP-RS005/007. Test early acceptance reply, queued cancellation, active transfer cancellation, late result, postcommit cancel, repeated cancel and busy unmount. Independently verify actual worker/writer absence, pending job count and stage/destination inventory. A cancellation request alone cannot prove the publisher stopped, and an acceptance reply cannot be the durable receipt. Preserve a historical commit if it already occurred. Pending.

### UP-GVFS016 — client disappearance, job ownership and cancellation lock order

Sources: [3448fa01d514e31d0b0c1071f7738b3c8101c8ab](https://github.com/GNOME/gvfs/commit/3448fa01d514e31d0b0c1071f7738b3c8101c8ab), 26 September 2013, linked GNOME bug 708816; [f64b26a5762659d9eb24ab79c4e64acc8d35ee8e](https://github.com/GNOME/gvfs/commit/f64b26a5762659d9eb24ab79c4e64acc8d35ee8e), 20 July 2009. The older patch cancels jobs owned by a disappeared peer, whose large transfers could otherwise continue. The later fix addresses the lock-held cancellation path: a synchronous finish callback can re-enter the daemon's job list and deadlock. It takes a reference to a matching job under the lock, then cancels outside the lock. These are observations of distinct historical changes; the desired lifecycle for our resident operation coordinator depends on its accepted ownership policy.

G0/G1/G9/G10, A/F/D, H02/H09, X05–07, U15, AR15, UP-GIO018/019, UP-GVFS010. Test client A disappearing while its owned job is active and client B remains connected. Separately test deliberate view close with an application-owned job, coordinator loss, service-owner disappearance, cancellation that completes synchronously and repeated disconnects. Verify exact ownership decision, bounded exit or continued supervision according to policy, and no orphan writers or interference with client B. The GUI view must not silently decide a mutation outcome. Pending.

### UP-GVFS017 — queued cancelled request can be delivered with the next operation

Source: [f25b407fdc1ea5624ebe8b8b0e026615f1f14243](https://github.com/GNOME/gvfs/commit/f25b407fdc1ea5624ebe8b8b0e026615f1f14243), 4 April 2013; linked GNOME bug 675181. When the first write of a queued request was cancelled before any bytes were sent, the request stayed in the output buffer. The next operation could send that obsolete request, including a seek that corrupted expected stream generation. The patch removes the unsent request and adjusts sequence state, distinguishing it from a cancellation already sent; it also corrects the queued-request error construction path.

G0/G1/G10, D/F/A, F12–13, H02, AR15, N62, UP-GIO018, UP-RS007. For local job and event queues confirm cancellation before dispatch, a partial request write, already accepted work and duplicate/replayed requests separately. Start a distinct operation after cancellation and independently prove the obsolete request cannot run or affect its identity/offset. Require exact outcome, durable replay semantics where committed, and preservation of any ambiguous partial request for reconciliation. Remote wire-generation details remain deferred. Pending.

## Checkpoint 5 · Remote-provider failure and capability refusal patterns

Six more patches reviewed (27 total across the original and four additional patch checkpoints). These changes address historical remote and virtual filesystem behavior. The current product defers remote mutation, append/in-place editing and provider-specific transfer guarantees. Adapt the transferable checks to the current local engine and later capability gates; do not enable these backends based on the review.

### UP-GVFS018 — failed backup capability and move fallback must preserve the requested policy

Sources: [d4aa8d9e48d08738e14d4855130a0dcad19bd2eb](https://github.com/GNOME/gvfs/commit/d4aa8d9e48d08738e14d4855130a0dcad19bd2eb), [7c856adf3dc29a51bd07464c4b9a00252ad8bb69](https://github.com/GNOME/gvfs/commit/7c856adf3dc29a51bd07464c4b9a00252ad8bb69) and [3e73fe863c5a5201f77fe8f6e0bec81cad22288d](https://github.com/GNOME/gvfs/commit/3e73fe863c5a5201f77fe8f6e0bec81cad22288d), all 19 November 2014; linked GNOME bug 740057. Equivalent AFC, DAV and FTP patches distinguish backup-not-supported with an explicit no-fallback flag from the error used to request GIO's copy/delete fallback. This is one shared policy/dispatch mechanism across three providers. The inspected patches only choose the error; they do not establish that the resulting fallback actually preserves the old destination or provides a durable move.

G4/G5/G6, D/F, P03/P12, M02/M08–09, C06b, UP-GIO004/028, UP-KIO002/019. Qualify separate native rename unsupported, requested backup unavailable, approved fallback and explicitly refused fallback. Require independent confirmation that all requested preservation semantics are achievable before any source removal; an unsupported backup must never weaken the accepted operation contract. Use existing replacement/move fixtures and synthetic unsupported profiles. Remote provider implementation deferred. Pending.

### UP-GVFS019 — reopening an output stream can change append/truncation policy

Source: [58db1bd073a8f5f0eaadd9cc56f57c952e43f49e](https://github.com/GNOME/gvfs/commit/58db1bd073a8f5f0eaadd9cc56f57c952e43f49e), 26 October 2014, linked GNOME bug 632296. The FUSE bridge reopened output after switching between reading and writing without passing the original append flag. The change passes the append bit while deliberately excluding truncate-on-reopen (which could discard previous writes); unsupported second writes remain failures. This is a useful reminder that re-opening a handle or recovering a request must not silently change its originally accepted mutation mode.

G1/G4/G5 conditional, D/F, F04–06/F09, RS05, AR15, UP-GIO012. For current new-name copy and recovery, check original operation identity, flags and stage content across interruption and resubmission; no implicit reopen with truncation of recovery data. Append or in-place update remains excluded, with future qualification requiring explicit offsets, reopen semantics and independent full content verification. Pending.

### UP-GVFS020 — successful open can hide an unsupported target type until write

Source: [b75208c86d842c7bc2f613f40bc80cc7594629aa](https://github.com/GNOME/gvfs/commit/b75208c86d842c7bc2f613f40bc80cc7594629aa), 28 November 2024. NFS append/edit could return success for a directory, then fail when the caller wrote. The patch performs a stat first and returns the directory-specific error, distinguishing target absence from other lookup failures. The added check does not prove stable binding across concurrent change.

G1/G2/G4, D/F/E, F07/F19, P01/P12, N04/N20–21, UP-GIO008/028, UP-RS013/020. Qualify conflict class, target type and opened-object identity, including missing, inaccessible, directory, special file and symlink substitution. An open success or precheck cannot grant publication authority. Preserve existing names and reject unqualified types or ambiguous lookup results before any mutation. Remote NFS editing remains deferred. Pending.

### UP-GVFS021 — partial-response byte count is not complete object size

Source: [38f093cfc0144972adda956320f5f968f7e1220a](https://github.com/GNOME/gvfs/commit/38f093cfc0144972adda956320f5f968f7e1220a), 3 December 2014; linked GNOME bug 690226. HTTP partial content could be reported as having the length of the returned segment instead of the total object. The patch uses the total length from a valid range header and leaves size unknown when unavailable. The mechanism transfers to progress and completeness accounting even though HTTP access is outside the initial mutation scope.

G0/G1/G3/G10, F/A, F04–05/F20–22, N22/N34, H01/H04, UP-GIO011, UP-RS012/024. Maintain independent expected complete length, attempted bytes, observed transferred bytes and committed bytes. Exercise partial reads, interrupted/resumed chunks, source size changes, unknown total and zero-length file. Verify actual complete payload and exact result, never infer successful completion from a segment count or displayed percent. Pending.

### Resume

All nine named handoff candidates have been inspected; six additional shared job/request patches and six remote/refusal patches were reviewed after them. The pinned GVfs history is available on the home PC. Consolidate the 21 finding IDs with the GIO/KDE/rsync coverage indexes before continuing the remaining component work queue. Review remaining candidate histories, tests, linked issue/advisory discussions, and the predecessor/follow-up to UP-GVFS009, including `890b2a74`, when qualifying watcher lifetimes. Broader GVfs review remains open. No local test coverage is established by these patches.

## Checkpoint 6 · coverage consolidation

All 21 recorded finding IDs are mapped in [GVFS-COVERAGE.md](GVFS-COVERAGE.md), with shared GIO, KDE and rsync mechanisms and explicit deferred provider-specific behavior. No further patch review or executable tests in this consolidation. Continue the remaining component queue; broader GVfs source and issue review remains open.

## Checkpoint 7 · Independent audit and watcher-thread follow-up

Three additional recorded follow-up patches checked against the pinned HEAD, bringing the total to 30 selected patches. The two previously uncited GVfs candidates in the independent audit and the predecessor to the subscriber-list correction (UP-GVFS009) are now inspected. No runtime execution.

### UP-GVFS022 — transfer completion omitted output close

Source: [6af03154d8ca46bf91281cd30f84a2b9ede08689](https://github.com/GNOME/gvfs/commit/6af03154d8ca46bf91281cd30f84a2b9ede08689), 1 December 2020. The FTP pull implementation used a private copy loop then released the output object without explicitly closing it. The patch adopts a shared splice helper with the target-close flag and an error result. The upstream commit identifies possible data loss; the patch does not independently establish the helper's durable completion behavior. FTP remains deferred.

G0/G1/G5/G10, D/F, F06/F20, RS05, UP-GIO009/017, UP-RS004, UP-GVFS015. Add to the existing close/sync outcome family: confirm completed data writes followed by a target-close failure, cancellation or late worker error; require exact post-state and no premature successful receipt. A transfer helper's explicit close flag needs independent qualification if adopted. Pending.

### UP-GVFS023 — signed write failure converted to an unsigned count

Source: [f45b677201abb6b8471fa5bc935afda420c28c39](https://github.com/GNOME/gvfs/commit/f45b677201abb6b8471fa5bc935afda420c28c39), 19 November 2009, linked GNOME bug 598561. The metadata builder stored the return of its write operation in an unsigned size, so the subsequent negative-error test could never succeed. The correction preserves the signed result. The issue's data-loss attribution was described as suspected by upstream; it is not a local reproduction.

G0/G1/G7, D/F, F04–06/F16–17, N62–63, UP-RS012/025, UP-GIO015. Exercise negative errno, zero return, short positive writes and complete writes at journal, metadata and native worker boundaries with checked conversion only after success. Compare actual records and payloads; preserve earlier valid history, retain incomplete state and refuse to commit on failed required writes. Audit FFI signed-to-unsigned conversions and separate attempted bytes from completed bytes. Pending.

### UP-GVFS024 — moving watcher I/O off the dispatch thread changes ownership requirements

Source: [890b2a747bbcd9ed220fb217aba41b9ef0188ba1](https://github.com/GNOME/gvfs/commit/890b2a747bbcd9ed220fb217aba41b9ef0188ba1), 29 June 2023, linked Red Hat bug 2152538. Blocking Trash rescans and monitoring registration could stall the shared backend and callers when storage was stale. The patch introduces a dedicated worker context for watcher operations, queues monitoring asynchronously and waits for rescan where required. Later UP-GVFS009 fixes a subscriber-list race exposed by the resulting cross-thread event emission. This is a useful paired change/follow-up rather than evidence that a worker alone resolves all responsiveness issues.

G7/G9/G10, A/F/D, R02/R07/R12–15, H09, X05–07, UP-GVFS009/012, UP-DOL010, UP-GIO019/022. Simulate slow/unavailable Trash volumes, watch setup before discovery and early registration response, queued rescans, shutdown/cancel and simultaneous view changes. Keep the UI responsive while a provider is unavailable, indicate incomplete inventory, require live identity before mutation, and verify the worker/subscriber lifecycle across queued and completed requests. Pending.
