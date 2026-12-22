# File manager backend validation and endurance plan

**22 December 2026 · Copy-v1 qualification remains open.** See the [master validation plan](MASTER-VALIDATION.md) for the independent review, regression requirements and scenario index. The earlier 48-case result covers only the registered suite and has outstanding fault evidence gaps.

**21 December 2026 · User-directed backend-first development.** Build and validate the real filesystem engine through an independent command-line test interface before enabling real GUI operations. After research, isolated native GUI development may overlap qualification under the [readiness rule](MASTER-VALIDATION.md#integration-and-release-readiness). The user has an empty drive on the home PC that can be used for extended, dedicated testing. See [design](DESIGN.md), [risk assessment](RISK-ASSESSMENT.md) and [upstream research](UPSTREAM-RESEARCH.md).

## Objective

The same operation engine that will eventually serve the GUI must be exercised by the test harness. Every successful operation must produce its expected filesystem state, and every failed, skipped or cancelled operation must preserve all data that it was not explicitly authorized to change. The acceptance target is zero unexplained integrity mismatches, unintended changes, false-success reports or unrecovered operation-owned artifacts across the agreed test workloads. Duration and operation counts demonstrate the amount of coverage achieved. They cannot establish a mathematical guarantee of all future filesystem behavior.

Keep the backend independent of the display server, native renderer, file-manager window and resident shell. Use the currently selected unmodified rsync engine for transfers, native filesystem primitives for same-filesystem publication and rename, GIO for desktop-associated filesystem functions, UDisks2 and libarchive for their respective workflows. The backend must provide the same typed requests, decisions, progress events and terminal results in test and production paths. See [backend selection](UPSTREAM-RESEARCH.md#backend-selection--21-december-2026).

First agree the [backend operation contract](BACKEND-CONTRACT.md) and the narrower [single-file copy milestone](COPY-MILESTONE.md), including the [structured oracle fixtures](fixtures/copy-v1.json), metadata profiles, exact post-state cases, per-item outcomes, journal persistence and deterministic fault boundaries. The first implementation milestone covers one regular file copied to an absent name only. Add conflicts, directories, links, metadata and safe replacement through separate validation gates. Same-filesystem and cross-filesystem moves follow the complete copy/recovery gate. Trash, permanent deletion, archive actions and device integration have their own later fault matrices.

## Proposed components

- **Operation engine.** Accept explicit source/destination identities, operation type and conflict policy. Handle operation-owned staging, transfer invocation, checks, commit, source removal where required, cancellation, and recovery. Report per-item results as well as an overall result. Capture the transfer worker's exit status, errors and cancellation state. Never interpret progress alone as completion.
- **Durable operation journal and worker supervisor.** Persist intent and completion at each destructive transition, track identities of owned staging/recovery objects and reconcile actual state after a crash. Track the entire worker process group, including the coordinator-only hard-kill and spawn race. Verify worker termination before recovery. Detailed state transitions and recovery rules are in the [contract](BACKEND-CONTRACT.md#persistent-operation-journal-and-worker-ownership).
- **Headless runner.** Invoke the actual operation engine, supply deterministic conflict responses, and drive individual jobs, repeatable workloads and concurrent jobs. Provide explicit parameters for fixture roots, seed, duration, operation count and workload. Return a nonzero status if a verification or invariant fails. Permit a failed scenario to be replayed individually.
- **Independent verifier.** Generate and record expected content and filesystem state before the operation. Read actual files afterward with a separate verification path. Compare complete expected inventories, content hashes, metadata and source/destination outcomes. The verifier must not accept an engine-reported success as proof of success.
- **Fault controls.** Introduce deterministic failures at selected operation stages, plus targeted failures in the filesystem/transfer boundary. Arm fault injection for a specific test operation or path. Repeat tests with injection disabled to establish normal behavior. Keep test-only controls separate from production request inputs.
- **Run supervisor.** Track progress, elapsed time, throughput, open resources and test budget. Stop scheduling new work on an integrity failure, retain the offending fixture and logs, and record the exact case for replay. A restartable run may continue after a deliberate interruption when the scenario calls for recovery testing.

## Test storage and isolation

### Laptop development

Use dedicated writeable fixtures inside the repository. Generate all test data locally. Existing upstream experiments remain in `file-manager/.upstream/`. Backend test outputs and generated datasets should be ignored by Git (for example under `target/file-manager-tests/`). Keep test definitions, seed manifests or compact reproducer specifications and Markdown result summaries in Git. No installations or writes outside the repository are needed for this stage.

### Home PC dedicated drive

Use the empty drive the user has designated for endurance testing. Before the first real write, identify and confirm the specific filesystem/volume, device identity, mount path, capacity and its relationship to the system disks. Record the actual device and filesystem identity in the test configuration. Obtain the necessary path-specific authorization for the existing repository-only write rule, including any additional dedicated test volume needed for cross-filesystem transfers. Do not infer permission for another disk, format a disk or use raw block writes. The test harness should refuse a missing, changed or unexpected mount identity, including a mount point that resolves to an underlying system directory after removal.

Generate fixtures and guard files in a run-owned test directory on that drive. Use the repository-local synthetic dataset as the other filesystem for initial cross-filesystem tests. Keep logs on the repository's separate filesystem so disk-full, disconnection and recovery events on the test drive remain observable. Test cleanup only within the identified test fixture directories. Keep guard-file hashes outside the test run's mutation scope and check them after failures and at the end of each run.

Trash on a separate volume can use a volume-root Trash location outside the fixture tree. Test it first in a private virtual filesystem; any real-volume Trash test must expressly include the actual volume-root Trash location in its permitted test setup. Verify the paths created by the underlying implementation. Restrict synthetic Trash entries to individually accounted test items.

### Disposable virtual disks for destructive cases

Reserve a throwaway VM with separate small virtual disks for ENOSPC, abrupt virtual power-off, forced detach/remount, filesystem format changes and exFAT/NTFS capability testing. Keep the host repository and physical disks outside the guest's write targets, with logs captured by the host or a separate virtual disk. Take snapshots or recreate the virtual test volumes to ensure a deterministic starting state. A guest power cut exercises the storage stack's simulated crash behavior; actual home hardware endurance remains separate. QEMU/VM tools are not presently installed on the laptop. Check the home PC's existing virtualisation capability before arranging this environment. No installation has been performed or authorized under the current PC rules. If no VM is available, run the safe local injection cases and explicitly mark the destructive virtual-disk scenarios pending.

### Capacity budgets

Every run must specify maximum cumulative attempted logical transfer bytes, maximum simultaneously reserved staging bytes, maximum live fixture size, maximum operation count, duration and a minimum free-space reserve for the test and log filesystems. Preflight all reservations, including concurrent jobs and worst-case non-sparse expansion; reject jobs exceeding the remaining budget. Charge attempted transfer bytes even on failure and reserve enough space for retained recovery copies. Logical-byte budgeting bounds application work and is separate from physical device-write measurements and wear. Local smoke runs should start with small fixtures, for example a 256 MiB live-data limit, 128 MiB staging limit and 2 GiB cumulative logical transfer budget. Determine home-drive budgets after measuring real capacity; reserve at least the greater of 10% free space or a user-selected absolute floor for normal endurance, and at least 1 GiB in the log filesystem before beginning a run. Stop scheduling new work on threshold breach and retain enough space for journal and terminal evidence. Designed ENOSPC tests deliberately override only the test-volume free-space reserve in the isolated VM, within the configured disposable volume, never the log/system reserve. Record actual limits and remaining capacity in the run header and verdicts.

## Independent integrity checks

Create a manifest before each test case with the expected path set and file type, source and existing destination content hashes, file lengths and relevant metadata. A deterministic generator using a recorded seed permits an independent reconstruction of the intended contents. Use SHA-256 for data integrity checks. Store path names unambiguously, including non-UTF-8 names through a lossless encoded field. For symlinks record the link target, and for hardlinks verify relationships according to the chosen copy policy. Record permissions, timestamps at supported precision, ownership policy, extended attributes, ACLs and sparse-file expectations where relevant and supported by the two filesystems. Canonically serialize the manifest (lossless byte-path order, explicit types and unambiguous field encoding) and hash it with SHA-256 as the expected tree digest. The pre-operation manifest plus independently specified operation/fault outcome determines expected post-state. Never construct the oracle by accepting post-operation contents or results reported by the backend.

After each operation:

1. Enumerate the actual source and destination trees, including hidden entries and unexpected staging files. Compare all relevant paths and types with the expected manifest.
2. Independently read and hash all newly created or changed regular files. Compare the hashes and sizes with the expected content. Check old destination and source hashes where they must survive. For moves, verify source removal only for successfully committed items. For failed or cancelled moves, verify the expected retained files and explicitly account for any completed items.
3. Check that unrelated entries and canaries retain their expected contents and types. Verify allowed metadata changes and detect unexpected overwrites, duplicates, missing files and stale partial outputs.
4. Verify the expected result classification against the actual operation events and filesystem state. Intentional skip, cancellation, failure, partial completion and complete success must be distinguishable. A known failure is a passing test only when the required state and result classification both match.
5. At batch boundaries, rehash the complete mutable dataset and guard files, including unchanged files. At the end of a run, verify the complete inventory against the independently maintained expected state. Immediate hashing may read from the page cache, and is a logical integrity check rather than proof of physical persistence. Require file and directory sync checks, a clean test-drive unmount/remount and a full independent rehash after remount for home-run acceptance. In the VM also perform controlled abrupt power loss and recovery. A cache hit, clean remount or utility exit code alone does not prove storage hardware honored a flush.

Use both highly compressible data and deterministic pseudorandom data to exercise different allocation behavior. Include empty files, small files, large files and trees, repeated names, long paths, spaces and unusual bytes, nested directories, dotfiles, sparse files, permissions, links and files changing during transfer. Larger-than-memory workloads should be included where capacity permits. Measure bytes actually allocated as well as logical bytes when evaluating disk usage. Do not optimize away integrity checks to achieve a higher throughput figure.

### Verifier qualification before backend implementation

The checker needs its own small deterministic test suite using independently constructed known-good and deliberately corrupted fixtures. Each sabotage test must produce `FAIL`, a useful mismatch reason, a nonzero harness exit, and an operation-level verdict. Run a matched clean control for every sabotage so an always-failing checker cannot pass qualification.

| Deliberate sabotage | Required detected mismatch |
|---|---|
| Flip one byte without changing size | Content hash |
| Truncate a file or replace with same-size wrong content | Size or hash as applicable |
| Delete a canary, edit a canary or add an unrelated path | Guard inventory/content drift |
| Leave an unexpected staging file or forge an owned-looking staging name | Extra inventory/recovery ownership violation |
| Put a regular file in place of a symlink, change a link target, split selected hardlinks | Type, target or link relationship |
| Change mode, required timestamp, ACL or user xattr | Metadata mismatch under approved capability profile |
| Report successful copy with missing/incorrect destination, report a move while source remains, or report skipped item as copied | Result classification versus expected/actual state |
| Report failure but remove an unrelated file or alter existing destination | Preservation invariant violated even though error was expected |
| Modify expected manifest or corrupt journal tail | Manifest digest/validation failure or recovery-required state |
| Omit, duplicate or reorder required terminal events | Verdict/event correlation mismatch |

Check that an intentionally expected error with correct end state is recorded as a passing test with the expected error classification. Verify that each injected fault occurred at the intended boundary; if the fault never fired, the scenario is unexercised and cannot count as a pass. Test the generator and verifier through a known fixture before each new harness version is accepted.

## Workload matrix

| Area | Required scenarios and assertions |
|---|---|
| Create, rename, copy | Empty/small/large files, many-file trees, recursive copies, identical paths, keep-both and skip conflicts, approved replacement, invalid paths, no-follow behavior and metadata. Check original and destination contents independently. |
| Incremental folder copy | Compare a retained music-like tree with a small addition, unchanged repeat, changed content with matching size/time, destination-only entries, interrupted merge and retry. Record compared items/bytes, verified identical, unverified skips, actual copied bytes and conflict outcomes separately. Use the [incremental copy regressions](MASTER-VALIDATION.md#incremental-folder-copy-regressions) at their respective gates before enabling these modes for ordinary use. |
| Move | Same-filesystem rename and cross-filesystem copy/commit/remove. Check file identities and per-item completion. Interrupt between transfer, verification, commit and source removal. Fail source cleanup after commit and verify both locations remain recoverable. |
| Cancel and worker failure | Cancel at early, middle and late stages, interrupt a child process, terminate the backend during staging/verification/publication/cleanup, restart and check recovery. Test repeated cancellation and retry. |
| Storage and I/O failures | Simulated ENOSPC, quota/permission denial, read/write/close/fsync/rename failures, read-only media and actual nearly-full test filesystem. Verify original destination on failed replacement and no unintended deletions. Maintain capacity limits so a normal soak cannot fill the system or log filesystem. A dedicated low-space scenario may deliberately fill most of the test filesystem. |
| Concurrency and path changes | Overlapping operations, simultaneous transfers to the same destination, another process renaming or replacing entries, symlink changes, changing source file and stale selection. Confirm no unintended overwrite or deletion and correct conflict outcomes. |
| Device identity and removal | Test drive removed during transfer and before commit, drive remounted, different volume at same mount path, unmount while busy, failed eject and recovery. Use actual removable media for physical device tests when available and appropriate, separately from the normal internal-drive soak. |
| Trash and deletion | Trash/restore in isolated local XDG roots and a specifically approved test-drive Trash scenario, permanent deletion of designated fixtures, partial deletion errors, links and nested mounts. Never silently delete when Trash is unavailable. |
| Archive | Valid and damaged archives, path traversal, absolute paths, symlink/hardlink escapes, entry conflicts, malformed metadata, unexpected special files, cancellation, insufficient space, extract-and-delete after success only. Verify extracted hashes and preservation of the source archive on failure. |
| Read-only and service behavior | Enumerate large folders, handle disappearing paths, queue mount/unmount events and apply file association requests in isolated configuration. Verify typed events and no unexpected writes. |

Record the filesystem type and hardware for every run. The empty home drive can establish extended coverage for its actual filesystem. Add applicable removable-media and other filesystem combinations (such as exFAT or NTFS if used in practice) through approved existing test media. Report unsupported metadata and untested configurations explicitly. No reformatting is part of this plan.

## Structured logging and live progress

Use an append-only JSON Lines event stream plus a short human-readable summary. Keep logs outside the test drive. Each run should include a header with run ID, start time, backend commit and binary identity, dependency versions (including rsync), kernel, filesystem/device identities, seed, fixture and workload settings, capacity budget and selected fault schedule. Each operation should have an ID that correlates request, progress, decisions, errors and verification events.

Required operation events and fields include:

- Source/destination fixture identifiers, operation type, start/end timestamps, expected intent and pre-operation manifest references.
- Exact executable identity and argument vector, seed, fault schedule, expected-state case ID, manifest digests, filesystem/profile details and durable journal references. Provide a single replay selector such as `--replay <run-id>:<operation-id>` to reconstruct a failing fixture and its exact fault schedule.
- Conflict decisions, planned/actual byte and file counts, progress, throughput and operation phase (preparation, transfer, validation, commit, cleanup).
- Injected or naturally occurring errors, OS/exit status, child-process signals, cancellation state, recovery action and remaining artifacts.
- Independent verification result and hash mismatches (expected/actual), size/metadata differences, missing or extra paths, guard-file status and final per-item/overall status.
- Compact terminal verdict for every operation and every publication unit, including expected-error pass, unexpected-error fail, integrity mismatch, skipped, cancelled, partial completion and recovery-required status. Record scheduled/attempted/completed/rejected counts and actual fault-fired evidence separately.
- Periodic resource samples for the test processes, including CPU, RSS, open descriptors, temporary storage and available test/log space. The harness can use scheduled sampling for measurements and progress without changing the application's event-driven service model.

Flush critical failure records promptly and record an interrupted/incomplete run on recovery. Bound routine log growth by using per-file hashes in manifest files, rate-limited progress samples and rotation where needed. Keep failure details and terminal evidence intact. At the terminal, show completed/failed jobs, files and bytes verified, errors expected/unexpected, running elapsed time, remaining duration, and current operation. Preserve the underlying logs for investigation rather than relying on the progress display.

Example summary fields (illustrative only):

```text
Run: <id>  Backend: <revision>  Seed: <value>
Duration: <elapsed>  Operations: <attempted/completed>
Files verified: <count>  Bytes independently hashed: <count>
Expected failures: <count>  Unexpected failures: <count>
Integrity mismatches: <count>  Guard changes: <count>
False successes: <count>  Unresolved staging artifacts: <count>
Result: PASS / FAIL / INTERRUPTED
```

## Development and endurance sequence

The durations below are proposed starting targets rather than measurements or performance commitments. Choose data sizes and iteration counts after measuring the home drive's capacity and speed. Use a mix of bounded operation counts and wall-clock runs so slow hardware or an early failure cannot be disguised as adequate coverage.

| Stage | Proposed effort | Exit condition |
|---|---|---|
| 1. Expected behavior and verifier | Reviewed contract and repository-local oracle fixtures | Explicit metadata policies, exact post-state cases, known-good controls and every verifier sabotage caught; replay and verdict logging work. |
| 2. Minimal new-name copy | One regular file, absent name, repository-local structured oracle cases | End-to-end manifest, staging, no-replace, independent verification, file/directory synchronization, journal and terminal results pass. No replacement, directories, links or multiple items. |
| 3. Copy crash and fault boundaries, then expanded copy capabilities | All applicable before/after barriers; disposable virtual disks where available | SIGKILL, coordinator-only and supervisor-only kills, worker/group interruption, I/O and journal faults, competing coordinators, deterministic concurrent mutation and repeated interruption of recovery all satisfy exact end-state tests. Worker ownership and cleanup verified. Add Skip/Keep Both, directory copies, links, full metadata and safe replacement one at a time with capability-specific oracle fixtures; replacement unsupported until its separate protocol passes. At least three randomized seeds after deterministic cases. |
| 4. Move engine and recovery | Same-filesystem then cross-filesystem cases | Verified durable destination before source removal; both-copies and destination-only outcomes, partial tree, source vanishing, source removal failures and concurrent replacement fixtures pass. |
| 5. Home drive baseline | Initial 1–2 hour runs | Full device/volume identity, verified dependency build, explicit capacity budgets, expected operation counts and full rehash after clean remount. |
| 6. Extended stress and recovery | Multiple 8–12 hour workloads, at least one 24-hour run and a separate multi-hour deterministic fault workload | Zero unexplained mismatches, false successes, lost files or unintended changes; fault-point cases include ENOSPC, SIGKILL, concurrent rename and simulated unplug; no unexplained artifacts, orphaned workers or unbounded resources. Reproduce and fix all failures. |
| 7. Backend review and approval | Review raw logs and concise evidence summary from both machines | Review remaining untested hardware/filesystem/media combinations and limitations. Codex records technical readiness for each capability before live integration. The user approves the release scope. Isolated frontend work may proceed during qualification. Trash, archive extraction/deletion and device actions remain separately gated until their own contracts, verifier cases and fault matrices have passed. |

After the GUI is connected, repeat the same backend suite and add UI-specific tests of selection, conflict dialogs, cancellation and operation results. Any change to the engine, transfer tool version or relevant filesystem handling reopens the affected regression checks. The plan calls for sustained validation before test data is replaced by valuable user files. Existing shell software remains independent of these tests.

### Extended qualification schedule

Expand the workload and regression pool with applicable historical defects from the [upstream review](UPSTREAM-RESEARCH.md#historical-defect-review). Translate each uncovered mechanism into exact oracle cases and qualify the fault adapter before adding it to randomized endurance. Record source and fixture revisions in the test evidence. Continue reviewing upstream changes after release, and rerun affected deterministic and endurance workloads when coverage or implementation changes.

The user is willing to dedicate overnight and workday home-PC runs over several weeks to backend qualification. Use the following proposed starting schedule alongside the existing seven stages and [master gate sequence](MASTER-VALIDATION.md#gate-sequence-and-scope). Gate prerequisites apply to every workload. Only exercise enabled operations and qualified fault adapters. The [public upstream testing survey](UPSTREAM-RESEARCH.md#public-upstream-testing-practices) informs the workload selection.

| Workload | Proposed duration or frequency | Evidence |
|---|---|---|
| Deterministic regressions and checker qualification | Every relevant change | All required cases, exact fault evidence, preserved inventories and repeated recovery |
| Randomized fault combinations | 8–12 hours | Confirmed fault coverage by phase, type and seed |
| High-density small-file jobs | 12–24 hours | Item counts, exact hashes, journal growth and resource trends |
| Large-file and mixed-size copies | 12–24 hours | Byte totals, large-file boundaries, bounded memory and retained readback |
| Repeated crash and recovery | Overnight | Exact interrupted states, durable decisions, worker exit and repeat recovery |
| Mixed randomized operations | 24–72 hours after the corresponding gates qualify | Per-operation and per-item outcomes, conflicts and recovery |
| Final cumulative endurance | Several days after fixes and gate-specific qualification | Reviewed manifests, remount evidence, bounded resources and no unresolved integrity failure |

Rotate seeds, file sizes, name distributions, fixture shapes, capacity margins and interruption points. Keep each run independently bounded by the configured space, byte, time and operation budgets. Account for actual attempted and completed work, distinguish retained from reclaimed fixtures and record the hardware, filesystem, binary identity, fixture revision and seed. Review failures and requalify affected tests before the next long run. Repeat relevant boundary cases across different filesystem profiles as they become supported. Deliberate power cuts, detach and genuine storage exhaustion use the isolated storage arrangements above.

Green endurance results accumulate evidence against the build tested. They do not close a gate with missing deterministic regressions or unresolved fault coverage. A 50,000-file workload of independent single-file jobs covers density, with directory-tree transactions separately qualified at G3. Evaluate remaining coverage at the end of each run to select the next workload. There is no fixed multi-week test quota.

## Current status

The earlier repository-local evaluation demonstrated direct libfm/GIO overwrite failures and false-success reporting. Unmodified rsync passed a limited comparison that included recursive transfer, replacement, injected write and synchronization errors and interrupted replacement. Those tests were conducted against utilities, before construction of the headless operation engine.

The first copy-only implementation and harness are now available under `file-manager/backend/` and `file-manager/run-validation.py`. See [the home-PC runbook](HOME-TEST-RUNBOOK.md) for the exact build, local/drive quick qualification, bounded overnight, replay and read-back commands. The Rust backend uses the qualified rsync and a persistent checksummed journal, stable mutation lock, gated worker process group, verified staging and no-replace publication. The Python harness independently constructs and checks expected inventories, content hashes, metadata, worker/process and journal outcomes. The first milestone rejects existing names, privileged modes, linked files and unqualified capability profiles. The JSON fixture data is used to select the 48 proposed cases and expected terminal states; fault adapters and independent interrupted-state checks implement the local process-kill variants. Recovery-required results preserve unresolved fixtures and journal evidence. Some test adapters model unsupported or inconsistent state explicitly instead of relying on a real unsupported filesystem or physical crash.

**Laptop evidence, 21 December 2026:** Rust 1.90.0 locked offline build and strict Clippy passed with only existing pinned dependencies. All 48 copy-v1 case IDs passed, including real child/group/coordinator kills, repeated recovery interruption, competing coordinators, nested supervisor death, deliberately mismatched worker identity, source changes, injected write/rename/file/directory/journal sync failures and corrupt/truncated/contradictory journals. The independent checker passed 16 deliberate sabotage cases with matched clean controls, one expected-failure control and a separate false-capability-claim sabotage. Three 200-copy seeded local runs completed without integrity mismatches (600 copies, 418,099,575 logical payload bytes and 836,199,150 payload bytes independently hashed at terminal verification, plus batch rehashes and guard checks). Additional local tests exercised retained corpus read-back and seed-recipe replay. An earlier failure identified inherited Btrfs compression metadata and nested worker descendants following rsync errors; both were addressed and rerun. Evidence is in ignored `target/file-manager-tests/run-*` directories. No actual remount, power loss, physical drive removal or overnight run has been performed. Home-PC drive identity, compatibility and endurance evidence remain pending. Only the tested single-file copy scope is enabled.

After adding independent per-case payload recipes and exact terminal byte accounting, three additional 40-copy seeds and a 258-copy run including inputs of up to 64 MiB also passed. The latter group completed 378 copies, 379,449,580 logical payload bytes, and 758,910,878 independently hashed terminal bytes including guards, with the same byte count independently rehashed at batch boundaries. Retain-all mode retained 12 fixtures and passed a separate read-back without remount. Across the seven principal seeded runs, 978 generated copies passed; the short earlier smoke runs are not included in that total. This is repository-local evidence rather than home-drive qualification.

### Reproduced review example and runtime selection

The suggested fsync fault test was repeated on the laptop using scratch `src/f` containing `new` and `dst/f` containing `old`. Predicted exit 11, old destination preserved, new source preserved. `strace` is unavailable on this laptop, so the existing repository-local fault library was used to inject `EIO` in rsync's actual `fsync` call. The exact command used `--fsync --ignore-times` with the two absolute scratch paths. The fault marker and rsync's synchronization error were both observed, exit was 11, and independent byte comparisons confirmed both files retained their original content. This qualifies one utility-level fault test only, not the future checker or coordinator. The scratch case remains in the ignored research area.

A separate repository-local syscall probe on the laptop's Btrfs filesystem verified that `RENAME_NOREPLACE` returned `EEXIST` and preserved both files when the destination already existed, then succeeded for an absent destination. `RENAME_EXCHANGE` exchanged two filenames with both byte sequences preserved. An explicit directory `fsync` call succeeded. These are capability observations for this filesystem, not a verified production commit protocol or power-loss guarantee. The same cases remain required on each supported target filesystem.

For development and the first backend evaluation, use the explicit repository-local executable extracted from the signed Arch `rsync-3.5.2-3-x86_64` archive. Archive SHA-256 `189c02261bb3cfc6d7b41f8bc750ce1d6c356032e22ea7176d747e7fcc485807`; executable SHA-256 `245d32392d01cab0f3e1fc358c600660a7e7001f304281eb372f962a62c31b0e`; reported version `3.5.2-g41bbd895`. Obtain and verify that same package on the home PC inside its repository. Verify executable digest, version, resolved shared-library dependencies and runtime behavior on both systems, and log them. Avoid package installation and silent fallback to a different executable. If the home machine cannot load this build, select a compatible signed build explicitly and rerun the relevant tests on both. The initial standalone distribution can use an explicitly configured, verified external rsync binary with published version and hash requirements and a reproducible retrieval procedure. Any alternate system package or upgrade must repeat relevant qualification before acceptance. Redistribution packaging can be decided after backend approval.

### Implementation review follow-up — 21 December 2026

The user's external implementation review identified an unchecked staged-file lookup, ambiguous journal label assertions, duplicated terminal-oracle construction and boot-scoped process identity. The backend now records explicit `PublishIntent`, `UnprovenStageIdentity`, `SourceChanged`, `SourceMissing` and `DestinationSync` reasons where applicable, while final records keep their terminal verdict. Recovery refuses worker identities from another boot or older active records without a boot ID; unresolved source-change recovery records preserve their contents. The harness compares complete journal labels rather than truncating the state suffix, including declared interrupted states before recovery and actual terminal states. It materializes initial, interrupted, recovery-interrupted and terminal inventory expectations from the JSON oracle, binds runtime object identities to independently observed or journaled identity evidence, and checks that the predeclared oracle was unchanged. The production-path staged-file unwrap was replaced with explicit error handling. Temporary-name assumptions and the fixture-local fixed staging name remain documented. Qualification includes wrong-reason and wrong-terminal-verdict sabotage and a mismatched boot identity check against a disposable worker fixture. Rust formatting, locked release compilation and strict Clippy passed. All 48 quick cases passed with the tightened checks, and a 64-copy retain-all seeded run plus independent reread passed. Home-drive testing remains the outstanding qualification step.
