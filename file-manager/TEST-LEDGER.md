# File manager test ledger

**Updated 23 December 2026.** The [validation plan](BACKEND-VALIDATION.md#development-and-endurance-sequence) defines the progressive test rounds and [evidence retention requirements](BACKEND-VALIDATION.md#evidence-retention-and-review). This ledger tracks observed runs and acceptance status. Keep historical entries when rerunning tests; append the corrective result and link the failure.

## Run index

| Date | Machine / filesystem | Test / run ID | Observed result | Evidence |
|---|---|---|---|---|
| 21 Dec 2026 | Intel laptop / Btrfs | Copy-v1 development and qualification | Locked release build and strict Clippy; 48/48 deterministic cases, verifier sabotage and capability controls passed. Seven principal seeded runs: 978 copies, 797,549,155 logical payload bytes, 1,595,110,028 independently checked terminal bytes; local retain-all read-back and replay passed. Historical early failures retained for Btrfs compression metadata and nested worker descendants; fixes rerun. | Laptop `target/file-manager-tests/run-*`; individual IDs unavailable in this checkout. [Prior evidence](BACKEND-VALIDATION.md#current-status). |
| 21 Dec 2026 | AMD home PC / ext4 | `20261221-165949-db90c100` | PASS, independent checker qualification and capability sabotage | `target/file-manager-tests/run-20261221-165949-db90c100` |
| 21 Dec 2026 | AMD home PC / repository ext4 | `20261221-165950-df1e2a9e` | PASS, 48/48; 10.281 s; 192 attempted payload bytes; 1,760 independently verified terminal bytes | `target/file-manager-tests/run-20261221-165950-df1e2a9e` |
| 21 Dec 2026 | AMD home PC / Samsung 970 EVO ext4 | `20261221-170000-5bff0ae1` | PASS, 48/48; 9.842 s; 192 attempted payload bytes; 1,760 independently verified terminal bytes | `target/file-manager-tests/run-20261221-170000-5bff0ae1` |
| 21 Dec 2026 | AMD home PC / Samsung 970 EVO ext4 | `20261221-220909-993c46e8` | PASS, 22,747/22,747; duration reached, 28,881.489 s including final rehash; clean remount and independent full read-back PASS | `target/file-manager-tests/run-20261221-220909-993c46e8` |

## Round 2 · overnight run in progress

- Start: 21 December 2026, 22:09:09 local time. User explicitly authorized synthetic test writes to the designated 970 EVO and retention up to 140 GiB.
- Environment: AMD Ryzen 7 7800X3D, Linux 7.3.8-arch1-1, `<block-device>`, ext4 UUID `<filesystem-uuid>`, mounted at `/confirmed/mountpoint`; 870 GiB available before launch, repository filesystem 1.7 TiB available.
- Engine: source revision `7f300d3`, binary SHA-256 `2bcf5f8d8e2d527f3fad3f4d51fbf1179832d85f382f9a8f07132445ce014d47`; verified rsync 3.5.2-g41bbd895, SHA-256 `245d32392d01cab0f3e1fc358c600660a7e7001f304281eb372f962a62c31b0e`.
- Limits: 28,800 seconds, 30,000 operations, seed 20261221, one-second interval, 64 GiB cumulative logical input, 140 GiB live fixtures, 128 MiB staging, 64 MiB per file, retain-all. First reached limit or unexpected failure ends scheduling. Sleep inhibitor used; visible terminal kept open.
- Data: `/confirmed/mountpoint/file-manager-run-20261221-220909-993c46e8`. Console transcript: `target/file-manager-tests/overnight-20261221-console.log`.
- Initial observations: checker and capability probes passed; first copies independently verified. No terminal summary or clean-remount read-back yet. Overall result remains pending.

### Completion report fields

For this and subsequent runs, record run ID, round, machine, date and time, source revision, build/utility hashes, command and seed, filesystem/device identity, actual elapsed time and stop reason, scheduled/attempted/completed/rejected files and operations, logical and independently hashed bytes, batch/read-back bytes, expected and unexpected errors, mismatches, canary changes, false successes, worker and staging state, CPU/RSS/descriptors/space trend, remount identity and rehash verdict, evidence paths, coverage gaps, acceptance decision and next action. Add each failure's case ID, observed state, replay recipe, root cause, fix revision and rerun ID. Mark unavailable fields explicitly.

The initial home-PC runbook records build and quick qualification evidence in more detail. [Runbook](HOME-TEST-RUNBOOK.md).

## 970 EVO hardware-health baseline · 21 December 2026

First available snapshot during round 2, after the test had started. UDisks SMART cache timestamp 22:12:02 local time; collected around 22:20. Drive serial `<drive-serial>`, firmware `2B2QEXE7`, NVMe 1.3. Direct `smartctl` access was denied and noninteractive sudo required a password; the existing UDisks service supplied the detailed cached SMART data. The controller was live. This is a mid-run reference; no pre-run SMART snapshot was collected.

| Counter | Observed value |
|---|---:|
| SMART critical warning flags | None |
| Percentage used | 4% |
| Available spare / threshold | 100% / 10% |
| Media/data integrity errors | 0 |
| NVMe error-log entries (lifetime) | 21,078 |
| Total data written | 93,822,565,888,000 bytes |
| Total data read | 95,491,036,160,000 bytes |
| Power-on hours | 15,679 |
| Controller busy time | 5,371 minutes |
| Power cycles | 6,093 |
| Unsafe shutdowns | 1,616 |
| SMART temperature | 305 K (about 32 °C) |
| Live hwmon composite temperature at collection | 29.85 °C |
| Warning / critical temperature time | 0 / 0 |
| Last reported self-test status | success |
| ext4 `errors_count` | 0 |

Boot journal entries matching the NVMe controller or `EXT4-fs` on this device showed initialization and mounting; one `missing or invalid SUBNQN field` message was logged at device initialization. No matching I/O error, controller reset or filesystem error appeared in the reviewed output. The historical NVMe error-log count is recorded for comparison; inspect changes and actual error details when available before attributing a failure to hardware or code. Record SMART and filesystem/kernel evidence again at completion, after remount and at unexpected failures. The cached SMART timestamp must accompany each snapshot so stale values are identifiable.

Set `device` to the block device, `drive_object` to its UDisks drive name and `controller` to the NVMe controller name. Verify the drive identity before collecting evidence.

```sh
udisksctl info -b "$device"
udisksctl info -p drives/"$drive_object"
busctl --json=short call org.freedesktop.UDisks2 \
  /org/freedesktop/UDisks2/drives/"$drive_object" \
  org.freedesktop.UDisks2.NVMe.Controller SmartGetAttributes 'a{sv}' 0
cat "/sys/fs/ext4/${device##*/}/errors_count"
journalctl -k -b --no-pager -g "${controller}|EXT4-fs.*${device##*/}"
```

When privileged access is available, `smartctl -x "$device"` can supply a more detailed report, including error-log details. Use read-only health collection during endurance runs. Keep raw kernel logs and SMART captures local; record sanitized counters, timestamps, changes, and relevant error details here.

## Round 3 preparation · 22 December 2026

A separately built experimental new-name tree engine uses the existing gated rsync worker and checksummed journal, with an exact per-file/directory manifest, private destination stage, verified file and directory synchronization and atomic no-replace publication of the tree. The active copy-v1 binary was kept at its original path; the new binary is `target/file-manager-tree-build/release/file-manager-copy`, SHA-256 `a612beea495ef93a210c3209a248a5959760c708d8f056dcf569c0f9393f0f2b` (source working tree based on `7f300d3`, with uncommitted tree changes). Scope is ordinary single-link files 0600/0644 and directories 0700 under synthetic private fixture roots, ordinary timestamps, no overwrite or source deletion. Interrupted tree stages and possibly published trees remain for manual review; automatic tree recovery and broader metadata support are pending.

| Run ID | Test | Result |
|---|---|---|
| `run-tree-20261222-060549-2bf7e753` | Initial tree quick | FAIL, fixture preflight detected parent directories created by Python's recursive mkdir at 0755 instead of required 0700. No tree transfer attempted. Corrected generator to normalize directory modes and timestamps before execution. |
| `run-tree-20261222-060559-aa506683` | Corrective quick | PASS, 4/4 tree cases (normal, existing destination, pre/post-publication kills); 152 source files, 3,736,330 independently checked bytes. |
| `run-20261222-060631-965fbb8d` | Existing copy-v1 regression against separate new build | PASS, 48/48, 12.757 s, 1,760 verified bytes. |
| `run-tree-20261222-060634-9d89c23a` | Quick after root mount-boundary guard and rebuild | PASS, 4/4, 152 source files, 3,736,330 verified bytes. |
| `run-tree-20261222-060658-72ea2ef4` | Local bulk seed 20261222, 1,000-file tree | PASS, 58,925,883 independently verified terminal bytes, 23.718 s; retained corpus rehash passed. |
| `run-tree-20261222-060749-492902b7` | Expanded quick with concurrent destination claim | PASS, 5/5, 160 source files, 3,910,027 independently verified bytes, 5.459 s. Late claim preserved the existing subtree and complete stage; interruption cases report no successful commit. |

All above run directories reside in `target/file-manager-tests/` on the AMD home repository ext4 filesystem. Locked offline release build, Rust formatting and strict Clippy passed. No desktop GUI or production data used. The local 1,000-file run exercised a synthetic media/wallpaper/configuration mixture and empty nested directories. Tree quick cases retain the expected failure fixtures and independently rehash them. No power-cut or automatic tree recovery evidence yet.

The user explicitly authorized normal clean unmount/remount of the 970 EVO and the next synthetic retain-all tree workload within 64 GiB logical input and 140 GiB live-data limits. At 06:09 the visible transition terminal started `file-manager/run-home-tree-round.sh` for previous run `20261221-220909-993c46e8`. It waits for the previous duration-complete PASS, then records health, remounts, independently rehashes the old retained data, qualifies the new tree engine on the drive and runs three seeds (20261222–20261224), each with 1,000, 10,000, 50,000 and 100,000 files. Planned total 483,000 files, 14,324,872,938 logical source bytes (13.34 GiB), with retained source and destination trees. The transition stops on a failed prerequisite. The console is `target/file-manager-tests/round3-20261222-console.log`; health snapshots are in `target/file-manager-tests/transition-20261221-220909-993c46e8-20261222-060906`. External tree qualification and bulk results remain pending as of launch.

## Round 2 completion and remount · 22 December 2026

Run `20261221-220909-993c46e8` returned PASS with `duration reached`. All 22,747 attempted copies completed, with no failed verdict, nonzero coordinator exit or nonzero residual worker count across the event records. 26,147,370,837 logical source bytes were attempted, 52,295,446,831 bytes independently terminal-verified, and 104,557,444,849 bytes independently batch-rehashed across 711 batch checks, including the final full-corpus pass. All 22,747 synthetic cases are retained. Elapsed time was 28,881.489 seconds (8 h 1 min 21.489 s, including final rehash); the requested workload reached its time limit. Evidence is the original run directory and console transcript above. The 2,275 resource samples showed a constant five open harness descriptors, peak harness RSS 197,588 KiB, peak child RSS 118,148 KiB, minimum sampled test free bytes 880,526,086,144 and log free bytes 1,785,474,043,904. Last sampled harness CPU time 449.865 s and cumulative child CPU time 780.689 s. These are observed resource samples rather than a comprehensive leak guarantee.

The completion transition captured SSD health at 06:10:36; UDisks cache timestamp was 06:02:02. SMART critical warnings none, wear 4%, spare 100%, media errors 0, lifetime error-log entries 21,078 unchanged, unsafe shutdowns 1,616 unchanged, temperature 298 K (~25 °C), ext4 error count 0. Total written 93,880,274,432,000 bytes (+57,708,544,000 compared with the 22:12 baseline) and read 95,491,085,312,000 bytes (+49,152,000); these are cached device-wide counters, not exact workload-only physical I/O. No new matching I/O/controller/filesystem error appeared in the reviewed kernel output. Raw evidence: `transition-20261221-220909-993c46e8-20261222-060906/health-copy-v1-complete.txt` under `target/file-manager-tests/`.

Normal UDisks unmount and remount succeeded at `/confirmed/mountpoint` with the expected device UUID and serial; independent full-corpus post-remount read-back began at 06:10. Its final result is pending at this checkpoint.

### Persisted read-back and round 3 launch · 22 December 2026

The post-remount read-back completed at 06:12:08 with PASS, `mount_changed: true`, all 22,747 cases and 52,295,446,831 bytes independently hashed again. Run guard checks passed. Evidence is `target/file-manager-tests/run-20261221-220909-993c46e8/readback-1797937844291682043.jsonl`. This completes the round 2 single-file endurance and clean-remount gate on the tested ext4 hardware.

SMART snapshot after read-back and before bulk launch (UDisks cache timestamp 06:12:02) reported critical warnings none, wear 4%, spare 100%, zero media errors, 21,078 error-log entries unchanged, 1,616 unsafe shutdowns unchanged, no ext4 errors, 306 K (~33 °C), cumulative written 93,881,091,072,000 bytes and read 95,576,902,656,000 bytes. Relative to the mid-run baseline these are +58,525,184,000 written and +85,866,496,000 read bytes, with no new matching kernel errors beyond ordinary unmount/remount messages. Raw health evidence is preserved in `health-after-copy-v1-readback.txt` and `health-before-bulk.txt` in the transition folder.

| Date | Machine / filesystem | Run ID | Observed result |
|---|---|---|---|
| 22 Dec 2026 | AMD home PC / 970 EVO ext4 | `run-tree-20261222-061208-470cb4c7` | PASS, all five tree quick cases, 160 source files, 3,910,027 checked bytes, 3.835 s; full retained read-through passed. |
| 22 Dec 2026 | AMD home PC / 970 EVO ext4 | `run-tree-20261222-061213-52ec6f73` | PASS, three seeds, 12/12 trees, 483,000 source files, 14,324,872,938 logical bytes, 28,649,746,248 terminal verified bytes, 7,362.736 s; same-mount full read-back passed. |

Both run evidence directories are under `target/file-manager-tests/`; corresponding retained tree data is `/confirmed/mountpoint/run-tree-<id>`. The bulk terminal was left open and sleep inhibited during testing. The transition helper recorded health on completion. Later clean-remount rehash remains pending.

## Round 3 completion and master-plan reconciliation · 22 December 2026

The 970 EVO bulk run `run-tree-20261222-061213-52ec6f73` finished at 08:14:55 local time with PASS. All 12 planned trees and all 483,000 source files completed, across seeds 20261222–20261224. Each tree had exactly its expected inventory and contents, terminal `Finalized:Copied`, zero worker count and zero coordinator exit status. Total attempted logical payload 14,324,872,938 bytes; independently terminal-verified 28,649,746,248 bytes. The complete retained corpus was independently reread in the same mount, with another 28,649,746,248 bytes hashed. Elapsed 7,362.736 s (2 h 2 min 42.736 s) including rehash. An additional clean-remount read-back is still pending. Peak sampled harness RSS 798,428 KiB, minimum sampled test free space 849,884,766,208 bytes. No unexpected failure, worker residue, or integrity mismatch was reported. Full evidence: `target/file-manager-tests/run-tree-20261222-061213-52ec6f73/summary.json`, `events.jsonl`, per-case oracle/verdict/journal, and the transition console. Retained data remains on `/confirmed/mountpoint/run-tree-20261222-061213-52ec6f73`.

| Files per tree | Seeds passed | Independently terminal-verified bytes per tree |
|---:|---:|---:|
| 1,000 | 3/3 | 58,925,883 |
| 10,000 | 3/3 | 593,448,759 |
| 50,000 | 3/3 | 2,965,672,343 |
| 100,000 | 3/3 | 5,931,868,431 |

The completion SMART snapshot (cache timestamp 08:12:02, collected after the run) showed 4% wear, 100% available spare, zero media/integrity errors, unchanged 21,078 lifetime NVMe error-log entries, unchanged 1,616 unsafe shutdowns, no critical warnings, zero ext4 errors, 302 K (~29 °C), zero warning/critical temperature time. Cumulative written 93,950,250,496,000 bytes (+69,159,424,000 since the pre-bulk cached snapshot) and read 95,599,245,824,000 bytes (+22,343,168,000). The counters are device-wide and cached. See `target/file-manager-tests/transition-20261221-220909-993c46e8-20261222-060906/health-bulk-complete.txt`.

Work checkout `1fbd430` adds the independent AR01–16 review, upstream defect research, and [master validation gates](MASTER-VALIDATION.md#gate-sequence-and-scope). The home tree experiment was run against the earlier isolated candidate based on `7f300d3`, before that work was synchronized. The results establish narrow workload evidence for this experimental tree build. G0/G1 remain open, including the observed cleanup, destination-change and invalid-journal-history failures. G2/G3 prerequisites and automatic tree recovery also remain open. No production mutation capability is approved. Resume the master-plan research and deterministic correction sequence, then repeat affected regressions and endurance on the corrected candidate. Preserve the existing home results for comparison.

## G0 start · 22 December 2026

- Local repository ext4, home PC, source `5f2a67a`; synthetic fixtures only. Start 17:40 local. No external-drive actions.
- `20261222-174007-9f6f5f1d`: existing verifier qualification passed 17 cases and capability sabotage. This is checker-only evidence, not a copy workload.
- `20261222-174029-d534ff6e`: baseline E05 declared PASS but the legacy injection marker reports journal sync EIO instead of the specified journal write ENOSPC. Classify this case INVALID for G0; retain the original summary and stderr.
- The repo-local pinned rsync executable was reconstructed from the already installed binary, with matching SHA-256 `245d32392d01cab0f3e1fc358c600660a7e7001f304281eb372f962a62c31b0e`.
- Next: distinguish exact journal-write faults and reject missing, stale or mismatched evidence. G0 remains open.

### G0 checkpoint 1 · local corrective runs

The legacy fault adapter was corrected to intercept actual pending-record writes with the specified errno and sequence. The runner checks the invocation token, coordinator PID, operation, target and actual errno against the JSON schedule, and retains the evidence. K18's test pause moved inside cleanup, after rmdir and before the first destination-parent sync. No copy protocol behavior was intentionally changed.

| Run ID (22 Dec, local time) | Scope and observed result |
|---|---|
| `20261222-174138-aa9b2a56` | Checker-only PASS, 30 controls (17 verifier, two journal verdict/reason, one capability sabotage, ten journal-evidence cases). |
| `20261222-174138-dd306b1b` | E05 PASS, actual write ENOSPC, sequence 1, 35 verified bytes. |
| `20261222-174139-59f41c6a` | E06 PASS, actual write EIO, sequence 6, 35 verified bytes. |
| `20261222-174140-6c0a3371` | E07 PASS, actual write ENOSPC, sequence 8, 39 verified bytes and recovery. |
| `20261222-174247-3d694046` | K18 PASS with corrected barrier, 39 independently verified bytes. |
| `20261222-174248-4a3b4808` | Negative control: E05 requested while actual adapter selected sequence 6/EIO. Inner outcome INVALID, exit 1, zero counted passes, source/guards intact. Retained full inventory including staged file. |
| `20261222-174249-2a281c4d` | Negative control: E05 requested with no injection. Inner outcome INVALID, exit 1, zero counted passes, source/guards intact and valid copied destination retained. |
| `20261222-174253-f23393a5` | 48/48 existing quick cases PASS under the corrected local build; 10.108 s, 192 attempted logical bytes, 1,760 independently verified terminal bytes. 30 checker controls passed. This is a preliminary regression subset. |

All evidence is under `target/file-manager-tests/run-<run ID>/`, with `events.jsonl`, `summary.json`, case journals and retained data. Initial corrected E05–07 used engine SHA-256 `2bcf5f8d8e2d527f3fad3f4d51fbf1179832d85f382f9a8f07132445ce014d47`. Offline locked rebuild for K18 onward: `7ca202bcfd53b2b9ef7d8a37a4fa366f22ca09156c5f39f33012114c2fc571c2`. Interposer SHA-256 `ec3a78a04e6015100a09979aa79bdc05ac87400c580f93de254706ca010ad`. Source base `5f2a67a` plus checkpoint changes; latest runs persist source revision and artifact hashes. The negative controls were run using a repository-local Python import of the runner with only `quick_options` overridden to select `journal-write-6-eio` or `None` for E05.

**Decision:** G0 remains open. The three journal write adapters and corrected K18 boundary have local evidence. Distinct journal-sync/short-write/committed-tail cases, independent whole-group termination, full transition validation, all remaining fault evidence and repeat-recovery coverage remain pending. No external-drive actions or live GUI operations.

### G0 checkpoint 2 · individual I/O fault evidence

Extended actual error evidence to E01–04. Worker markers include the invocation, syscall, process ID, recorded worker group, occurrence, errno and target. Coordinator markers require the coordinator identity and exact destination or rename pair. Persistent worker faults may have multiple sequential occurrences; coordinator cases require one. A clean invocation rejects unexpected injection markers. The initial E02 case exercises the rsync receiver's fsync; coordinator staged-file sync remains a separate required variant.

| Run ID | Observed result |
|---|---|
| `20261222-174519-fc1db09a` | E01 PASS, two receiver write ENOSPC occurrences, stage temporary file. |
| `20261222-174520-6a91e5f1` | E02 PASS, receiver fsync EIO, stage temporary file. |
| `20261222-174521-2fc06ace` | E03 PASS, coordinator renameat2 EIO, exact stage/f to dst/f pair. |
| `20261222-174522-86c79c27` | E04 PASS, coordinator parent directory fsync EIO after publication, recovery verified. |
| `20261222-174553-3a867a2d` | Negative control E01 requested write ENOSPC, actual receiver fsync EIO (via `quick_options` override to `stage-sync`). Inner INVALID, exit 1, protected inventory intact, zero counted passes. |
| `20261222-174553-76b4de60` | 48/48 preliminary quick cases PASS, 44 checker controls PASS, all seven E01–07 observed fault schedules confirmed, 192 attempted bytes and 1,760 independently verified bytes in 10.094 s. |

Run evidence in the same repository-local run directories. Source base `479de60` plus checkpoint changes, engine unchanged at `7ca202bcfd53b2b9ef7d8a37a4fa366f22ca09156c5f39f33012114c2fc571c2`, rebuilt test shim SHA-256 `1c9199106e69b5c2f98e6cf0d12a9dde6b5e07fa43340327094da3b17fe41d57` with strict C warning flags. G0 remains open. Further error variants, full journal history semantics, process/action evidence, independent whole-group termination, and repeat recovery are required. No physical drive tests.

### G0 checkpoint 3 start · 22 December 2026

Repository-local ext4, source base `be9f14d`. Begin independent copy-journal history qualification and audit of retained checkpoint-2 evidence. No external-drive actions.

- Added independent state-transition and binding checks, checksum/framing controls and a read-only history audit of completed quick runs. The first checker run exposed a checksum field-order mistake in its synthetic fixtures; corrected it before using the qualified checker. The retained baseline audit detected repeated durable/publish transitions after `DestinationDurable` or `CleanupIntent` in K16–18. Corrected the coordinator to resume the remaining durable cleanup steps without regressing the journal state or recording another durable transition.
- K08 now freezes the test coordinator and independently signals its validated worker group, confirms original members stopped before killing the coordinator, and verifies exact partial data and final recovery. Added J04, a separate committed-record truncation fixture, and two repeat recoveries for each quick case with a retained journal. The latter independently compare exact data inventories, record/pending/request/oracle file identities and checksums, verdict, exit and worker state.

| Run ID | Observed result |
|---|---|
| `20261222-175518-011d2e27` | FAIL, initial synthetic checker fixture encoded checksum with incorrect field order. Retained and corrected. |
| `20261222-175519-40e571ed` | Baseline history audit `20261222-174553-76b4de60`: FAIL, 45/48. K16 DestinationDurable→Published, K17 CleanupIntent→Published, K18 CleanupIntent→DestinationDurable. |
| `20261222-175526-7e57355c` | Corrected checker PASS, 60 controls including 16 journal-history controls. |
| `20261222-175559-fad56f4a` / `20261222-175622-30661966` | Corrected engine 48/48 quick cases and separate 48/48 history audit PASS. |
| `20261222-175705-b7841808` | K08 direct owned-group termination PASS. |
| `20261222-175739-25b06661` / `20261222-175758-327fce38` | 48 prior cases and history audit PASS, 84 repeat recoveries across 42 journal cases PASS, group termination confirmed four members. |
| `20261222-175829-407c1569` | New J04 PASS, committed record truncated and recovery refused, 39 independently verified bytes. |
| `20261222-175842-e77e3925` / `20261222-175901-7bba4fb7` | Expanded 49/49 quick cases and 49/49 history audit PASS; 60 checker controls, 86 repeat recoveries across 43 journal cases PASS. 196 attempted bytes, 1,799 independently verified terminal bytes in 13.337 s. K08 confirmed four members stopped before coordinator kill; J04 committed record 4 cut from 543 to 271 bytes, exact prefix and digests recorded. |

Run logs retained under `target/file-manager-tests/run-<ID>/`. Offline locked build and strict Clippy passed. Engine SHA-256 `d07d9aa15daed472e49d107bf82511ba8cfe6cada41259e98bc6f75`, source base `be9f14d` plus checkpoint changes. The extra case expands the registered subset to 49; historical 48-case results retain their original counts. J02/J04 and W03 deliberately contain invalid framing or identity history and passed the audit by detection; J03 has structurally plausible history but conflicting namespace evidence handled by the independent inventory. Six cases with no committed journal do not have a replayed receipt. No drive actions.

**Decision:** G0 remains open. Structural history validation is now qualified for the current audited controls, and receipt replay for this subset was locally exercised. The Rust journal reader still needs full transition enforcement (AR06), plus missing adapters, genuine short I/O, distinct sync/cleanup failures and the outstanding AR and mount/capability cases. Further cases and both machine profiles remain required.

### G0 checkpoint 4 · 22 December 2026

Resumed at 22:39 local with repository-local synthetic fixtures and the checkpoint 3 engine. Added E08 pending publish-intent record fsync EIO, E09 coordinator verified staged-file fsync EIO, and E10 successful short worker write. Both sync faults independently confirm the actual syscall, role, target and errno before recovery; E10 confirms the real write returned two of four requested bytes and verifies complete published content. Added seven short-write checker controls including missing, full, zero, duplicate, wrong-role and stale markers.

| Run ID | Observed result |
|---|---|
| `20261222-223958-2c21e1cb` | E08 PASS, journal fsync EIO at sequence 6, no publication, 35 verified bytes. |
| `20261222-224000-bee685b3` | E09 PASS, coordinator staged-file fsync EIO, no publication, 35 verified bytes. |
| `20261222-224050-0af21735` | E10 PASS, actual partial write, complete output, 39 verified bytes. |
| `20261222-224056-732e086b` / `20261222-224116-61c8f71b` | 52/52 quick and 52/52 history audit PASS, 67 checker controls, 10 confirmed I/O schedules, 92 repeat recoveries across 46 journal cases. 208 attempted bytes and 1,908 independently verified terminal bytes, 14.099 s. |

All logs retained in repository-local run directories. Engine unchanged from checkpoint 3. Rebuilt shim SHA-256 `e282244d77be4d62d98c2be21054820f891de93b7e0c064c6eacc66c3eac156f`. No drive actions. G0 remains open; the small successful short-write case establishes the adapter. Large bounded-memory short-I/O, remaining journal and cleanup fault variants, runtime journal semantic validation, capability and AR cases remain required.

### G0 checkpoint 5 · 22 December 2026

Local synthetic fixture batch started at 22:47 from `c3e4d94`. The Rust copy reader checks every record against the request digest, legal copy state progression, immutable source/stage/worker/staged-file bindings and verdict evidence. Registered AR06 as an executable regression: the impossible Finalized Copied claim after StagingSynced must return RecoveryRequired and preserve all data and journal evidence. W03 now independently checks foreign-boot refusal on a structurally valid fixture record before testing a changed worker binding. Tree preflight remains separately scoped.

| Run ID | Observed result |
|---|---|
| `20261222-224732-6954f9c1` | AR06 PASS, illegal terminal transition refused, three recoveries preserve data and journal. |
| `20261222-224734-8a07f4a0` | W03 PASS, foreign boot and illegal worker transition refused. |
| `20261222-224750-e1fc911c` / `20261222-224805-f4b94e84` | First local batch helper run, 53/53 quick and history audit passed, 67 checker controls, 94 repeat recoveries. Initial strict Clippy flagged a collapsible conditional, subsequently corrected. |
| `20261222-224820-2385dc6a` / `20261222-224834-9703514a` | Corrective rerun, 53/53 quick and history audit passed, 67 checker controls, 94 repeat recoveries across 47 journal cases, 212 attempted bytes and 1,947 independently verified terminal bytes in 14.314 s. Strict locked offline Clippy passed. |

Engine SHA-256 `719148cecbba390fc298382318f683155e12e130f47a3663e4d55e2ebdea490d`. Batch transcripts under `target/file-manager-tests/batch-GSVS1T3c` and `batch-Mc9Jsa7s`; exact primary logs under their run IDs. Use `file-manager/run-local-qualification.sh [repetitions]` for bounded independent local reruns. The command builds offline, preserves transcripts, stops on a failed quick run or audit, and uses the repository filesystem. No physical-drive testing. AR06 has local corrective evidence. G0/G1 remain open, including remaining AR cases, schema/version and other fault/capability coverage, large-file and two-machine qualification.

### G0/G1 checkpoint 6 · 22 December 2026

User independently ran five repetitions of checkpoint 5. Verified the retained `batch-r7ldIgt4` summaries, all five 53-case quick runs and all five 53-case history audits PASS (265 cases each). Quick IDs `20261222-225015-129a0cda`, `20261222-225031-4ce0ea1e`, `20261222-225046-9db84e55`, `20261222-225102-7e2b5cae`, `20261222-225117-dc8015ea`; audit IDs `20261222-225030-90574bbe`, `20261222-225046-53018f42`, `20261222-225101-361b38e4`, `20261222-225117-e5abb4bc`, `20261222-225132-81c1c86c`.

Corrective batch started 22:54 from `bce3a0e`. Cleanup now checks for a surviving unchanged original before removing nonempty stage data, refuses entries before worker registration and checks the stage inventory before unlinking. Publication rechecks the current destination before durable acknowledgement. Registered AR01/02/03/11 with independent observations of intentional mutations. The cleanup inventory check does not establish arbitrary worker-created names as owned or make check/unlink atomic; AR09/10 and other ownership variants remain required.

| Run ID | Observed result |
|---|---|
| `20261222-225448-e75c7048` | AR01 PASS, source missing and verified stage retained. |
| `20261222-225449-e85f4c53` | AR02 PASS, foreign entry retained. |
| `20261222-225451-d57d0942` | AR03 PASS, mutated destination retained with RecoveryRequired. |
| `20261222-225452-211061e7` | AR11 PASS, changed source and verified stage retained. |
| `20261222-225506-06cee73b` / `20261222-225521-3b28cfa7` | Strict Clippy initially flagged nested conditional, corrected; locked offline build and strict Clippy passed. 57/57 quick and history audit passed, 67 checker controls, 102 repeat recoveries across 51 journal cases, 228 attempted bytes and 2,103 verified terminal bytes, 15.321 s. |

Corrected engine SHA-256 `88c7068f2388978df94e4ba60955b022bff844ab4687be0e36803547bd4a4208`. Batch `batch-3zUmgv7t`, all run evidence retained repository-locally. AR01–03, AR06 and AR11 have local corrective evidence. G0/G1 remain open; next AR04/05 historical receipt/current availability, AR07/08 explicit controls and AR09/10 ownership races. No physical-drive testing.

### G0/G1 checkpoint 7 · 22 December 2026

Repository-local synthetic batch started at 22:58 from `93e655a`. Copy receipts preserve the committed staged-object identity and report a timestamped live destination observation. Recovery following DestinationDurable/CleanupIntent completes only the empty owned-stage cleanup even if the committed destination is subsequently missing or replaced. AR04/05 verify the historical Copied receipt, current Missing/Replaced observation, and exact retained names and identities. AR07 tests the simultaneous rival destination and missing source, and AR08 tests unchanged continuation. Replays compare the committed identity and observation as well as inventory and journal.

| Run ID | Observed result |
|---|---|
| `20261222-225817-608aaf41` | AR04 PASS, historical Copied with Missing observation, source preserved. |
| `20261222-225819-69155a99` | AR05 PASS, historical Copied with Replaced observation, original renamed aside and new destination preserved. |
| `20261222-225820-36626201` | AR07 PASS, original staged copy and rival destination preserved while source absent. |
| `20261222-225822-2eef0fb5` | AR08 PASS, unchanged continuation and verified receipt. |
| `20261222-225828-356a4ca2` / `20261222-225846-22d956b5` | 61/61 quick and history audit PASS, 67 checker controls, 110 repeat recoveries across 55 journal cases, 244 attempted bytes and 2,261 verified terminal bytes in 17.637 s. Strict Clippy and locked offline build passed. |

Engine SHA-256 `fbc8354b76c792320ca7e4ae467c7455fb153d11336a2a0436a80f808b28815a`. Batch `batch-eCkd6OHF`, repository-local run evidence retained. AR01–08 and AR11 now have local corrective/positive-control evidence. Remaining AR09/10, AR12–16 and other qualification requirements stay open. Receipt observations are point-in-time checks; any future destructive operation needs fresh validation. No physical-drive tests.

### G0/G1 checkpoint 8 · 22 December 2026

Repository-local synthetic batch started at 23:03 from `f0b0914`. Cleanup now revalidates the source, stage binding, complete remaining filename inventory and object stamps after an explicit inventory-approved barrier and before each unlink. AR09 inserts a foreign temporary-looking entry at that barrier; AR10 moves the verified staged object aside and installs an identical-byte replacement under the same name. A confirmed rename EIO establishes the cleanup path for both cases. All surviving objects and the original source remain intact through recovery. This qualifies the specified interference boundary. The final inspection-to-unlink race and ownership of unregistered worker residual names remain unresolved and must be qualified before production use.

| Run ID | Observed result |
|---|---|
| `20261222-230337-d0bde805` | AR09 PASS, foreign entry and verified staging object retained, 45 independently verified bytes. |
| `20261222-230338-616164fd` | AR10 PASS, original object aside and substituted stage inode retained, 43 independently verified bytes. |
| `20261222-230345-f36dc666` / `20261222-230403-3a414dbe` | 63/63 quick and history audit PASS, 67 checker controls, 12 confirmed I/O schedules, 114 repeat recoveries across 57 journal cases. 252 attempted bytes, 2,349 independently verified terminal bytes, 17.091 s. Locked offline build and strict Clippy passed. |

Engine SHA-256 `eb6cc6786918f93c6b2704bd5997fae7042406cbd2e368f42d68a598667be79a`; batch `batch-1DdziIXf`, all run evidence retained repository-locally. The registered AR01–11 cases now have local passing evidence at their specified boundaries. G0/G1 remain open. Resume AR12/13 interrupted cancellation cleanup and immutable original outcome, AR14 final binding change, AR15 request replay and AR16 qualified alternate-mount recovery; complete remaining ownership/adapter/capability and two-machine qualification. No external-drive actions.

### G0/G1 checkpoint 9 start · 23 December 2026

Repository-local Btrfs synthetic fixtures on the Intel laptop, source base `e0fb4b1` (local `origin/main` matches). Resume AR14 at the existing `after_parent_sync_before_durable_record` barrier, after initial published-object verification and sync and before final binding revalidation. Confirm both destination identities, bytes, source and empty stage evidence, terminal reason and two unchanged recoveries. Then rerun the entire registered quick suite and history audit. No external-drive actions. Earlier preview-security documentation changes are retained. Results pending.

- `20261223-082355-3f68a2bd`: targeted AR14 PASS, 43 independently verified terminal bytes and two unchanged recoveries. Full suite and history audit started next.

- `20261223-082403-749090ff` / `20261223-082412-e112b5b3`: 64/64 quick cases and 64/64 history audit PASS, 67 checker controls, 256 attempted bytes and 2,392 independently verified bytes in 9.547 seconds. Batch `batch-p9EnlgzV`. Offline locked build passed; engine SHA-256 `23ba4fbf57e9d08f5c3908dbe1b20eafe310a3ae8f438a692007d8e47358abde`. AR14 retained both identical-byte destination inodes and returned `RecoveryRequired:DestinationChanged`.
- Next start: AR15 at `after_final_record_before_result_delivery`. Kill after durable terminal record, submit identical copy request twice, then submit a changed expected-size request under the same journal identity. Compare source/destination, journal and worker state independently.

- `20261223-082454-47e6b804`: AR15 baseline FAIL. Both identical copy submissions returned RecoveryRequired rather than the existing durable receipt (`job already exists; recover instead`). Both names and journal remained intact; changed expected-size request refused. Existing copy dispatch rejected all journal reuse. Corrective work will route only finalized, matching copy requests through existing receipt recovery, with nonterminal requests still requiring explicit recovery.

- `20261223-082516-3e4915bd`: corrective AR15 PASS. Two identical copy submissions returned the same committed identity and Verified observation, changed request refused, exact inventory and journal unchanged and two explicit recoveries passed. Start strict Clippy and complete 65-case qualification and history audit.

- `20261223-082528-a51fd52f` / `20261223-082538-ba0c8785`: corrective 65/65 quick and 65/65 history audit PASS, 67 checker controls, all 12 individual I/O fault schedules confirmed, 118 repeat recoveries across 59 journal cases, plus two matching copy submissions and one changed-request refusal. 260 attempted bytes and 2,431 independently verified terminal bytes in 9.762 seconds. Strict locked offline Clippy and release build passed. Corrected binary SHA-256 `81d3cc6f5a475f15375a98091cbd3f4f308ea45f70973df03c0d5909185c5c9a`. Batch `batch-HMASfPcy`. Evidence reviewed in repository-local `target/file-manager-tests/run-<ID>/` and batch transcripts. No physical-drive endurance or remount performed.

**Decision:** AR14 and AR15 have passing local evidence at the specified boundaries. AR15 covers same-boot finalized copy-request replay, with matching request hash and unchanged journal/namespace. Incomplete jobs still require explicit recovery. G0/G1 remain open. Next AR12/13 (persist and recover the original cancellation disposition through interrupted stage cleanup), AR16 (authorized alternate-mount fixture), and remaining ownership/adapter/capability and both-machine qualification. AR14 covers the post-sync, pre-final-revalidation boundary; the residual final-check-to-commit interference window still requires review.

### G0/G1 checkpoint 10 start · 23 December 2026

Resume AR12/13 on laptop Btrfs from checkpoint 9 working tree, base `e0fb4b1`. Add cancellation plus exact coordinator-kill barriers before and after verified-stage unlink, then verify interrupted inventories, immutable cancellation disposition and two repeat recoveries. First reproduce baseline behavior with the new test-only barriers. No external-drive actions.

- `20261223-083922-99129fc3` (AR12) and `20261223-083924-c32a7746` (AR13): baseline FAIL with test-only consecutive cancellation/kill barriers. Exact interrupted inventories passed, including AR13 second interruption after unlink. Both completed with `Finalized:FailedBeforeCommit` instead of `Finalized:CancelledBeforeCommit`; source and guards remained intact. Original evidence retained. Persist intended cancellation/failure/conflict disposition in cleanup intent and validate it on replay; do not repeat intent or guess the verdict of an unfinished legacy intent.

- `20261223-084023-c3e1ee8f` / `20261223-084024-e55fc7d7`: corrective targeted AR12/13 PASS. Both retained original cancellation disposition and exactly one cleanup intent, preserved original/guard bytes and had two unchanged recovery replays. AR13 confirmed both distinct kill boundaries. Four new independent history controls cover correct cancellation history, changed terminal verdict, invalid disposition and repeated cleanup intent. Start full regression and history audit.

- `20261223-084042-4ca52b09` / `20261223-084053-d8d86d5c`: 67/67 quick and 67/67 history audit PASS, 71 checker controls, 12 confirmed I/O schedules, 122 repeat recoveries across 61 journal cases. 268 attempted bytes, 2,501 independently verified bytes in 10.327 s. Strict Clippy and locked offline release build passed. Engine SHA-256 `81b078ba5a420507d4cf03304dd9f44986cb0a9e53aa0cb028443f6bba6e6adc`, batch `batch-B15JDJgH`.

**Decision:** AR12/13 locally qualified for the verified single staged file and specified cancellation/kill boundaries. G0/G1 remain open. Original disposition is stored in cleanup-intent reason, a resumed intent is not duplicated, and a new finalized disposition must match it. An unresolved legacy intent with no disposition is refused; historical finalized records remain readable. General worker-residual ownership, durable inventory authorization and final inspection-to-unlink race remain open.

### AR16 private mount feasibility · 23 December 2026

The Intel laptop accepted `unshare --user --map-current-user --mount --propagation private true`. Probe whether two bounded tmpfs mounts are possible in an isolated namespace with repository-owned mount points and no root/system-wide operations, before selecting an executable fixture. Results pending.

- Mount utility refused non-root execution; direct mount syscall with the ordinary map-current-user namespace returned EPERM (effective capabilities zero). `--keep-caps` within a fresh private user/mount namespace allowed two 8 MiB tmpfs instances (distinct device IDs 101 and 170), and `setpriv --bounding-set=-all --inh-caps=-all --ambient-caps=-all --no-new-privs` confirmed an ordinary UID 1000 child with zero effective capabilities. Both probe mounts were removed within their private namespace. Proceed with a dedicated AR16 fixture using only namespaced mount authority in the test supervisor and zero capabilities in the engine.

- `20261223-084338-f8ed8087`: AR16 initial harness FAIL before engine invocation. Compared complete observed directory metadata directly against the oracle subset, which intentionally omits changing directory timestamps. Correct to use independent `verify` for expected fields and retain full observed inventories for exact before/after comparison. Synthetic file copies and logs retained.

- `20261223-084404-a94f04c6`: second AR16 harness FAIL after verified publish-intent kill and actual replacement. Initial assertion incorrectly required both device and transient mount ID to change. Linux may reuse mount IDs after unmount. Verify replacement device and inode against the independently retained alternate volume and record mount ID without requiring it to differ. Evidence retained.

- `20261223-084416-5eb34371`: AR16 PASS in fresh private user/mount namespace using two distinct bounded tmpfs instances. Original `{dev:101,ino:5,mount:609}`, alternate `{dev:170,ino:5,mount:609}` (observed mount-ID reuse), restored original `{dev:101,ino:5,mount:609}`. Engine UID 1000, effective/bounding/ambient capabilities all zero. Both filesystem capability probes and 71 checker controls passed. Confirmed coordinator kill at synced publish intent, both alternate-volume recoveries returned `RecoveryRequired`/`fixture identity changed` with zero workers and unchanged journal, exact original and alternate inventories preserved, independent read-back after restoring original passed. Original and alternate snapshot manifests, journal, synthetic copies and transcript retained under the run ID. Host `findmnt` confirmed repository Btrfs after the isolated process exited. No physical disk was mounted or modified.

- `20261223-084447-5c4caa71`: final standalone AR16 rerun after adding script/runner artifact hashes, terminal hash byte count and elapsed time. PASS, 71 checker controls, two recovery refusals and both-volume read-back. Start final full local quick and journal history audit after the runner gained an optional capability-dropping command prefix used only by AR16.

- `20261223-084457-e35dde87` / `20261223-084508-0ae29c9b`: final 67/67 quick and journal-history audit PASS, 71 checker controls, 12 confirmed I/O schedules and 122 repeat recoveries; 268 attempted and 2,501 independently verified bytes in 10.150 s. Batch `batch-kEdjUPxA`. Same checkpoint-10 engine hash. AR16 final run separately verified 82 terminal bytes in 0.536 s (devices 101 and 153, same mount ID 607). Reproduction: `file-manager/build-backend.sh`, then `python3 -B file-manager/run-mount-recovery.py`. Requires existing `unshare`, `setpriv` and usable private user/mount namespaces. A failed or unavailable setup earns no pass. Initial harness failures preserved above.

**Decision:** all AR01–16 have passing preliminary local evidence at their specified boundaries (AR16 separately against real distinct private tmpfs volumes). No physical alternate-drive/remount or home-PC matching candidate testing performed in this checkpoint. G0/G1 remain open. Next prioritize cleanup inventory/worker residual ownership under UP-RS016, actual race around pathname removal and publication acknowledgement, remaining error/capability/schema cases, large bounded-memory short I/O, and matched home-PC qualification. Do not enable real GUI operations.

### G0/G1 checkpoint 11 start · 23 December 2026

Resume UP-RS016 on laptop Btrfs from checkpoint 10 working tree. First introduce a foreign temporary-looking name after durable worker registration but before gate release, then kill the coordinator. Separately introduce a foreign stage/f at the same pre-release barrier and continue. Require preservation of both foreign objects, no public destination, no worker and a stable recovery-required result. This boundary is before worker execution; actual worker-internal rename/unlink cases remain distinct. No external drive actions.

- `20261223-084927-ccc5b22f` (W04) and `20261223-084928-86b69a4a` (W05): baseline FAIL. W04 confirmed injected foreign `.f.unrelated` and exact interrupted inventory, but recovery deleted it and finalized failure. W05 confirmed foreign stage/f before gate, then worker replaced it and coordinator published `Copied`. Both are actual synthetic data-loss observations, evidence retained. Correct pre-release stage binding/inventory revalidation and refuse cleanup of unverified nonempty residue. Keep worker-internal rename/unlink races open.

- `20261223-085007-5d350a59` (W04), `20261223-085007-e7855146` (W05), `20261223-085008-6e7d32fa` (K08) targeted PASS. Both foreign objects preserved. K08 now retains unverified partial output with RecoveryRequired rather than unlinking a filename whose provenance is unknown. K09/10 also require retaining unverified completed output. Begin full regression to reconcile the stricter cleanup contract with existing cases.

- `20261223-085016-034eaf3d`: first full run stopped at K08b (14/15 passed). The worker-only kill left the confirmed two-byte unverified temporary file; the new refusal correctly retained it, while the old fixture required automatic deletion. Reconcile K08b with the same default-deny provenance rule as K08 and rerun.

- `20261223-085028-a21a79dc` / `20261223-085040-1ab16e6c`: corrected 69/69 quick and history audit PASS, 71 checker controls, 276 attempted bytes and 2,595 independently verified terminal bytes in 11.402 s. K08/K08b retain exact two-byte partial, K09/10 retain full unverified object. All other registered outcomes passed. Strict Clippy and locked build passed. Batch `batch-ICbvUXvh`. Rerun private mount AR16 against the changed engine.

- `20261223-085051-4fad15c9`: separate AR16 PASS using checkpoint-11 engine, two recovery refusals and independent both-volume read-back (82 bytes). Final quick run has 12 confirmed I/O schedules and 126 unchanged repeat recoveries across 63 journal cases. Engine SHA-256 `deed6ede7433a161b68fce1cbc5420404997e4978bdb086543377e5e3d7304e5`. Formatting check and `git diff --check` passed.

**Decision:** W04/05 pass at the pre-release worker registration boundary. The coordinator now refuses nonempty staging residue without a durable verified file binding instead of inferring ownership from a conventional temporary filename or worker registration. K08/K08b/K09/K10 intentionally retain data with RecoveryRequired; manual review is required for unknown ownership. Scope does not establish provenance of the later verified inode against a same-user worker-time substitution, nor prevent worker-internal unlink/rename or the final inspection-to-removal race. UP-RS016 and G0/G1 remain open. Next reproduce actual worker temporary-name unlink and internal rename with independently confirmed syscall schedules and inspect worker-exit inventory before coordinator cleanup, then address source-open and cancellation boundaries. No physical-drive actions.

### G0/G1 checkpoint 12 start · 23 December 2026

Use the remaining weekly session for W06, the UP-RS016 worker-internal rename case. On the laptop Btrfs fixture, pause the pinned rsync receiver at its actual temporary-to-stage/f rename, independently create a foreign leaf, resume the actual syscall, inspect its result and both identities before the coordinator verifies or cleans the stage. Require foreign bytes and worker output retained, no public publication and RecoveryRequired. This is a new test-only fault adapter. No external-drive actions.

- `20261223-085425-e0e71cac`: initial W06 harness FAIL before scheduled worker rename evidence. The supervisor attempted to read WorkerRegistered before the coordinator had persisted its first record. Move worker journal lookup to the actual marker observation; no case pass counted.

- `20261223-085433-b5dde074`: W06 reproduced actual loss. Invocation `b5dff1301e1e4cd2ab1066108dc123bf`, rsync receiver PID 16/group 12, temporary `.f.bMlbDl` identity `[49,3051061]` with `new\n`; injected stage/f `[49,3051062]` with `third\n`. The real worker rename returned 0, errno 0. Inspection while the receiver was stopped after rename and again at worker exit (before verification/cleanup) showed stage/f now bound to the original temporary inode, foreign inode absent. Coordinator subsequently returned Finalized:Copied, exit 0, public destination with the worker temporary identity. Source and guards survived; foreign file was lost. The registered test is deliberately red (zero counted passes). The previously qualified 69-case subset used checkpoint-11 fixture revisions. Do not count W06 as an expected success or waive the gate.

- `20261223-085529-d8471920`: corrective test-adapter rerun FAIL with explicit actual rename entry-point marker and new worker-exit barrier reached for success or failure before coordinator cleanup. Reproduced foreign loss and false Copied again; 71 checker controls passed. Only the fault adapter/barrier changed; no worker-authority fix. Start strict offline Clippy and a full quick run, expected to stop at the known registered W06 failure.

- `20261223-085542-2dd09464`: full quick run intentionally stopped at W06, 59/60 attempted passed of 70 registered cases, 240 attempted bytes, 2,229 independently verified bytes, 9.626 s, 71 checker controls. W06 reproduced the same `renameat` success and foreign inode loss before coordinator cleanup. Remaining ten cases not executed in this full run; no history audit started because the quick suite failed. Strict Clippy, offline locked build and strict C interposer compile passed. Engine SHA-256 `2979d081191c9af6600f4859aa2d9f3e71f11d27117ed549cfe0bb31580bf43c`, batch `batch-p3NoJzYb`.

**Decision:** W06 is a confirmed critical data-preservation failure in the pinned worker, reproduced three times on repository-only synthetic files. G0/G1 and all real GUI file operations remain blocked. Do not gloss over W06 by changing the expected verdict or relying on post-exit checks. Revisit worker authority before correction: require the worker to write exclusively to a provably owned object or isolated namespace, with no authority to replace/unlink an unrelated object. Assess a descriptor-bound transfer output and isolation alternatives against the pinned unmodified rsync constraints, metadata preservation, cancellation and large-copy throughput. The next test is temporary-name substitution during the actual worker unlink/error path, followed by the broader source-type/identity and cancellation variants. Evidence and failing run IDs retained. No real data loss or physical-drive action.

### G0/G1 checkpoint 13 start · 23 December 2026

W07 targets UP-RS016 actual worker error cleanup. Inject ENOSPC on the real pinned rsync temporary-file write, pause at its actual unlink/unlinkat of the same temporary name, move the worker inode aside, create independent foreign bytes at the old name, resume actual unlink, then inspect both identities while stopped and before coordinator cleanup. Required outcome preserves both files and source/guards, no publication, RecoveryRequired. Retain W06 as a known failing gate. Repository-local synthetic fixtures only.

- `20261223-090048-81c0dea2`: W07 FAIL on first executable attempt. Invocation `a742553651aa448ba3e12ebc156fe1f5`, pinned rsync receiver PID 36/group 32, two actual write ENOSPC markers on `.f.lneNJO`. Empty original worker inode `[49,3053393]` moved aside, foreign inode `[49,3053394]` containing `third\n` installed under original name. Actual `unlink` returned 0, errno 0; independent after-syscall and worker-exit inventories show original aside intact and foreign inode missing. Final RecoveryRequired and public destination absent, but foreign data was lost. 71 checker controls passed and no case pass counted. Rerun W07 and W06 after shared adapter changes.

- `20261223-090104-e4e2ee8d` (W07) and `20261223-090104-560cf279` (W06): both targeted cases reproduced their respective actual worker loss and failed. Tighten adapter evidence to exactly two validated before/after namespace markers and reject unexpected namespace markers on other invocations. For W07, also perform two read-only recovery replays of the already failed actual inventory, without passing the failed preservation assertion.

- `20261223-090134-c5963193`: final W07 FAIL, exact worker `unlink` succeeded and removed foreign inode. Two subsequent RecoveryRequired replays passed exact actual-inventory/journal comparison, demonstrating that recovery did not cause further changes; the original loss remains a FAIL. `20261223-090135-4935ff9c`: W06 still FAIL with actual rename loss and false Copied. `20261223-090136-a353cd96`: matched ordinary write-ENOSPC control E01 PASS with 35 independently verified bytes and no unexpected namespace marker. All three runs passed 71 checker controls. Same engine SHA-256 `2979d081191c9af6600f4859aa2d9f3e71f11d27117ed549cfe0bb31580bf43c`; locked offline engine build and strict C fault-library compile passed. No new full suite or history audit executed; 71 registered cases now include two known red worker-level regressions.

**Decision:** W07 adds a second confirmed worker-internal data-loss mechanism. Both W06 and W07 must pass through a genuine authority-boundary correction before G1 can close. No coordinator recovery change can undo either worker syscall once it has succeeded. Continue with source-open type/identity substitution and bounded cancellation, then evaluate a descriptor-bound transfer output or isolated worker namespace without granting authority over unrelated staging names. Actual worker cleanup and publication authority remain blocking. No physical drives or real files involved.

### G0/G1 checkpoint 14 start · 23 December 2026

Investigate and correct the shared W06/W07 worker authority gap. Pinned rsync direct `/proc/<parent>/fd/<n>` destination tests: `--inplace` without dereferencing source reported exit 0 with empty output; `--inplace --copy-links` (also with `--insecure-links`) failed exit 23 attempting to unlink proc fd path. Evidence fixture `target/file-manager-tests/fd-probe-50n9qknu`. A private user/mount namespace with source/destination regular files bind-mounted by the supervisor and an ordinary zero-capability rsync `--inplace` child succeeded even after the original destination file was renamed aside and replaced by foreign bytes; pinned original received `new`, foreign stayed `foreign`. Fixture `target/file-manager-tests/fd-bind-probe-p5_jjtud`. Use private descriptor-bound file mounts as the proposed correction, fail closed if isolation cannot be established. Keep worker qualification open until integrated, adversarially tested and audited. No external-drive actions.

Descriptor bind via `/proc/<parent>/fd` from a child user/mount namespace failed EACCES; inheriting the descriptor and binding `/proc/self/fd/N` failed EINVAL for the old mount object. Corrected isolation prototype binds the current namespace pathname, then verifies the alias device/inode against the original still-open file before starting rsync. A private tmpfs directory FD inherited by the zero-capability child provides stable alias paths. Prototype `fd-alias-namespace-8o1qw10p` passed with original renamed aside and foreign replacement preserved. Integrate this candidate with explicit identity checks, fail-closed namespace setup and existing worker supervision.

- `20261223-091056-5e6d5e28`: integrated candidate N01 PASS. Copy-v1 now reserves stage/f exclusively, retains original source/output descriptors in the coordinator, launches a private user/mount namespace wrapper, binds the pathname into private tmpfs only after matching its device/inode against the coordinator descriptor, then runs pinned rsync `--inplace` through an inherited private directory descriptor with all capabilities dropped. Before publication, coordinator verifies the original reserved output inode still occupies the single stage leaf. Setup failure is terminal safe refusal. The experimental tree worker remains unchanged and unqualified. Next requalify W06/W07 at actual bound output write/error boundaries, then reconcile all prior fixtures with the changed worker mechanics.

- `20261223-091229-11a5a17f` (W06) and `20261223-091230-1c35aefa` (W07): corrective targeted PASS. Revised adapters pause actual rsync writes through private bind mount, with the original test threat reproduced by moving the visible reserved output aside and placing foreign bytes at its staging name. Verified receiver identity, zero effective/bounding/ambient capabilities, matching bound inode, successful write or confirmed ENOSPC respectively, both inodes and foreign bytes preserved through worker exit and recovery. Both returned RecoveryRequired and no publication. Historical actual rename/unlink failures remain recorded; the new worker uses in-place bound output, so those previous namespace calls are no longer part of the single-file transfer path. Begin complete regression to reconcile changed reservation and I/O evidence.

- `20261223-091243-dc4cb98c`: first complete run stopped at K05 after 10 passes. The reserved output now exists before worker registration, while old fixture expected an empty stage. Reconcile pre-gate interruption, worker fault and substituted pre-gate inventories with the intentionally precreated output; preserve unknown residue rather than deleting it. Strict Clippy passed.

- `20261223-091352-49574486`: 68/69 attempted passed of 71 registered. All changed worker/cancel/error/interference cases through Q03 passed, including W04–07. X01 source removed before worker creation stopped with RecoveryRequired because an empty reserved output was created despite the original source already being gone. Recheck source binding before reserving output to preserve earlier safe no-residue result. Add read-only remount of isolated source alias and verify it before worker launch.

- `20261223-091426-d3c39e82` (N01) and `20261223-091426-ca49e6c6` (X01): targeted PASS after adding read-only source alias remount with statvfs verification and pre-reservation source identity recheck. Start final Clippy, complete qualification and history audit.

- `20261223-091433-e42853e8` / `20261223-091444-b4d0973a`: final 71/71 quick and 71/71 journal-history audit PASS, 71 checker controls, 13 confirmed I/O schedules (including W07 bound write ENOSPC), 130 repeat recoveries across 65 journal cases, 284 attempted and 2,685 independently verified bytes in 10.597 s. Locked offline release build, strict Clippy, strict C fault interposer compile and formatting passed. Engine SHA-256 `6e69a86fc03357d206166b294b69e41d8d7e58112bd6fcdb3f8ac2e3df35c11f`; batch `batch-CtnPJ0hU`. All evidence retained locally.

**Weekly session stop / resume point:** the user requested stopping at 1% remaining. The single-file worker candidate now passes W06/W07 equivalent bound-write interference tests and the full registered local suite, while the original rename/unlink failures remain in historical evidence. Uses pinned unmodified rsync, exclusive precreated destination inode, private tmpfs alias mounts checked against held original descriptors, read-only source alias, and zero-capability `--inplace` rsync child. Unavailable private namespace or changed identity refuses transfer. No system installation, physical-drive changes or GUI integration. G0/G1 stay open. Next independently review isolation setup and failure behavior (including type checks before opening aliases and same-user path substitution during binding), process lifetime/cancellation, explicit no rename/unlink authority evidence and broader syscall scope, matched AR16 on the new candidate, physical/home-PC qualification, large-file throughput/resource budgets, and last-check-to-removal/publication races. No AR16 rerun, full-drive or live GUI tests on this new engine performed. The experimental tree path does not use the corrected isolation. All changes local/uncommitted, including earlier preview rules. Resume with this ledger and the exact final build before extending scope.
