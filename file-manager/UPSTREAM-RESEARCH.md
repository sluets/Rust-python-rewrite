# File manager upstream research

**21 December 2026 · Initial source survey.** Review mature file managers and their bug histories before implementing real filesystem operations. See [design](DESIGN.md) and [risk assessment](RISK-ASSESSMENT.md).

## Desktop coverage and source repositories

Default applications of widely used Linux desktops provide a practical way to select references. There is no reliable cross-distribution installation ranking established by this survey. GitHub stars also measure repository interest, independently of distribution installations. Linux Mint identifies Cinnamon as its most popular edition and also ships MATE and Xfce editions. [Mint editions](https://linuxmint.com/download.php)

| Desktop | Manager | Public Git source | Research priority |
|---|---|---|---|
| KDE Plasma | Dolphin | [Dolphin](https://invent.kde.org/system/dolphin), [GitHub mirror](https://github.com/KDE/dolphin), [KIO](https://github.com/KDE/kio) | Core desktop reference, asynchronous jobs, conflicts, undo, device and context-menu behavior |
| GNOME (including GNOME editions of Ubuntu and Fedora) | Files / Nautilus | [Nautilus](https://gitlab.gnome.org/GNOME/nautilus), [GitHub mirror](https://github.com/GNOME/nautilus) | Core GIO reference, file operation lifecycle, metadata, errors and undo |
| Linux Mint Cinnamon | Nemo | [Nemo](https://github.com/linuxmint/nemo) | Core GIO reference, traditional desktop features, custom actions and regressions |
| Xfce (including Mint Xfce and Xubuntu) | Thunar | [Thunar](https://gitlab.xfce.org/xfce/thunar), [GitHub mirror](https://github.com/xfce-mirror/thunar) | Core GIO reference, transfer safeguards and removable media |
| MATE (including Mint MATE) | Caja | [Caja](https://github.com/mate-desktop/caja) | Additional traditional desktop behavior and historical Nautilus-derived implementation |
| LXQt | PCManFM-Qt | [PCManFM-Qt](https://github.com/lxqt/pcmanfm-qt), [libfm-qt](https://github.com/lxqt/libfm-qt) | Additional lightweight GUI and file-management library reference |
| COSMIC / Pop!_OS | COSMIC Files | [cosmic-files](https://github.com/pop-os/cosmic-files) | Native Rust graphical file manager, task ownership, cancellation and chooser architecture |
| Terminal / keyboard-oriented desktops | Yazi | [Yazi](https://github.com/sxyazi/yazi) | Rust asynchronous tasks, selection, keyboard navigation and previews |

Nemo descended from Nautilus 3.4 and Caja descended from the earlier GNOME file manager. Compare their evolution and regressions alongside independent approaches in KIO, Thunar and the Rust projects. GNOME identifies Nautilus as its default, and Nemo identifies itself as Cinnamon's official file manager. [GNOME Files](https://apps.gnome.org/Nautilus/) · [Nemo README](https://github.com/linuxmint/nemo) · [Caja](https://github.com/mate-desktop/caja)

## Findings from the initial survey

These are observations from upstream source and issue history. A full safety audit and execution tests remain future work.

### Thunar — transfer implementation

- `thunar-transfer-job.c` implements configurable use of intermediate files during copies and optional regular-file content comparison after transfer. Its move conflict handling supports overwrite, rename and merge decisions. The rename path deliberately attempts the filesystem operation directly to avoid a race between checking existence and moving. [Transfer source](https://raw.githubusercontent.com/xfce-mirror/thunar/master/thunar/thunar-transfer-job.c)
- This is the first reference to study for our staged copy, verification, conflict handling and cancellation requirements. Follow the copy helper itself to establish how intermediate files are committed and cleaned up, and inspect operation history and transfer tests.

### Nautilus — GIO file operations

- Its file-operation job state carries progress, cancellation, skipped items, undo information and conflict decisions. Copy jobs scan the source and check the destination before starting transfers. Move jobs attempt direct moves first and identify which files require a copy-and-delete fallback. [File operations source](https://raw.githubusercontent.com/GNOME/nautilus/main/src/nautilus-file-operations.c)
- Review how destination checks, recursive operations, response to partial failure and undo interact. GIO is already available to Shell Lab, so the interface choices and error paths are directly relevant.

### Dolphin — KIO job engine

- Substantial file-operation implementation lives in KDE Frameworks KIO. Its copy job handles destination conflicts and identical-file conditions, can generate an alternate name, and obtains destination metadata before asking the user how to proceed. The job advances through pending files using completion callbacks. [KIO copy job](https://raw.githubusercontent.com/KDE/kio/master/src/core/copyjob.cpp)
- Review KIO alongside Dolphin itself, including the file-copy and delete jobs, undo manager and clipboard integration. Study [KDE Solid](https://github.com/KDE/solid) for device abstractions and [Ark](https://github.com/KDE/ark) for archive integration.

### Nemo — lessons from production bugs

- A 2026 issue documents unexpected preservation of source ownership during a copy. The report links a fix, and the reporter verified corrected permissions with a test build. This gives us a concrete regression case covering user and group ownership across transfers. [Issue #3730 and referenced fixes](https://github.com/linuxmint/nemo/issues/3730)
- Review the [Nemo source](https://github.com/linuxmint/nemo) and its [change history](https://github.com/linuxmint/nemo/blob/master/debian/changelog) for copy, trash, timestamp, mount invalidation and action-refresh fixes. Review [Nemo extensions](https://github.com/linuxmint/nemo-extensions) for contextual actions.

### Rust references

- COSMIC Files has distinct source modules for operation control and recursive traversal, device mounting, clipboard, MIME applications, archive handling, context actions and dialogs. Its [operation modules](https://github.com/pop-os/cosmic-files/tree/master/src/operation) and [source tree](https://github.com/pop-os/cosmic-files/tree/master/src) are good starting points for mapping ownership and asynchronous events to our own Rust architecture.
- Yazi documents asynchronous I/O, background task scheduling with cancellation and progress, and preview preloading. Study its [source and architecture](https://github.com/sxyazi/yazi) for responsive traversal, task scheduling, keyboard selection and preview invalidation.

## Research order before filesystem implementation

| Pass | Workflow | Primary comparisons | Evidence to collect |
|---|---|---|---|
| 1 | Copy, rename, move | Thunar, Nautilus, KIO, COSMIC Files | Exact operation sequence, staging, destination replacement, cross-filesystem fallback, metadata, sync, failure and cancellation |
| 2 | Trash, delete, undo | Nautilus, KIO, Thunar, Nemo | Trash availability, recursive deletion, links, partial success, operation history |
| 3 | Filesystem listing and monitoring | Thunar, Nautilus, COSMIC Files, Yazi | Event-driven updates, stale identities, non-UTF-8 names, large directories, concurrent changes |
| 4 | Removable media | Thunar, Nemo, Dolphin/Solid, COSMIC Files | Mount discovery, auto-mount ownership, unmount authorization, busy volumes, invalid paths after unplug |
| 5 | Clipboard, actions and application associations | Nemo, Dolphin/KIO, Thunar, COSMIC Files | Interoperable file clipboard, cut lifecycle, MIME handling, context validation, desktop application launches |
| 6 | Archive extraction | Ark, Nemo extensions, COSMIC Files, [Thunar archive plugin](https://github.com/xfce-mirror/thunar-archive-plugin) | Extraction backend, malicious paths, symlinks, conflicts, progress, failure and archive removal conditions |
| 7 | Preview and picker | Yazi, COSMIC Files, Nautilus, KIO | Cancellation and caching, file filters, dialog lifecycle, caller identity and portal contracts |

For each workflow, trace the UI action through the job coordinator and filesystem or service call. Read the error branches, cancellation paths, existing tests, issue reports, fixes and relevant dependency documentation. Record the upstream revision and exact source references used for the detailed analysis. Convert applicable regressions into synthetic local test cases, then update the risk assessment and design with concrete implementation decisions. Analyze data loss and interruption cases before enabling write operations. A successful path alone is insufficient evidence for a filesystem mutation.

The source survey does not establish that any upstream manager meets every safeguard in our risk assessment. Keep our own native GUI and existing dependency constraints. Use upstream designs to inform independent Rust implementation and check the applicable per-file license before considering any code reuse. No upstream source has been vendored, built or installed during this survey.

## Reusable backend and fork feasibility

The preferred architecture is a native Rust GUI over a mature file-operation engine, provided its API, dependencies and failure behavior pass review. The source survey identified a particularly promising additional candidate in the original PCManFM project.

| Candidate | Reuse route | Fit with current constraints |
|---|---|---|
| [LXDE libfm](https://github.com/lxde/libfm) | Use its existing C/GObject core API through a narrow Rust FFI boundary | Best direct library candidate. Upstream supports building without GTK. Requires additional dependencies that are absent locally. |
| [COSMIC Files](https://github.com/pop-os/cosmic-files) | Extract the recursive operation engine and adapt its callbacks and controller | Promising Rust fork candidate. Existing operation code depends on COSMIC/Iced types, compio and other crates. GPL-3.0-only. |
| [Yazi](https://github.com/sxyazi/yazi) | Extract or adapt filesystem and task crates | MIT-licensed Rust workspace, but scheduler depends on terminal, configuration, Lua and other Yazi components. |
| [KIO](https://api.kde.org/kio-copyjob.html) | Use public copy/move/trash jobs and their event callbacks | Mature reusable engine already installed, but relies on Qt. Would require changing the project's no-Qt constraint. |
| Nautilus, Nemo, Thunar, Caja | Extract file-job code and replace GUI interactions | GIO-based, but application-internal operation engines require refactoring and ongoing upstream maintenance. |
| GIO | Use existing library for filesystem primitives and application associations, with a small Rust job coordinator | Already available and compatible with the existing project. Application-level recursive work and recovery remain ours. |

### libfm — first library candidate

The original PCManFM core is distinct from the Qt port. Its upstream build provides `--without-gtk`, and distributions package its generic core separately. The public `FmFileOpsJob` API covers copy, move, trash, restore, delete and symlink creation. Its signals expose progress and conflict decisions; `FmJob` exposes cancellation and error responses. These are the boundaries needed to drive our native progress display and conflict dialogs. [Build configuration](https://raw.githubusercontent.com/lxde/libfm/master/configure.ac) · [File-operation API](https://raw.githubusercontent.com/lxde/libfm/master/src/job/fm-file-ops-job.h) · [Job API](https://raw.githubusercontent.com/lxde/libfm/master/src/job/fm-job.h)

The Arch package separates the core from GTK and depends on GLib, libexif, libfm-extra and menu-cache. The laptop has GLib/GIO but neither libfm, libfm-extra, menu-cache nor GVfs installed. GVfs is relevant to the library's virtual locations and remote filesystem features. The core's license and any separately licensed components need review before redistribution. [Arch package](https://archlinux.org/packages/extra/x86_64/libfm/) · [Upstream documentation](https://github.com/lxde/libfm)

Inspect transfer staging, replacement, cross-device moves, cancellation, partial failures, symlink policy, trash behavior and main-loop integration before selecting libfm. Its public API confirms reuse feasibility, while these internal behaviors determine whether it meets our safety criteria. A repository-local evaluation could proceed if all required build inputs are available within the PC's existing rules. No installation or build was performed.

### Rust extraction candidates

COSMIC's recursive operation module already has a controller, progress and asynchronous conflict callbacks, a copy/move entry point and tracking of files/directories requiring synchronization. This is a substantial head start for extracting a Rust engine. The module also imports COSMIC's futures re-export and compio, so extraction involves dependency and controller adaptation. Its inspected manifest requires Rust 1.95 and the recursive module is GPL-3.0-only. [Recursive implementation](https://raw.githubusercontent.com/pop-os/cosmic-files/master/src/operation/recursive.rs) · [Manifest](https://raw.githubusercontent.com/pop-os/cosmic-files/master/Cargo.toml)

Yazi's workspace exposes `yazi-fs` and `yazi-scheduler`, under an MIT license. The inspected scheduler manifest depends on `yazi-term`, Lua and several other workspace crates. The current inspected workspace requires Rust 1.100.1. Both latest inspected Rust candidates therefore require investigation of compatible historical revisions or an explicitly approved toolchain change. Shell Lab currently pins Rust 1.90.0. [Yazi filesystem manifest](https://raw.githubusercontent.com/sxyazi/yazi/main/yazi-fs/Cargo.toml) · [Scheduler manifest](https://raw.githubusercontent.com/sxyazi/yazi/main/yazi-scheduler/Cargo.toml) · [Workspace manifest](https://raw.githubusercontent.com/sxyazi/yazi/main/Cargo.toml)

### Proposed selection process

1. Prioritize a source-level review of libfm and the COSMIC recursive engine, comparing their failure paths against the risk assessment.
2. Establish the minimum dependency and license requirements for a repository-local integration. Check compatible pinned versions and available build tools before choosing a library or fork.
3. If a candidate fits, evaluate the backend through a small isolated harness using synthetic repository-local files. Verify data preservation, cancellation and conflict behavior before connecting the GUI. Confirm it can communicate operation events and user decisions through our native UI.
4. Keep the existing GIO plan as a viable fallback if the additional dependency or extraction cost outweighs the reuse benefit. Continue to use UDisks2, libarchive and the native Wayland frontend as appropriate.

Reusing an upstream engine could remove much of the implementation work for transfer jobs and reduce maintenance of filesystem edge cases. The native GUI, portable clipboard, device integration, previews, and system file picker remain application integration work. A reduction in development iterations cannot be estimated reliably until the backend is evaluated.

## Local libfm 1.4.1 evaluation — 21 December 2026

### Source and dependencies

- Cloned [libfm release 1.4.1](https://github.com/lxde/libfm/tree/1.4.1) at commit `7e575d13fcf0532fc181fc26391ad6fd7717ed66` into `file-manager/.upstream/libfm/`. This directory, package archives, runtime files and test fixtures are excluded from Git by `.gitignore`. The upstream checkout is unmodified.
- Downloaded the Arch binary package archives `libfm-1.4.1-1`, `libfm-extra-1.4.1-1`, `menu-cache-1.1.1-2` and `libexif-0.6.26-1` from the Arch Linux Archive. Verified their detached signatures against the locally supplied Arch public keyring and extracted their `usr` trees under `file-manager/.upstream/runtime/`. No package installation or system configuration changes were performed.
- The packaged core `libfm.so` resolves its shared-library dependencies with a repository-local library path. Its direct dependencies are menu-cache, libexif, GIO, GObject, GLib and libc. Dynamic dependency inspection resolved no GTK or Qt libraries.
- Built a small C API probe with the existing GCC and GLib headers against the extracted Arch library. This verifies that the published binary can be linked and used locally. Building libfm from its cloned source is still unverified; intltool and Vala are unavailable locally, although the latter can be avoided with the upstream build option to disable legacy actions.

### Source inspection

| Area | Finding |
|---|---|
| `src/job/fm-job.c` | Background job execution and main-context callbacks are implemented. The asynchronous finished signal indicates job completion, including jobs with errors. A caller must retain errors and cancellation separately. |
| `src/job/fm-file-ops-job-xfer.c` | Recursively enumerates directories without following final symlink components, checks identical move paths and destination subdirectory paths, delegates file copying/moving to GIO, tracks progress and exposes skip, rename and overwrite choices. |
| Cross-filesystem move | Compares filesystem identity, then copies and removes source entries after individual successful copies. The complete tree is not a transaction. Source removal is suppressed for a skipped file or unsuccessful copy. |
| Replacement and disk-full errors | Uses GIO overwrite flags. The transfer code explicitly attempts to delete the destination on a no-space error. It has no independent staging or identity check at that cleanup point. Test this against GIO's actual replacement behavior with an existing destination before enabling overwrite. The transfer source contains no explicit file synchronization or content verification step. |
| Error reporting | Some move error paths retain a true return value. The published-library probe reproduced this with an invalid destination, so the wrapper must preserve error/cancellation state rather than treating the return value as authoritative. |
| `src/job/fm-file-ops-job-delete.c` | Recursive deletion and Trash are implemented separately. Unsupported Trash items are reported through job object data; the GTK frontend normally asks whether they should be deleted instead. A native frontend must handle that result explicitly. Review mount-boundary and symlink-race behavior before enabling recursive deletion. |
| `src/base/fm-archiver.c` | Archive actions dispatch to external applications configured in `archivers.list`. The standalone package does not provide a complete archive extraction engine. Retain the planned libarchive integration. |

Upstream source references are pinned to the [transfer implementation](https://github.com/lxde/libfm/blob/7e575d13fcf0532fc181fc26391ad6fd7717ed66/src/job/fm-file-ops-job-xfer.c), [job implementation](https://github.com/lxde/libfm/blob/7e575d13fcf0532fc181fc26391ad6fd7717ed66/src/job/fm-job.c) and [deletion implementation](https://github.com/lxde/libfm/blob/7e575d13fcf0532fc181fc26391ad6fd7717ed66/src/job/fm-file-ops-job-delete.c).

### Executed checks

All mutations in the probe were confined to synthetic fixtures within the ignored research directory. XDG config, data, cache and runtime paths and temporary paths were local to that directory. Used the local GIO backend and disabled access to the existing session D-Bus for the probe. The library reported version 1.4.1 and issued a benign warning that the user's Templates directory was missing.

| Test | Observed result |
|---|---|
| Recursive folder copy with nested file and symlink | Passed directory comparison without dereferencing symlinks. Progress callbacks observed. |
| Skip existing directory conflict | Passed. Existing destination content preserved. |
| Same-filesystem folder move | Passed. Source removed, destination content and symlink present. |
| Cancel existing-file copy conflict | Passed. Source and old destination bytes preserved. Job returned false and cancellation was reported. |
| Approved file replacement | Passed. Destination bytes matched source. |
| Copy into missing destination directory | Passed error-handling check. Source remained present and error/cancellation were reported. |
| Move into a regular file as destination directory | Both original files remained unchanged. Job reported an error and cancellation, but returned true. The probe rejected the combined result. |

The probe used synchronous file-operation calls to establish the library boundary. It did not test the asynchronous GUI integration, cross-filesystem moves, removal during transfer, permanent deletion, Trash, disk-full overwrite, concurrent destination changes, archive extraction, or crash durability. No real files or removable drives were mutated. This is preliminary evidence of practical backend reuse, with disk-full cleanup and reliable operation-result reporting as two priority follow-up areas. Keep libfm as the leading candidate pending those checks.

## Failure-injection follow-up — 21 December 2026

**Confirmed data-loss cases in direct overwrite, and ambiguous completion reporting.** The tests used the same signed libfm 1.4.1 binary and installed GLib/GIO 2.90.2. The local probe was extended to capture synchronous results, asynchronous completion and cancellation signals, conflict responses and errors. A repository-local `LD_PRELOAD` test library injected `ENOSPC` into the actual libc calls used by GIO, restricted to synthetic destination directories. No actual filesystem was filled, mounted or unmounted. The upstream library and its source checkout were unchanged.

### Disk-full behavior

Two important failure boundaries were reproduced. First, a write-capable open of an existing destination returned `ENOSPC` before modification. Second, the data-transfer call `copy_file_range` returned `ENOSPC` after GIO opened the destination; the test disabled reflink for that destination to reach the copy path. The first test isolates libfm's cleanup, and the second also exercises GIO's replacement behavior. Fresh synthetic files with distinct old/new contents were used in every case, and all source files were verified unchanged.

| Fault | Direct GIO | libfm with Continue | libfm with Abort |
|---|---|---|---|
| Existing destination open fails before modification | Copy fails, old destination preserved | Copy fails, old destination deleted | Copy fails, old destination preserved |
| Data transfer fails after destination open | Copy fails, destination becomes zero bytes | Copy fails, destination deleted | Copy fails, destination becomes zero bytes |
| Temporary replacement creation fails, then data transfer fails | Copy fails, destination becomes zero bytes | Copy fails, destination deleted | Copy fails, destination becomes zero bytes |

The temporary-file-creation failure by itself triggered a fallback and the copy succeeded in this environment. That fallback is another reason to avoid relying on GIO's internal replacement strategy as a preservation guarantee.

The libfm failure path calls `g_file_delete` on the target following a no-space error and does not establish whether the job created or modified that file. In the Continue case the cancellable remains active and the delete removes the original destination, even when GIO left it intact. The packaged PCManFM/libfm GTK progress handler ordinarily returns Continue for such errors. In the Abort case the cancellation prevents the subsequent deletion in the tested local backend, but does not restore bytes GIO has already truncated. The same deletion branch remains in the upstream master source inspected during this follow-up. [Pinned transfer source](https://github.com/lxde/libfm/blob/7e575d13fcf0532fc181fc26391ad6fd7717ed66/src/job/fm-file-ops-job-xfer.c#L440-L461) · [Pinned GTK error handler](https://github.com/lxde/libfm/blob/7e575d13fcf0532fc181fc26391ad6fd7717ed66/src/gtk/fm-progress-dlg.c#L100-L147) · [Current upstream source](https://github.com/lxde/libfm/blob/master/src/job/fm-file-ops-job-xfer.c)

Removing the unconditional cleanup would address the first defect. A complete solution also needs explicit staging, because the second defect is reproducible with the directly called GIO API. A default Abort response is useful, but insufficient for safe direct replacement.

### Operation-result reporting

The same invalid move destination was exercised through synchronous and asynchronous jobs. The destination was a synthetic regular file where a directory was required. Both original files were preserved in all attempts.

| Operation | Return or startup result | Error | Cancelled signal | Finished signal | Observed progress |
|---|---|---|---|---|---|
| Sync move, Continue on error | True | Yes | No | Yes | 100% |
| Async move, Continue on error | Started | Yes | No | Yes | 100% |
| Sync move, Abort on error | True | Yes | Yes | No | Below 100% |
| Async move, Abort on error | Started | Yes | Yes | Yes | Below 100% |
| Async copy, successful | Started | No | No | Yes | 100% |
| Async copy, Skip conflict | Started | No | No | Yes | 100% |
| Async copy, Cancel conflict | Started | No | Yes | Yes | Below 100% |

The move routine initializes its success return to true and leaves it unchanged on some error paths. The asynchronous job engine signals completion even after cancellation, and progress also accounts for skipped or failed files. The wide range of outcomes is manageable through an adapter that keeps the error events, cancellation, explicit conflict decisions and independently verified completion of selected items. A terminal notification from the job engine should be treated as the end of execution. A copy or move is successful only if the application's expected output exists, the corresponding source state is correct, and there are no unresolved errors. [Pinned move source](https://github.com/lxde/libfm/blob/7e575d13fcf0532fc181fc26391ad6fd7717ed66/src/job/fm-file-ops-job-xfer.c#L490-L673) · [Pinned async completion source](https://github.com/lxde/libfm/blob/7e575d13fcf0532fc181fc26391ad6fd7717ed66/src/job/fm-job.c#L561-L582)

### Tested containment of failed copies

The probe copied the source into a unique staging directory inside the destination's directory. The existing destination was outside the job's write paths. Both injected data-transfer failures (Continue and Abort) preserved the original source and destination bytes. Continue removed the failed staged file, while Abort left a zero-byte staged file. With injection disabled, the staged copy matched the source, and an explicit same-filesystem replacement via `os.replace` published the completed file. The old destination was intact until that publication step.

This experiment validates the core of the proposed staging strategy for these specific failures. Production code still needs controlled naming, verified directory/file identity, no-overwrite publication for new names, metadata and synchronization checks, safe cleanup and cross-filesystem move recovery. Existing destination files should never be passed to libfm/GIO copy as overwrite targets. Cross-filesystem moves should use staged copy and checked publication before source removal, because libfm's native move fallback removes successful source entries during the transfer.

### Decision for backend design

libfm remains a candidate for enumeration, file metadata, recursive transfer into owned staging locations, conflict/progress plumbing and other supported features. Direct overwrite and cross-filesystem move through unmodified libfm are unacceptable under the documented data-preservation requirements. A Rust operation coordinator should own staging, verified publication, operation results and destructive follow-up steps. Keep comparing Thunar's intermediate-file and verification implementation before choosing how much libfm logic to retain. No production integration has been written, and no crash durability, real disk-full, mount-removal or cross-filesystem write tests have been performed.

Local reproducibility artifacts remain under `file-manager/.upstream/`: `probe.c`, `no-space.c`, compiled test binaries and `fixture.*` directories. The source checkout is still clean at the pinned release. These artifacts are ignored by Git.

## Backend selection — 21 December 2026

The user asked to choose the best available approach without maintaining patches to an upstream file manager. The demonstrated libfm failure cases make it unsuitable as the primary transfer engine. Reusing Thunar is also unappealing for this requirement: its current partial-file helper explicitly deletes the existing destination before transferring the replacement. Its job engine is internal to the GTK application. [Thunar transfer helper](https://github.com/xfce-mirror/thunar/blob/master/thunar/thunar-gio-extensions.c)

### Preferred architecture: unmodified rsync for file transfers

Rsync is a standalone, maintained transfer utility that normally writes a temporary file on the destination filesystem and publishes it after receipt. It verifies reconstructed transfer contents using a negotiated checksum, supports recursive copies, symlinks, metadata, progress, cancellation through process signals, meaningful exit codes and an option to synchronize completed files. Its checksum checks transfer integrity; separate read-back verification and directory synchronization may still be required for our cross-filesystem move policy. [Official rsync manual](https://download.samba.org/pub/rsync/rsync.1.html)

Use its ordinary local file-copy interface with explicit arguments from a Rust worker, rather than modifying rsync source or invoking a shell command string. Choose and test metadata flags, limit special file handling, and avoid destructive synchronization options, in-place writes, automatic source removal and scratch directories on different filesystems. Use absolute local paths to avoid remote-path interpretation. The application owns conflict decisions, selection identity, staging where required by the operation, publication and source deletion after checked cross-volume transfers. A successful exit is necessary for a successful operation and progress output alone cannot establish success.

Retain GIO for metadata, associations, launching, monitoring and Trash, native filesystem rename for same-filesystem moves, UDisks2 for device operations, libarchive for archive operations and the existing Rust GUI. This design requires application integration, but avoids maintaining a patched file manager or implementing the copy data path ourselves.

### Local comparison

Downloaded and signature-verified the Arch `rsync-3.5.2-3-x86_64` package, extracted only its executable under `file-manager/.upstream/rsync-runtime/`, and verified that all shared-library dependencies are already available on this laptop. No package was installed. The tested binary reported `3.5.2-g41bbd895`. All test writes and injected faults were limited to synthetic files in the ignored research directory. Used ordinary local `-rlpt` copying, `--fsync`, `--ignore-times` for forced replacement, and progress output as appropriate. No destructive synchronization options were used.

| Test | Observed rsync result |
|---|---|
| Recursive copy, nested file and symlink | Success; recursive comparison matched. |
| Approved replacement | Success; destination matched source. |
| Injected `ENOSPC` during replacement write | Exit 11; old destination and source preserved, temporary file cleaned up. |
| Injected `EIO` during `fsync` of replacement | Exit 11; old destination and source preserved. |
| Interrupted bandwidth-limited replacement | Interrupted with SIGINT (timeout wrapper exit 124); old destination preserved. |
| Invalid destination, regular file in place of directory | Exit 3; existing file preserved. |
| Copy into unique staging directory | Success; staged destination matched source. |

Rsync printed 100% during the failed write test, reinforcing the need to check process completion. It did return an explicit error and nonzero status, unlike the ambiguous libfm move return. These tests establish useful preliminary evidence for the choice, with cross-filesystem moves, directory merge conflicts, metadata policies, removable media interruptions and crash durability still awaiting validation. Rsync's default publication is per file, so a directory tree is not an indivisible transaction. The application's staging and commit rules remain relevant.

**Selection:** use rsync as the preferred transfer engine for the standalone file manager, subject to the remaining failure and integration tests. Keep the prior libfm checkout and observations for reference. No upstream patches, system installations or production code changes were made.

## Public upstream testing practices

Reviewed 22 December 2026. Public test sources and release records show how mature projects approach regression testing and release qualification.

| Project | Observed practice | Application to Shell Lab |
|---|---|---|
| KDE Dolphin / KIO | Parameterized transfer tests, existing-name conflicts, simulated user decisions, cross-partition moves and progress accounting during 200-file jobs. [KIO job tests](https://github.com/KDE/kio/blob/master/autotests/jobtest.cpp) | G2 conflict decisions, G6 move cases and G10 progress checks against completed items |
| GNOME Nautilus | Headless and display test suites in CI, coverage reports and alpha/beta/release-candidate iterations. Release notes document fixes in archive cancellation, cross-volume conflicts, FAT names and enumeration. [CI configuration](https://github.com/GNOME/nautilus/blob/main/.gitlab-ci.yml) · [Release history](https://github.com/GNOME/nautilus/blob/main/NEWS) | G1 onward headless regressions, G8 archive cancellation and G10 isolated UI tests |
| Ubuntu Nautilus package | Manual acceptance checks for creation, rename, move, Trash and restore. [Desktop test plan](https://ubuntu.com/project/docs/maintainers/test-plans/desktop-team/Nautilus/) | G10 end-to-end release checklist using the actual GUI |
| GLib/GIO | Asynchronous file operations, cancellation, monitoring and symbolic-link replacement regressions. [File tests](https://github.com/GNOME/glib/blob/main/gio/tests/file.c) | G0 adapter qualification, G4 link behavior and G9–G10 event handling |
| rsync | Disposable filesystem and mount fixtures, capacity exhaustion, metadata and path tests, version/platform matrices, optional memory instrumentation and release-archive qualification. [Test documentation](https://rsync.samba.org/ftp/unpacked/rsync/testsuite/) · [Test runner](https://github.com/RsyncProject/rsync/blob/master/runtests.py) | G0 checker and transfer qualification, G1 storage and resource errors, G4 filesystem profiles and release-package testing |

These sources describe publicly visible tests. They do not establish a universal minimum copy count, soak duration or complete account of the projects' internal release testing. The proposed Shell Lab durations are local engineering targets. Review the specific upstream version used by the backend before running its tests or translating cases. Record the upstream revision and equivalent local fixture ID, including any differences in our expected preservation policy. Existing PC restrictions apply to all upstream test runs.

## Historical defect review

Agreed 22 December 2026. Review public upstream development history before expanding copy-v1. Use the accumulated experience of mature file managers and their dependencies to discover additional failure scenarios, then convert applicable findings into independently verified regression cases. Repeat the review during maintenance after release.

### Source inventory

| Project | Areas to investigate |
|---|---|
| Dolphin / KIO | Transfer, publication, conflict decisions, progress and cross-volume moves |
| Nautilus | File operations, concurrent changes, Trash, archives and device handling |
| Thunar | Transfer, cancellation, removable media and directory watches |
| Nemo / Caja | Historical filesystem regressions, including defects inherited from shared code |
| PCManFM / libfm | Error propagation, preservation and false-success cases |
| rsync | Short I/O, disk space, transfer errors, temporary files, metadata and security |
| GLib / GIO / GVfs | Filesystem API behavior, asynchronous cancellation, monitoring and remote filesystem failures |
| UDisks2 | Mount identity, disappearance, unmount failures and reconnect |
| libarchive | Path containment, malformed entries, extraction resource limits and corruption |
| PCManFM-Qt / libfm-qt | Qt-port operation integration, selection, conflicts and cancellation |
| COSMIC Files | Rust operation ownership, recursive copy, cancellation and extraction |
| Yazi | Rust task scheduling, filesystem operations, selection and previews |
| Solid | Device identity, mount lifecycle and asynchronous events |
| Ark | Archive extraction, containment, partial failure and job lifecycle |

Use the existing repository links in this document as a starting point. Identify the canonical repositories, issue trackers, release archives and public security advisory sources for each component. Record the actual source and revision or release range reviewed. Inspect commit messages, patches, tests introduced with fixes, linked issues, merge requests, reversions, follow-up fixes and release notes. Include open reports and older fixed bugs, and inspect implementation changes around relevant paths even when commit messages lack bug-related keywords.

### Review method and coverage

1. Enumerate available history and public issue records. Record inaccessible histories, missing linked issues, archived trackers and unreviewed ranges. Distinguish the history indexed by an automated search from patches and issue descriptions actually reviewed.
2. Search by operation, filesystem capability, syscall, error, security concern and failure mechanism. Prioritize data loss, corruption, false success and containment, then resource and responsiveness failures. Review copy-v1 mechanisms first and retain discoveries for later gates.
3. Trace each candidate from its triggering conditions through the defect, fix and any regression test. Assess applicability against the current Shell Lab protocol and supported dependency versions. Retain open or disputed reports with their uncertainty.
4. Deduplicate by failure mechanism and expected invariant, including shared bugs across forks and dependency layers. Keep all corroborating references. Compare each applicable finding against the existing 272-scenario index, AR cases and registered fixtures. An apparently equivalent existing fixture must demonstrate the same triggering condition and expected post-state before claiming coverage.
5. For a new or incomplete case, assign a stable review ID, gate, severity and precise coverage requirement. Specify source and destination manifests, fault schedule, expected verdict and inventory, independent fault evidence and recovery checks where relevant. Build the executable fixture in the owning gate, reproducing the triggering behavior with synthetic data. Use repository-local or already authorized test storage. Record the actual outcomes once run.
6. Record review progress and source gaps. A keyword match, upstream fix or green soak alone provides no local regression pass. Investigate the most consequential applicable findings before G1 closure and resolve blocking regressions before the corresponding feature is enabled.

### Finding record

Keep compact, reviewable records in the repository with these fields.

| Field | Content |
|---|---|
| Review ID and sources | Stable ID, project, commit hash, issue/advisory identifier, links and reviewed upstream version |
| Mechanism | Preconditions, actions, actual failure, fix and relevant invariant |
| Applicability | Current scope, later gate, excluded feature, or unresolved applicability with reason |
| Risk and coverage | Severity, existing scenario and fixture IDs, missing variant or new fixture requirement |
| Evidence | Independently expected inventory and verdict, reproduction recipe, actual test revision and result when available |

Maintain a per-project reviewed-range checkpoint so subsequent passes can resume and include newly published fixes. Keep raw clones, downloaded material and generated indexes in ignored repository-local storage. Commit concise findings, source references and test definitions. Respect existing no-install and repository-only write rules, public access limits and upstream licenses. Paraphrase issue descriptions and create independent synthetic fixtures.

### Continuing review after release

Follow the [maintenance plan](MAINTENANCE.md) for review cadence, candidate qualification and version promotion.

Periodically inspect new upstream releases, security advisories and defect fixes, and revisit relevant history when adding a feature or changing a dependency. Turn each applicable newly discovered defect into a regression and run the affected qualification checks. Preserve diagnostics for unexpected production operation outcomes, with bounded storage and no file contents or unnecessary private paths. Maintain performance baselines and repeat seeded workloads after relevant backend, dependency or filesystem changes. Prioritize changes based on actual defects, coverage gaps, measured regressions and user needs.

The [retrieved source inventory](upstream-defects/INVENTORY.md) records all 18 repository HEADs and 144,483 reachable commits. The [rsync coverage index](upstream-defects/RSYNC-COVERAGE.md) consolidates 35 findings, and the [KDE coverage index](upstream-defects/KDE-COVERAGE.md) consolidates 20 KIO and 18 Dolphin findings. The [GLib/GIO coverage index](upstream-defects/GIO-COVERAGE.md) consolidates its 28 findings across six patch review checkpoints, including the Windows-specific exclusion. The [GVfs coverage index](upstream-defects/GVFS-COVERAGE.md) consolidates 24 findings across 30 reviewed patches, including the 24 additional patches inspected on the home PC. All 18 repositories now have initial selected-patch checkpoints and the [finding index](upstream-defects/FINDING-INDEX.md) catalogs 253 unique IDs. Continue mapping the outstanding G0/G1 variants to independently qualified fixtures and reviewing relevant histories. See the [session handoff and progress ledger](upstream-defects/README.md#resume--session-handoff-22-december-2026) for the next steps. Broader source and issue review remains open, and the proposed regressions still require local qualification.
