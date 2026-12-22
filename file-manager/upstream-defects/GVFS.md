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
