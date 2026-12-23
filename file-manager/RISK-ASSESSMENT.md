# File manager — filesystem and system risk assessment

**21 December 2026 · Proposed design safeguards and test criteria.** No file-manager implementation or live write testing has taken place. See [the design and scope](DESIGN.md).

## Overall assessment

Running as the ordinary desktop user, the standalone file manager should have a low risk of damaging the operating system itself. Linux filesystem permissions limit access to system-owned files. The user's account can still write to its own configuration, work files, mounted drives and other permitted locations. An incorrect operation there can cause serious data loss or break the user's desktop session. A standalone process limits the impact of a crash on the bar and notifications, but does not create a filesystem sandbox. [Linux pathname resolution and permissions](https://man7.org/linux/man-pages/man7/path_resolution.7.html)

A read-only browser with simulated or real directory listings presents a much lower risk than a file manager that can overwrite, move, extract or delete data. The greatest concern is an incorrect or partially completed file operation, particularly when a USB drive is removed during a transfer. Mature filesystem libraries reduce the amount of custom I/O code needed. Their calls still need correct paths, flags, error handling and recovery logic.

The ratings below are engineering estimates for an early untested implementation and the expected residual risk after the proposed controls. They are qualitative; there is no measured failure rate or basis for assigning percentages. High severity means permanent loss or corruption is possible, even where the expected likelihood after testing is low.

**Backend evaluation, 21 December 2026.** Controlled injection of disk-full errors against libfm 1.4.1 and the laptop's GIO 2.90.2 demonstrated deletion or truncation of existing destinations during failed direct overwrites. Aborting the job alone did not preserve destination contents in every case. Copying into an isolated staging directory preserved both originals in the tested failures. Asynchronous and synchronous job completion can also look successful despite reported errors. The proposed staging and result-handling controls are therefore confirmed integration requirements for this candidate. See [failure-injection follow-up](UPSTREAM-RESEARCH.md#failure-injection-follow-up--21-december-2026) for the test matrix and limitations.

**Preferred transfer engine.** The subsequent rsync 3.5.2 comparison preserved existing destinations during injected write and synchronization failures and an interrupted replacement, with unsuccessful operations returning nonzero status. Select unmodified rsync for transfer work, while retaining the application-owned safeguards and remaining validation requirements. See [backend selection and comparison](UPSTREAM-RESEARCH.md#backend-selection--21-december-2026).

**Independent review refinement.** Before backend implementation, qualify the verifier with intentionally corrupted fixtures, specify exact copy/move post-states, design durable journal recovery and worker-group lifetime, and exercise deterministic fault boundaries before random stress. See the [operation contract](BACKEND-CONTRACT.md) and updated [validation plan](BACKEND-VALIDATION.md). An atomic replacement race with an external writer and filesystem-specific rename/sync support require dedicated tests. Move source removal remains gated on verified durable commit, and destructive virtual-disk tests are separate from home-drive endurance.

**First implementation boundary.** The follow-up review further restricts initial operation work to [a single regular-file copy into an absent name](COPY-MILESTONE.md). The [structured oracle data](fixtures/copy-v1.json) declares process and journal fault cases, capability refusal, competing coordinator ownership and interruption of recovery itself. Safe overwrite and other mutation capabilities remain separate future qualification gates.

| Operation or failure | Initial risk | Potential impact | Expected residual risk after safeguards |
|---|---|---|---|
| Read-only listing, sorting and navigation | Low | Incorrect display, slow directory or temporary application crash | Low |
| Create a new folder or copy to a new filename | Low–moderate | Wrong destination, incomplete copy, exhausted storage | Low |
| Copy over an existing file | High | Existing file truncated or lost if copy fails | Low–moderate |
| Rename or move on one filesystem | Moderate | Wrong item moved, destination overwritten | Low |
| Move between filesystems or removable drives | High | Source deletion after incomplete transfer, partial destination | Low–moderate |
| Trash or permanent delete | High | User data removed, irreversible loss on permanent deletion | Moderate; permanent deletion retains high impact |
| Extract archives | High | Unintended paths, overwrites, unbounded data or partial extraction | Low–moderate |
| Extract and delete archive | High | Original archive removed before complete extraction | Low–moderate |
| Automatic mount, unmount and eject | Moderate | Wrong drive mounted, interrupted transfers, disk corruption if forcibly removed | Low–moderate |
| Set default application | Low–moderate | User file associations changed unexpectedly | Low |
| Portal Open/Save integration | Moderate | Failed dialogs, wrong returned path or overwrite selection | Low–moderate |
| Untrusted file previews and thumbnails | Critical | Content execution through active features or decoder exploitation, data exposure, resource exhaustion | Unqualified until the mandatory preview security gate passes |
| Running with elevated privileges | Critical | System configuration or installed packages damaged, unrestricted deletion | Avoid through normal-user execution and narrow service APIs |

## Proposed control measures

### 1. Process permissions and system services

- Run the GUI and file-operation worker as the current user. No root GUI, sudo, package management, raw disk writes, partitioning, formatting, filesystem repair, or ownership changes through the initial file manager.
- Use the existing UDisks2 daemon for supported mount, unmount and eject operations. Mount authorization remains with the current Polkit policy. Do not request broad privilege elevation or change system policies to make an operation succeed. [UDisks2 authorization documentation](https://storaged.org/doc/udisks2-api/latest/udisks-polkit-actions.html)
- Treat system-owned paths as normal readable locations where permissions allow. The development build's write tests stay inside the repository, as required by AGENTS.md. A production file manager will perform explicitly requested operations in user-selected writable locations after the relevant feature has been tested and accepted.
- Keep the file manager standalone, with filesystem work in an independent worker and operation results delivered to the UI via events. A worker failure or a slow device should not block the shell's bar, notifications, or GUI event loop.

### 2. Copy, overwrite and move

- Track selected files by stable path and identity. A background refresh, sort, unplug or rename must never redirect an operation to another row. Revalidate the source and destination when the operation starts and before destructive follow-up steps.
- Copy into a uniquely named staging file in the destination directory. Commit the complete file with a same-filesystem rename after successful data and metadata transfer. Use a no-overwrite commit for new destinations, or ask the user to choose Skip, Keep Both or Replace when a destination exists. For approved replacement, preserve the old file until the staged copy is ready. Ordinary rename can overwrite an existing path and cannot atomically move across filesystems. [Linux rename and renameat2](https://man7.org/linux/man-pages/man2/renameat2.2.html)
- Decide how the operation treats symlinks, hardlinks, duplicate paths, metadata and permissions. Avoid following a link outside the intended destination during recursive work. Anchor destructive or security-sensitive operations to verified parent directories and use appropriate no-follow/relative-descriptor primitives at the audited Linux boundary. [Linux openat2 resolution controls](https://man7.org/linux/man-pages/man2/openat2.2.html)
- On disk-full, permission error, cancellation, failed close or interrupted write, preserve the original and any existing destination. Remove only staging files that belong to that operation, or report retained recoverable partial files. Verify file sizes and copy completion; for destructive cross-filesystem moves, verify contents where appropriate and confirm the source did not change during copying.
- Complete file and directory synchronization as needed before reporting a durable move and deleting the original. A successful write alone does not guarantee the bytes or new directory entry have reached storage. [Linux fsync documentation](https://man7.org/linux/man-pages/man2/fsync.2.html)
- Handle same-filesystem rename and cross-filesystem moves separately. Cut records a pending choice; Paste starts the actual move. A failed or cancelled copy must never trigger source deletion. A cross-filesystem move is a copy, commit and source removal sequence. If source removal fails after committing a destination, report both locations and preserve both copies.
- GIO supports cancellation, progress callbacks, no-follow and overwrite flags. Its basic copy API does not recursively copy a directory, and its move fallback is not a multi-file transaction. Our operation coordinator owns recursive traversal, conflict decisions, failure reporting and safe publication. [GIO copy](https://docs.gtk.org/gio/method.File.copy.html) · [GIO move](https://docs.gtk.org/gio/method.File.move.html) · [GIO copy flags](https://docs.gtk.org/gio/flags.FileCopyFlags.html)

### 3. Deletion and Trash

- Use Move to Trash for ordinary deletion, and preserve the separate permanent-delete action. Permanent deletion must identify the selected items clearly before confirmation.
- If Trash is unavailable on a removable or unsupported filesystem, report that situation and let the user choose an alternative. Never silently fall back to permanent deletion. [Freedesktop Trash specification](https://specifications.freedesktop.org/trash/latest/) · [GIO trash](https://docs.gtk.org/gio/method.File.trash.html)
- Never recursively follow a symlink or traverse an unexpectedly mounted filesystem as part of deleting a selected directory. Handle partial trash or delete failures unambiguously, with a count of completed and remaining items. Undo can later use the operation's retained original path and Trash information when recovery is possible.

### 4. Archive extraction

- Use libarchive with its secure extraction flags for absolute paths, parent-directory traversal, symlinks and no-overwrite behavior. Validate both archive entry paths and link targets. Reject unexpected special-device entries and any entry that escapes the intended extraction directory. [Libarchive extraction flags](https://github.com/libarchive/libarchive/blob/master/libarchive/archive.h)
- Extract into a new staging directory on the destination filesystem. Respect disk-space limits and bounded entry counts, provide progress and cancellation, and publish the completed extraction only after the library has reported success. An incomplete or malformed archive must not overwrite existing user files.
- Implement Extract and delete as extraction followed by archive removal only after successful completion and commit. Prefer moving the source archive to Trash when supported. Permanent removal is an explicit operation, and a failed extraction never deletes its source.

### 5. Removable drives

- Subscribe to UDisks2 events before discovery and keep the device list current. Mount eligible removable filesystems only. Respect existing mounts, encrypted-device requirements and normal permission failures.
- Associate each operation with its intended mounted volume. If a USB drive disappears, stop transfers, report errors and discard only staging data associated with that operation. Never continue writing into a directory left behind at a former mount point when the intended filesystem is no longer present.
- Refuse to force unmount or power off busy drives. Let UDisks complete normal unmount and eject operations and report failures. [UDisks2 filesystem API](https://storaged.org/doc/udisks2-api/latest/gdbus-org.freedesktop.UDisks2.Filesystem.html)

### 6. Associations and portal

- Use GIO to look up default handlers and available applications. Changing a default is an explicit user-level preference action, with no system-wide association changes. Test it first using an isolated XDG configuration in the repository.
- Keep picker selection and file operations distinct in the application model. Open/Save dialogs return only the selected paths and requested options to the calling application. The calling application performs its own document writes. Creating a folder within a chooser uses the same file-operation checks as the file manager. [FileChooser backend specification](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.impl.portal.FileChooser.html)
- Test portal requests privately, including concurrent dialogs, cancellation, invalid paths and caller disappearance. Keep the existing GTK fallback available during eventual cutover and leave other portal interfaces on their existing backends.

### 7. Mandatory passive preview security

The user agreed on 23 December 2026 that every preview surface must be treated as a hostile-input boundary. Apply the [mandatory preview security contract](DESIGN.md#mandatory-preview-security) to content identification, literal text, images, PDFs, metadata and thumbnails. Deny unsupported formats by default, isolate and restrict all untrusted parsing, enforce resource limits and forbid content execution, external resource access, application launching and mutation authority. Keep all preview capabilities disabled until their [G10 security qualification](MASTER-VALIDATION.md#preview-security-qualification-g10) is independently reviewed. Ordinary desktop-user privileges and a read-only file descriptor alone are insufficient for this boundary.

## Proposed validation sequence

1. **Contract, independent verifier and headless copy backend.** Agree the expected state and metadata policies, qualify the checker against deliberately corrupted fixtures, then build the copy engine, CLI runner and structured logging. Enumerate and mutate synthetic repository-local fixtures, including large listings, permissions, missing paths, unusual filenames and links. Compare expected and actual source and destination manifests, content hashes and metadata after operations. Check guard files. Moves follow successful copy recovery testing; Trash/configuration and other features have later separate gates.
2. **Injected failures and regressions.** Interrupt transfers before and after commit, simulate disk-full and write/close/sync failures without exhausting the actual system disk, simulate permission denial and concurrent path changes, test symlink escapes and malicious archive entries. Verify originals survive failures, retries do not silently overwrite data and results accurately reflect the outcome.
3. **Home-PC endurance and cross-filesystem tests.** Use the user-designated empty drive once its identity, mount and permitted test directory are confirmed. Run hours-long repeatable workloads with per-operation checks, full-dataset read-back, structured logs on the separate repository filesystem and recovery testing. Real write testing outside the repository requires path-specific authorization under the current PC rules. Verify removal during reads, copying and moving, remount to another device, busy unmount, read-only media and correct cleanup with appropriate disposable media.
4. **Backend review.** Review complete run evidence and remaining coverage. Resolve any integrity mismatch, unintended filesystem change or false-success result before approving backend development for frontend integration. Follow [the detailed validation and endurance plan](BACKEND-VALIDATION.md).
5. **GUI integration.** Implement the approved three-pane layout and test actual request routing, mouse/keyboard selection, conflicts, progress, cancellation, event-driven refresh and returned results. Repeat backend regressions. Keep existing shell services independent.
6. **Daily-use trial.** Demonstrate successful checks and compare source/destination hashes before enabling write features for valuable files. Test on both Arch machines, beginning with disposable copies. Preserve the existing file manager and portal fallback for rollback. Record observed results and unresolved failures in the project's verification ledger.

Each operation is accepted on its own evidence. Headless backend development and long-running tests take priority over layout and frontend work. Permanent deletion, extract-and-delete, cross-filesystem moves and automatic mounting deserve their own failure tests before regular use. The actual residual risk will be judged from those tests and the daily-use trial, rather than assumed from library selection alone.
