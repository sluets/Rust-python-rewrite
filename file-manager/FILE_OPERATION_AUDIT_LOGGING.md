# File Operation Audit Logging and Integrity

**Project:** Rust-python-rewrite  
**Status:** Proposed — deferred implementation  
**Date:** 2026-12-23  
**Revision:** 2 — metadata-only verification, metadata backup boundaries and future undo

## 1. Objective

Introduce persistent, structured audit logging for file manager operations. File management bugs can cause data loss; the goal is to retain enough evidence to reconstruct an operation, identify the exact failure stage, and determine what happened to the source and destination without relying on user recollection or reproducing a destructive bug.

Logging must be enabled by default, independent of ordinary shell debugging, and implemented in the filesystem backend rather than the GUI. Logging complements safe filesystem operations; it does not replace them or guarantee recovery.

## 2. Scope

| Operation | Required information |
|---|---|
| Copy | Source, destination, expected size, actual bytes written, verification result |
| Move | Source, destination, native rename or cross-filesystem copy-and-delete method |
| Rename | Original and resulting paths |
| Delete | Path, size where available, permanent deletion or trash |
| Trash / restore | Original path, trash location, restored destination |
| Create | File or directory path and result |
| Overwrite | Existing destination metadata, replacement metadata, conflict decision |
| Cancel | Progress, affected items, cleanup attempted and result |
| Failure | Operation stage, OS error, raw errno where available, affected paths |
| Conflict | Overwrite, skip, rename, merge or cancel decision, as applicable |

Record successful operations as well as failures. Recursive and multi-file operations must have a parent operation ID and individual item IDs. Record directory creation, removal and other consequential mutations, including internal temporary files. Do not log ordinary directory browsing or file contents.

## 3. Storage and format

Use append-only JSON Lines (JSONL), one structured event per line. Proposed location, subject to the project's existing application naming conventions:

```text
${XDG_STATE_HOME:-$HOME/.local/state}/shell-lab/file-manager/
    operations.jsonl
    operations.jsonl.1
    operations.jsonl.2
    ...
```

- Keep logs outside the repository, independent of build output and normal runtime logs.
- Restrict directory and file permissions to the current user (0700 and 0600 respectively).
- Proposed retention: five files total, approximately 20 MiB each (100 MiB nominal maximum). Rotate safely, retaining evidence for active or unresolved operations until reconciled or separately checkpointed.
- Serialize concurrent writers and coordinate rotation across processes if multiple instances are supported.
- No telemetry or network transmission. Paths can contain private information; review logs before sharing them.
- Preserve exact Linux path bytes, including non-UTF-8 names. Use a reversible encoded representation alongside a readable display path when necessary.

## 4. Event schema

Each event should contain, as applicable:

- Schema version, UTC timestamp, event sequence number, session ID, process ID and build/Git revision.
- Unique operation ID, parent operation ID or item ID, operation type, event type and stage.
- Source, destination, temporary path and file type; distinguish symlinks from their targets.
- Expected size, actual bytes written, elapsed time and verification method/result.
- Relevant pre/post metadata (device/inode, size, modification time, permissions) where available.
- Conflict policy, cancellation status, raw OS error code and readable error message.
- Cleanup result, source/destination state as actually observed, and terminal outcome.

Distinguish unknown state from confirmed absence or presence. Do not infer successful completion from an attempted syscall. Include a schema version to permit future changes.

Example events (illustrative, not an existing API):

```jsonl
{"v":1,"op":"482","event":"start","kind":"move","src":"/source/movie.mkv","dst":"/destination/movie.mkv","method":"copy_delete","expected_bytes":4294967296}
{"v":1,"op":"482","event":"error","stage":"copy","errno":5,"error":"EIO","bytes_written":2662879723}
{"v":1,"op":"482","event":"cleanup","result":"failed","reason":"device unavailable"}
{"v":1,"op":"482","event":"end","result":"failed","source_delete_attempted":false,"source_state":"present","destination_state":"unknown"}
```

## 5. Operation lifecycle and durability

1. Record intent before modifying the filesystem.
2. Record the selected method and any conflict resolution.
3. Record meaningful intermediate stages and per-item results.
4. Record verification, commit, source deletion and cleanup as separate stages where applicable.
5. Record a terminal result: success, partial success, failure or cancellation.

Persist critical intent records before destructive actions. Flush/synchronize critical audit records at appropriate durability boundaries; buffered logging alone cannot guarantee evidence survives a crash or power loss. Batch routine progress events to limit overhead. A crash can occur between a filesystem change and its result record, so an unfinished record must be treated as uncertain, not as proof that the operation did or did not happen.

Never silently ignore audit write failures. Proposed policy: block new destructive actions when required intent logging cannot be persisted, surface a clear error, and preserve source data where possible. If logging fails after a mutation, report the uncertain audit state without claiming that the filesystem action was rolled back.

On startup, detect operations without a terminal record and report them as interrupted or unresolved. Inspect actual filesystem state when safe. Do not automatically delete temporary files or retry destructive actions based solely on incomplete logs.

## 6. File integrity and safe sequencing

| Verification | Proposed default | Purpose / cost |
|---|---|---|
| Size comparison | Mandatory for regular-file copies | Detect incomplete transfers; negligible overhead |
| BLAKE3 checksum | Configurable | Detect content mismatches; extra I/O and CPU |
| Destination synchronization | Required before source deletion in cross-filesystem moves | Reduce risk from unwritten buffers; storage-dependent cost |

Size matching alone does not establish content integrity. For checksum verification, compare source content against a read-back of the completed destination, not merely the bytes submitted to the write call. Detect source changes during transfer and fail conservatively. Verification does not guarantee protection against every storage or hardware failure.

### Cross-filesystem moves

1. Persist operation intent.
2. Copy to a uniquely named temporary destination on the destination filesystem.
3. Verify completeness and configured integrity checks; preserve required metadata and synchronize the destination file.
4. Commit the destination using safe rename semantics and the selected conflict policy. Synchronize the destination directory; account for newly created directories where relevant.
5. Only after successful destination commit and durability checks, persist source-deletion intent and remove the corresponding source. Synchronize the source directory where supported.
6. Record final state and any cleanup failures.

If copying, verification, synchronization or commit fails, preserve the source. Never truncate an existing destination as a shortcut to overwrite. If source removal fails after commit, report partial success and retain both copies. For recursive moves, explicitly track per-item commits and source removals; do not remove an entire source tree indiscriminately.

### Metadata-only moves and renames

A directory entry maps a name to an inode; the file itself does not store its full path. A native rename within the same mounted filesystem changes namespace metadata without copying file contents. Moving a directory this way does not require walking its descendants. A physical drive is not the same thing as a filesystem; even separate mounts of the same filesystem can produce EXDEV.

- Capture source identity using non-following metadata (device ID, inode, type, size and modification time where meaningful). Record destination identity or absence and the conflict decision.
- Attempt native rename with atomic no-replace semantics (`renameat2` with `RENAME_NOREPLACE` on supported Linux filesystems) unless replacement was explicitly authorized. Do not rely on a prior existence check alone. Fail safely if the required conflict semantics are unavailable.
- Fall back to copy-and-delete only for EXDEV, not arbitrary rename errors.
- After success, verify that the destination refers to the expected device/inode and type, and that the original directory entry is absent where expected. Handle same-path and same-inode hard-link no-ops explicitly. Size and modification time are supplementary checks for regular files; ctime can legitimately change. Concurrent changes must be reported as uncertain rather than assumed to be corruption.
- Use directory file descriptors and stable object handles where practical to reduce path races. A metadata check alone does not eliminate concurrent modification or inode reuse risks.
- Synchronize affected parent directories when durable completion is required; distinguish namespace success from durability failure. No content checksum or recursive scan is required for a normal native rename.
- Log the actual method, pre/post identity, syscall result, verification outcome and durability status. A successful rename does not prove that pre-existing file contents were healthy.

 Handle symlinks, hard links, sparse files, permissions and other metadata according to documented file manager semantics. Audit logging must not introduce unintended symlink traversal or change existing conflict behavior.

## 7. Performance and architecture

- Centralize audit events in the filesystem operation backend; cover all entry points, including keyboard shortcuts and context menus.
- Run audit I/O on operation workers or an appropriately coordinated writer, not the GUI thread.
- Do not introduce idle polling or a continuously active background loop.
- Log meaningful stages and rate-limited progress, not every read/write syscall.
- Keep memory use bounded for large recursive operations.
- Prefer existing project dependencies where appropriate; justify any new dependency.
- Measure idle resource usage and large-transfer throughput before and after implementation. Critical durability operations may add measurable latency.

## 8. Testing and acceptance criteria

Use isolated temporary directories, disposable filesystems or controlled fault injection. Never test destructive failure paths on real user data.

Required coverage:

- Successful single-file and recursive copies, moves, renames, creates, trash, restore and deletes.
- Same-filesystem rename and cross-filesystem move.
- Insufficient disk space, permission errors, read/write errors, disconnected destination and synchronization failures.
- Cancellation before, during and after destination commit; cleanup failures.
- Destination conflicts, overwrite, skip, rename and concurrent destination changes.
- Non-UTF-8 filenames, symlinks and relevant metadata preservation.
- Source modification during transfer, size mismatch and checksum mismatch.
- Unexpected process termination at critical stages, startup detection of incomplete operations, and safe reconciliation.
- Audit storage full/unwritable, concurrent logging, rotation, malformed/truncated final records and bounded retention.
- Large file trees and concurrent operations without GUI stalls or unbounded memory growth.

Acceptance requires that every supported mutation has a traceable operation ID, intent and result (or an explicitly unresolved state); failures retain sufficient evidence to diagnose the stage and affected paths; cross-filesystem moves do not delete source data before destination commit; and no audit failure is silently ignored.

## 9. Future GUI feature (not required initially)

A File Operation History view could display recent operations, timestamps, affected paths, progress, failures and verification results. Allow filtering and copying diagnostic information. Do not implement automatic undo or recovery merely because audit records exist; those require separate safety designs.

## 10. Filesystem metadata backups and recovery boundaries

Raw filesystem metadata backups and logical operation history serve different purposes. On ext4, the external `e2image` utility from e2fsprogs can capture critical filesystem metadata; raw-format images can include directory blocks. Such images are diagnostic/disaster-recovery aids, not normal file backups. Capture from an unmounted or otherwise consistently quiesced filesystem and store on separate storage. Do not automatically restore old metadata onto a live or changed filesystem: blocks may have been reused, and stale metadata can worsen corruption. Metadata images may contain sensitive filenames and other information.

The file manager must not read or write raw block devices, invoke privileged metadata backup or repair tools, or require root privileges for this feature. Raw metadata backup remains an optional external administrator task, not part of the file manager implementation.

Instead, retain logical pre/post metadata and exact paths for every mutation as specified above. This history helps diagnose misplaced files and supports a future undo design, but cannot recover overwritten or permanently deleted contents. Device/inode pairs are not permanent identities across deletion, reuse, remounts or filesystem replacement. Keep independent, versioned backups of important file contents and metadata on separate storage; neither audit logs nor ext4 journaling replace backups.

## 11. Future persistent undo (separate deferred feature)

Design undo as an explicit user action, not automatic crash recovery. The audit history can supply evidence and candidate operations, but is not sufficient by itself to authorize destructive reversal.

| Original operation | Candidate undo | Required safeguards |
|---|---|---|
| Native move / rename | Rename back | Verify current identity and relevant state; original path must be available; atomic no-replace |
| Cross-filesystem move | Move back using safe copy-and-delete | Verify current content/state and destination availability; apply normal transfer durability rules |
| Copy | Remove the created copy, preferably via trash | Prove it was newly created by the operation and has not subsequently changed; never remove a pre-existing destination |
| Trash | Restore | Validate trash entry and original path; resolve conflicts without silent overwrite |
| Overwrite | Restore preserved previous version | Requires an explicit version-preservation mechanism established before replacement |
| Permanent delete | No general undo | Restore from an independent backup if available |

Persist eligible history across restarts. Revalidate immediately before undo, account for hard links, symlinks, inode reuse, concurrent changes and later dependent operations. If identity or unchanged state cannot be established reliably, refuse automatic reversal. For directories, an unchanged directory inode does not prove descendants are unchanged; require stronger evidence before undoing operations that would remove a tree. Never silently overwrite or permanently delete data as part of undo. Log undo as a new operation linked to the original, including its own intent, verification and outcome. Define retention and storage limits for any preserved versions separately from log rotation. No undo GUI, version store or automatic rollback is required for initial audit logging.

Additional acceptance tests: native rename preserves device/inode without copying or hashing contents; directory rename avoids recursive scanning; EXDEV is distinguished from permission and conflict errors; same-inode no-ops and concurrent path changes are handled correctly. Future undo tests must cover changed files, reused identities, occupied original paths, changed directory descendants, restart persistence and partial failures. Verify that no privileged raw filesystem access is introduced.

## 12. Implementation handoff

Git is the source of truth. Before implementation, inspect the current repository and identify every filesystem mutation entry point, existing worker architecture, logging facilities, configuration conventions and tests. Reuse existing infrastructure where suitable. Implement the audit backend and safety checks incrementally, with regression tests. Document the actual schema, configuration, log location and failure policy once implemented.

This document is a proposal, not a description of current behavior. No source code has been changed or audited for this specification. The log path, retention limits, checksum default and fail-closed policy are proposed defaults to validate against the current implementation. Do not begin implementation until this deferred task is explicitly selected.
