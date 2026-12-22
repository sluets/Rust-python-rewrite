# Upstream finding index · 22 December 2026

All 18 pinned repositories have an initial selected-patch checkpoint. The 253 unique IDs below represent documented finding groups, including related and overlapping mechanisms. The 144,483 reachable commits are the searchable inventory. The reviewed portions, source links and proposed qualification requirements are in the component records. No gate is closed by the index.

## Current qualification priorities

- G0/G1: start with AR01–16 and the existing fixture definitions. Review independent error propagation, successful short writes, source/target identity, original descriptor sync and close, output publication, cleanup ownership and bounded resources. COSMIC Files UP-COS001/003/005/006 directly corroborate these needs. Use the existing [rsync](RSYNC-COVERAGE.md), [GIO](GIO-COVERAGE.md), [GVfs](GVFS-COVERAGE.md) and [KDE](KDE-COVERAGE.md) indexes for related fixture mappings.
- Later gates: carry source preservation through tree copy, link handling, conflict and move cleanup, deletion/Trash, archive extraction, provider and mount lifecycle, and asynchronous UI outcomes. Resolve overlapping mechanisms against the scenario registry before adding fixtures.
- Continue independent synthetic regression definition and review against actual implementation. Broader history, follow-up commits, linked issues and release notes remain pending.

## Rust application findings relevant to copy-v1

The following is a proposed reconciliation of the COSMIC Files and Yazi findings with the current gate. Scenario IDs use the `review:` namespace and existing executable definitions use `copy-v1:`. AR IDs are the master-plan observations/proposed regressions. Each listed requirement remains pending until the relevant fixture and fault adapter are qualified.

| Finding group | Related registered scenarios | Evidence still required |
|---|---|---|
| UP-COS001, descriptor batching | review:K04/K07; no equivalent descriptor-limit fixture identified | Confirm resource limits without losing sync/close results. Single-file resource cases belong to G1. Multi-file descriptor pressure belongs to G3. |
| UP-COS003, sync and close | review:F06, copy-v1:E02/E04, AR03/AR14 | Distinguish worker and coordinator errors, original descriptor identity and parent sync. Inject close as its own confirmed fault. Compare output after correct durable boundary. |
| UP-COS005, successful short writes | review:K04/F05 | Independently qualify the short-write adapter, bounded memory, exact bytes and remainder writes. Distinguish successful partial writes from injected failures. |
| UP-COS006, cleanup ownership | review:F08/F13, AR01/02/07/09/10/12/13 | Inject cancellation or copy failure when source changes and foreign stage entries appear. Verify original surviving bytes and both repeated recovery outcomes. Cleanup failure retains required evidence. |
| UP-COS007/010, alternate providers | review:F04/F05, F20, U11/AR16 | Current local-only copy profile refuses unsupported provider paths. Separate future provider fallback tests from G1 rejection and volume-identity checks. |
| UP-YAZ004, operation errors | review:F04/F05/F20; copy-v1:W02/W03 for worker lifecycle only | Confirm item, stage, original cause and exact terminal result, with worker exit observed independently. Unique-name policy belongs to G2. |
| UP-YAZ006, cancel versus settled state | review:F12–F15, AR01/12/13/15, copy-v1:Q01–Q03 | Confirm no surviving writer, no unauthorized cleanup, original reason retained and replay returns the historical receipt. Verify cancellation racing actual completion. |
| UP-COS002, source cleanup after destination sync | review:F06, AR03/14 | Current copy path preserves source throughout. Carry verified durable destination requirement into G6 move without granting source-removal authority in G1. |

The other Rust application findings map to later tree, link, rename, Trash, mount and UI gates in their component records. Neither alternate providers nor circular batch rename are required runtime capabilities of copy-v1. Compare overlapping cases with the [rsync coverage priorities](RSYNC-COVERAGE.md#current-qualification-priorities) when creating the executable regression definitions.

## Component catalog

### [ARK](ARK.md) · 5 findings

- UP-ARK001 — Archive conflict decisions and lifetime
- UP-ARK002 — Existing directory and file preservation
- UP-ARK003 — Whitespace in entry names
- UP-ARK004 — Archive-specific name representation
- UP-ARK005 — Progress units reflect available size evidence

### [CAJA](CAJA.md) · 10 findings

- UP-CAJA001 — Trash restore uses internal name instead of original name
- UP-CAJA002 — special characters crash Trash restore lookup
- UP-CAJA003 — safe-to-remove notification after failed eject
- UP-CAJA004 — undo bypassed delete confirmation
- UP-CAJA005 — unsuccessful creation must release owned resources once
- UP-CAJA006 — removed mount must reconcile independent of directory-object lifetime
- UP-CAJA007 — shared chosen-name move fallback mechanism
- UP-CAJA008 — queued time and zero throughput are distinct from active transfer
- UP-CAJA009 — current-directory move requires a distinct decision
- UP-CAJA010 — restore requires original path evidence

### [COSMIC-FILES](COSMIC-FILES.md) · 10 findings

- UP-COS001 — Bounded sync descriptors
- UP-COS002 — Destination persistence before source cleanup
- UP-COS003 — Sync the original descriptor and propagate sync/close failures
- UP-COS004 — Root symlink must remain an explicit object
- UP-COS005 — Full writes per asynchronous chunk
- UP-COS006 — Failed copy blocks source cleanup
- UP-COS007 — Provider-specific read fallback
- UP-COS008 — original Trash names and metadata identity
- UP-COS009 — Trash recognition requires actual storage identity
- UP-COS010 — provider failures and post-mount continuations

### [DOLPHIN](DOLPHIN.md) · 18 findings

- UP-DOL001 — clipboard state changes can block on filesystem queries
- UP-DOL002 — a rename refresh can be lost after the model already changed the name
- UP-DOL003 — actions must use the active view and current selection
- UP-DOL004 — view-owned information jobs need bounded lifetime
- UP-DOL005 — repeated Empty Trash activation can create duplicate jobs
- UP-DOL006 — clipboard disappearance and format changes invalidate previous cut state
- UP-DOL007 — paste/drop results must identify actual outputs and reach the user across views
- UP-DOL008 — repeated pane activation must be idempotent
- UP-DOL009 — repeated inline rename can duplicate callbacks or discard editing state
- UP-DOL010 — background directory scans must release jobs and model references
- UP-DOL011 — traversal must not change process-global working directory
- UP-DOL012 — directory counts and sizes must distinguish incomplete enumeration
- UP-DOL013 — selected file statistics need refresh after external changes
- UP-DOL014 — reliability fixtures must isolate configuration and observe events before startup
- UP-DOL015 — preview and folder-stat requests must stop when their consumer changes
- UP-DOL016 — duplicate queue lookup can dominate large directory views
- UP-DOL017 — cached directory count needs explicit invalidation and state
- UP-DOL018 — partial paste selection must reconcile as actual items arrive

### [GLIB-GIO](GLIB-GIO.md) · 28 findings

- UP-GIO001 — failed write followed by implicit publication on close
- UP-GIO002 — Trash metadata write failure
- UP-GIO003 — cancelling a shared inotify watch
- UP-GIO004 — move fallback follows a symlink
- UP-GIO005 — Trash cancellation status on Windows
- UP-GIO006 — long multibyte Trash names
- UP-GIO007 — Trash mount policy missing from mount metadata
- UP-GIO008 — stale errno after retrying an open
- UP-GIO009 — asynchronous completion must include close outcome and occur once
- UP-GIO010 — descriptor ownership on error paths
- UP-GIO011 — whole-file size conversion can under-read large files
- UP-GIO012 — shorter in-place write must not leave old trailing data
- UP-GIO013 — replacement data synchronization and new-file durability are distinct policy choices
- UP-GIO014 — filesystem-specific sync shortcuts failed on real configurations
- UP-GIO015 — explicit durability flags still require observable synchronization errors
- UP-GIO016 — large copy calls delay progress and cancellation
- UP-GIO017 — asynchronous stream completion must wait for both required close callbacks
- UP-GIO018 — task flags and asynchronous cancellation need a consistent state transition
- UP-GIO019 — cancellation callback cleanup and lock lifetime
- UP-GIO020 — queue overflow is not necessarily visible through the high-level monitor API
- UP-GIO021 — rename events can be incomplete or match either endpoint
- UP-GIO022 — monitor cancellation and source destruction are distinct stages
- UP-GIO023 — empty dispatch queues must preserve correct idle behavior
- UP-GIO024 — monitor API selection can introduce polling for remote files
- UP-GIO025 — Trash admission must consider later removal
- UP-GIO026 — restore information and Trash payload have separate publication boundaries
- UP-GIO027 — Trash routing depends on the containing mount
- UP-GIO028 — failed staging creation must terminate explicit replacement

### [GVFS](GVFS.md) · 24 findings

- UP-GVFS001 — unregistering one mount removes sibling mounts
- UP-GVFS002 — restore overwrites an occupied destination
- UP-GVFS003 — incorrect relative original path for volume Trash
- UP-GVFS004 — false safe-to-unplug notification
- UP-GVFS005 — callback lifetime after unmount notification
- UP-GVFS006 — malformed journal entry length causes hang
- UP-GVFS007 — Trash watcher policy differs from operation availability
- UP-GVFS008 — restored or removed payload retains the wrong desktop metadata
- UP-GVFS009 — concurrent notification subscriber changes during emission
- UP-GVFS010 — cancel and teardown can deadlock across library callbacks
- UP-GVFS011 — a disappearing drive can leave stale dependent volume objects
- UP-GVFS012 — incomplete Trash snapshots and divergent aggregate counts
- UP-GVFS013 — startup failure can leave an unusable mount present
- UP-GVFS014 — a reply may be too short to contain its claimed identity
- UP-GVFS015 — marked cancelled, replied and actually finished are different job states
- UP-GVFS016 — client disappearance, job ownership and cancellation lock order
- UP-GVFS017 — queued cancelled request can be delivered with the next operation
- UP-GVFS018 — failed backup capability and move fallback must preserve the requested policy
- UP-GVFS019 — reopening an output stream can change append/truncation policy
- UP-GVFS020 — successful open can hide an unsupported target type until write
- UP-GVFS021 — partial-response byte count is not complete object size
- UP-GVFS022 — transfer completion omitted output close
- UP-GVFS023 — signed write failure converted to an unsigned count
- UP-GVFS024 — moving watcher I/O off the dispatch thread changes ownership requirements

### [KIO](KIO.md) · 20 findings

- UP-KIO001 — removable destination flush on error or cancellation
- UP-KIO002 — path substitution during copy and replacement
- UP-KIO003 — non-overwriting rename race
- UP-KIO004 — partial deletion and stale directory state
- UP-KIO005 — merge approval affects batch scheduling
- UP-KIO006 — progress arithmetic after Skip
- UP-KIO007 — cancellation cleanup timing and ownership
- UP-KIO008 — renaming an incompatible directory name must update its descendants
- UP-KIO009 — apply-all invalid-name responses affect scheduling and accounting
- UP-KIO010 — listing-root cache item cannot provide the copied folder basename
- UP-KIO011 — skipping a directory accidentally skips similarly named siblings
- UP-KIO012 — case-only rename needs filesystem-qualified semantics
- UP-KIO013 — batch fallback requires a defined capability and result contract
- UP-KIO014 — partial batch completion and cancellation must survive result delivery failure
- UP-KIO015 — current item and completed count must remain separate
- UP-KIO016 — batch replacement requires the same object-type and preservation policy as single copy
- UP-KIO017 — batch execution order and error scope must remain explicit
- UP-KIO018 — mount discovery can block unrelated local operations
- UP-KIO019 — preservation policies cannot relax on ENOSPC or a filesystem-specific fallback
- UP-KIO020 — timing-based observation of staging can be misleading

### [LIBARCHIVE](LIBARCHIVE.md) · 9 findings

- UP-LA001 — extraction callers must enable path safety and propagate errors
- UP-LA002 — an archive entry cannot simultaneously be treated as hardlink and symlink
- UP-LA003 — huge archive entry counts overflowed an `int`
- UP-LA004 — sparse extraction to append-only descriptors must write holes
- UP-LA005 — clean end of data versus incomplete archive
- UP-LA006 — final output-close error must survive automatic disposal
- UP-LA007 — an omitted archive entry must affect terminal status
- UP-LA008 — stream capabilities and actual read/seek outcome
- UP-LA009 — sparse metadata validation before applying extent state

### [LIBFM-QT](LIBFM-QT.md) · 8 findings

- UP-LFQ001 — directory move fallback must carry explicit tree semantics
- UP-LFQ002 — drive and volume removal actions have different scope
- UP-LFQ003 — absent clipboard data under Wayland
- UP-LFQ004 — failed link replacement must not continue retrying or remove unrelated data
- UP-LFQ005 — overwrite policy cannot authorize replacing the selected source itself
- UP-LFQ006 — mutation lifetime and progress dialog lifetime are independent
- UP-LFQ007 — hidden entries remain part of the authoritative view inventory
- UP-LFQ008 — nested mount interaction loops can block volume event reconciliation

### [LIBFM](LIBFM.md) · 12 findings

- UP-LFM001 — cross-device move could delete skipped source contents
- UP-LFM002 — cut/paste failure could remove the source
- UP-LFM003 — cancellation during a single large file was under-observed
- UP-LFM004 — progress omitted bytes from the active file
- UP-LFM005 — Trash drag/drop requires move semantics
- UP-LFM006 — uncertain filesystem identity must not imply move
- UP-LFM007 — restore original-path evidence and missing parents
- UP-LFM008 — recursive deletion must distinguish the Trash root and propagate child failure
- UP-LFM009 — incomplete drop target must not authorize a mutation
- UP-LFM010 — cancelled directory listing is not damaged file information
- UP-LFM011 — operation event delivery is separate from filesystem observations
- UP-LFM012 — unsupported Trash is a separate explicit deletion request

### [NAUTILUS](NAUTILUS.md) · 21 findings

- UP-NAU001 — moving onto source or its ancestor
- UP-NAU002 — cancellation cleanup fix and subsequent revert
- UP-NAU003 — emptying volume Trash follows untrusted directory links
- UP-NAU004 — extraction callback returns outputs on failed job
- UP-NAU005 — chosen destination lost when move falls back to copy/delete
- UP-NAU006 — FAT individual file-size boundary
- UP-NAU007 — unknown capacity misreported as zero
- UP-NAU008 — recursively deleting directory to resolve file conflict
- UP-NAU009 — cancellation accidentally selects apply-to-all
- UP-NAU010 — candidate-name retry and filename length accounting
- UP-NAU011 — source read-only status incorrectly changes copied permissions
- UP-NAU012 — idle directory enumerators can block user-requested unmount
- UP-NAU013 — archive cleanup and error classification must be independently checked
- UP-NAU014 — an existing output archive does not prove successful compression
- UP-NAU015 — failure without a usable error object
- UP-NAU016 — non-window operations need an independent job lifetime
- UP-NAU017 — fallback must carry each item's actual overwrite authorization
- UP-NAU018 — device menu capability intersection and identity
- UP-NAU019 — superseded asynchronous clipboard reads
- UP-NAU020 — delayed operation results and model reordering can replace newer selection
- UP-NAU021 — batch dialog selection ownership is explicit

### [NEMO](NEMO.md) · 12 findings

- UP-NEMO001 — conflict response before dialog data is available
- UP-NEMO002 — early mount-removed event appears to indicate safe eject
- UP-NEMO003 — progress follows cached writes and stalls near completion
- UP-NEMO004 — Trash undo matches by approximate timestamp
- UP-NEMO005 — copy metadata overrides destination ownership policy
- UP-NEMO006 — fallback destination and initialized conflict policy
- UP-NEMO007 — Trash restoration must retain original name semantics
- UP-NEMO008 — local-looking path is not a verified filesystem identity
- UP-NEMO009 — filesystem-name conversion must use an explicit profile
- UP-NEMO010 — missing desktop mount-operation provider
- UP-NEMO011 — zero or unavailable capacity requires explicit state
- UP-NEMO012 — conflict display must account for incomplete metadata

### [PCMANFM-QT](PCMANFM-QT.md) · 5 findings

- UP-PCQ001 — mount failure after tab disposal
- UP-PCQ002 — bulk rename failure retains editable request state
- UP-PCQ003 — transient file notifications and filter changes can distort selection
- UP-PCQ004 — workaround reversal across application/library versions
- UP-PCQ005 — drop target geometry must match its intended action

### [RSYNC](RSYNC.md) · 35 findings

- UP-RS001 — mixed transfer errors masked by vanished-file status
- UP-RS002 — source content mutates between enumeration and transfer
- UP-RS003 — successful transfer of an appended source
- UP-RS004 — progress can finish before fsync or close fails
- UP-RS005 — cancellation between a completed write and buffer bookkeeping
- UP-RS006 — temporary-file cleanup and collision ownership
- UP-RS007 — child exit interrupts buffered output
- UP-RS008 — required mode changes versus optional metadata refusal
- UP-RS009 — restore directory permissions only after creating descendants
- UP-RS010 — hardlink dependency stalls after failed leader transfer
- UP-RS011 — logical transfer quota cannot authorize destructive setup or count physical writes
- UP-RS012 — read errors can turn into zero-filled transfer buffers
- UP-RS013 — search-only directory identity and traversal errors
- UP-RS014 — file-list read failure mistaken for end of input
- UP-RS015 — block-checksum allocation must follow transmitted width
- UP-RS016 — worker-internal cleanup and placement need their own authority contract
- UP-RS017 — descriptor leaks on empty files and failed temporary creation
- UP-RS018 — source consistency is a job contract, including later source removal
- UP-RS019 — completed transfer must not imply successful destination placement
- UP-RS020 — unreadable existing destination remains an existing object
- UP-RS021 — link target read and representation failures
- UP-RS022 — empty directory hierarchy can stall recursive scheduling
- UP-RS023 — distinct timestamp policy for links and directories
- UP-RS024 — incomplete output must never qualify as a complete copy on retry
- UP-RS025 — preserve original failure through secondary cleanup errors
- UP-RS026 — partial storage creation failure cannot acknowledge a completed transfer
- UP-RS027 — timestamp changes within the same second
- UP-RS028 — metadata operations can invalidate previously written attributes
- UP-RS029 — metadata equality and partial enumeration need independent validation
- UP-RS030 — expected destination group depends on the approved inheritance profile
- UP-RS031 — delayed deletion queue failure must remain visible
- UP-RS032 — backup preservation includes empty directories, metadata and incomplete-copy refusal
- UP-RS033 — filesystem boundaries and mount boundaries differ
- UP-RS034 — distinguish live mount identity from durable volume evidence
- UP-RS035 — distinguish regression assertions from coverage evidence

### [SOLID](SOLID.md) · 5 findings

- UP-SOL001 — Root mount versus bind mount
- UP-SOL002 — Device cache removal precedes notification
- UP-SOL003 — Network-mount accessibility and latency
- UP-SOL004 — Check completion and mutually exclusive actions
- UP-SOL005 — Media capacity change does not determine device lifecycle

### [THUNAR](THUNAR.md) · 13 findings

- UP-THU001 — byte comparison and direct-I/O verification
- UP-THU002 — interrupted-copy cleanup removes by path
- UP-THU003 — overwrite response lost across move fallback
- UP-THU004 — Trash failure offers permanent deletion
- UP-THU005 — unnecessary move-to-copy/delete fallback
- UP-THU006 — verifier failures must not compare equal as missing digests
- UP-THU007 — copy versus source-removal failure must be identifiable by item
- UP-THU008 — optional undo record must be independent of mandatory operation evidence
- UP-THU009 — restoring a nonempty tree needs explicitly qualified fallback
- UP-THU010 — repeated Trash operations require stable job/item identity
- UP-THU011 — status summaries need cancellable, immutable metadata snapshots
- UP-THU012 — intermediate-file publication and replacement policy
- UP-THU013 — successful content transfer with unsupported metadata is a separate capability outcome

### [UDISKS2](UDISKS2.md) · 10 findings

- UP-UD2-001 — mount-point name reservation had a TOCTOU race
- UP-UD2-002 — failed fstab mount could leave a stale mount-point directory
- UP-UD2-003 — cancellation of a format job could report success
- UP-UD2-004 — private mount options lacked safety defaults
- UP-UD2-005 — bounded mount name allocation and occupied mountpoint refusal
- UP-UD2-006 — cleanup completion and active device operations must be coordinated
- UP-UD2-007 — service reply and published device properties can be ordered differently
- UP-UD2-008 — power-off success does not independently prove cache persistence
- UP-UD2-009 — NVMe device graph and capacity may be incomplete during discovery
- UP-UD2-010 — mount-list sentinel and busy error interpretation

### [YAZI](YAZI.md) · 8 findings

- UP-YAZ001 — Asynchronous create and rename errors
- UP-YAZ002 — Orphaned Trash entries
- UP-YAZ003 — Ambiguous provider conflict result
- UP-YAZ004 — Per-operation error context
- UP-YAZ005 — Link identity survives metadata following
- UP-YAZ006 — cancellation acknowledgement and settled operation state
- UP-YAZ007 — bulk rename depends on an explicit operation plan
- UP-YAZ008 — directory entries retain separate link metadata
