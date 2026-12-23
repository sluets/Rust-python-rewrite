# First home-PC copy verification run

**21 December 2026 · Preliminary headless backend.** This is the narrow copy-v1 milestone. It copies one synthetic regular file to an absent filename. Existing destinations, multiple items, links, directories, replacement, moves, Trash, archival operations and production data remain outside the implementation. See [the milestone contract](COPY-MILESTONE.md), [validation plan](BACKEND-VALIDATION.md) and [fixture specification](fixtures/copy-v1.json).

## Build on the home machine

Use the repository checkout, after synchronizing the source through Git. The file-manager backend is a separate Rust crate with its own lockfile using only the three existing locked dependencies (libc, serde and serde_json). The resident shell build does not need to stop or restart for this test. The required pinned rsync binary is obtained from the signed Arch package archive inside the ignored research folder, with both package and executable SHA-256 verified. No system package installation. Check that the home system can load the same executable and has the pinned Rust toolchain, existing C compiler, Python 3 and GNU sha256sum.

```sh
cd "$(git rev-parse --show-toplevel)"
./file-manager/prepare-rsync.sh
./file-manager/build-backend.sh
```

If offline Cargo reports a missing crate, use `./file-manager/build-backend.sh --fetch` to obtain only the locked dependencies in the repository-local cache, subject to the PC's existing network policy. The normal build is offline. Neither script installs packages. If the verified rsync does not load on the home PC, stop and resolve the dependency/version mismatch before running the verification suite. Do not silently select another rsync binary.

## Local quick qualification first

```sh
python3 -B file-manager/run-validation.py qualify
python3 -B file-manager/run-validation.py quick
```

Expected results are a passing checker qualification (16 deliberate sabotage tests and clean controls, plus one handled-failure control and a separate capability-probe sabotage) and 48 passing copy-v1 scenarios. A `RecoveryRequired` case can be a passing fixture when that is the exact expected outcome and the recovery data is preserved. Any unexpected error, hash mismatch, missing fault marker, unsafe worker state, invalid journal or wrong result ends the run with a failing status. The runner prints the directory containing logs and fixtures. To replay one deterministic scenario, for example:

```sh
python3 -B file-manager/run-validation.py quick --case K08
```

Test data, logs, journal records, independent manifests and retained failure fixtures are under `target/file-manager-tests/`, ignored by Git. The standalone engine executes the actual qualified rsync, uses private owned staging, verifies its content via GNU SHA-256, synchronizes files and directories, performs no-replace publication and writes durable journal records. The Python test oracle independently verifies the actual filesystem and recorded result. The test-only failure interposer is compiled separately.

## Identify the empty test drive

Run the read-only inventory command and confirm the **exact** mountpoint, filesystem type, UUID, capacity and physical device with the user:

```sh
lsblk -o NAME,PATH,SIZE,FSTYPE,UUID,MOUNTPOINTS
```

Leave the existing filesystem intact. Obtain explicit authorization for writes and removal of the synthetic run-owned fixtures on that volume under the repository-only PC rules. Use a mountpoint and UUID confirmed from the actual hardware. In the commands below, set `test_mount` and `test_uuid` to those values. There is no assumed device name. The harness rejects a mismatched UUID, a non-mountpoint, the repository/system filesystem and a changed mount or run directory identity. Every run uses a fresh `file-manager-run-…` directory on the selected volume. The logs stay inside the repository on a separate filesystem.

```sh
test_mount='/confirmed/mountpoint'
test_uuid='confirmed-filesystem-uuid'
```

After the repository-local quick check passes, run the same cases against synthetic fixtures on the designated drive. This also qualifies the local filesystem's occupied-name and absent-name rename behavior and directory synchronization. Filesystems lacking the first milestone's ordinary-file metadata/rename requirements are reported as unsupported rather than treated as successful. Do not format or change a filesystem to make a qualification pass.

```sh
python3 -B file-manager/run-validation.py quick \
  --drive "$test_mount" --uuid "$test_uuid" --allow-drive-writes
```

Review the result and actual mount identity before proceeding. The `--allow-drive-writes` option authorizes only this harness's synthetic fixtures and cleanup on the designated volume. All test transfers remain single-file new-name copies on the target filesystem. These are not cross-filesystem move tests.

## First overnight run

For the successive overnight and workday runs, see the [extended qualification schedule](BACKEND-VALIDATION.md#extended-qualification-schedule). Select the next workload after reviewing the previous results, rotate seeds and workload profiles, and requalify affected deterministic cases after changes. The longer schedule includes planned adapters and later-gate operations. Run the currently supported commands within their qualified scope.

Choose the duration, operation limit, logical transfer budget, live-data budget and maximum file/staging size after seeing the actual drive capacity and free space on the repository filesystem. The following is a starting eight-hour rolling-batch run. It has a one-second delay between copies, a 64 GiB attempted-transfer limit, a 256 MiB live fixture budget, at most 64 MiB per input file, and at most 128 MiB staging reservation. The run stops at whichever duration, count, budget or failure condition happens first. `PASS` indicates the cases that actually ran passed, and the summary reports the reason the run ended.

```sh
python3 -B file-manager/run-validation.py soak \
  --drive "$test_mount" --uuid "$test_uuid" --allow-drive-writes \
  --seconds 28800 --operations 30000 --seed 20261221 --interval 1 \
  --max-bytes 68719476736 --max-live-bytes 268435456 \
  --max-stage-bytes 134217728 --max-file-bytes 67108864
```

The workload uses deterministic empty files, small files, zeros and pseudorandom content, plus occasional larger files. A logical-byte budget counts attempted payload, with separate measured available-space checks for both filesystems. The runner hashes all expected file contents independently after every operation, rehashes each rolling batch and checks guard files before reclaiming verified fixtures. Source and destination live-byte counts are bounded. The final batch remains for a later read-back, while older batches have already been independently checked and reclaimed. This mode does not claim a post-remount rehash of deleted earlier batches.

If capacity permits and the user wants to rehash the **entire** overnight corpus after a clean remount, use `--retain-all` and choose a much larger explicit live-data budget based on the drive's free space, allowing roughly twice the attempted logical payload plus overhead. For example, a 64 GiB transfer budget may require over 128 GiB live space. The runner stops rather than deletes earlier cases when the retain-all budget is reached. Both modes preserve all available evidence on an unexpected failure. The normal drive free-space reserve is at least 10% of capacity and the log filesystem reserve is at least 1 GiB. No actual disk-full or power-loss testing belongs in the normal overnight run.

The runner prints progress every ten cases, records structured events and per-case manifests, journals, stderr, verification verdicts and periodic process/resource samples. The durable log and retained fixture paths appear at startup and in the run records. Keep the terminal open during the run. `Ctrl+C` marks the run interrupted, stops the active coordinator and checks for residual transfer workers. Preserve the run directory for investigation if it ends early. The current harness supports deterministic single-case replay and seed-based soak case reconstruction; no unattended resumption or automatic deletion of an interrupted run is enabled.

## Morning review and persisted read-back

Inspect `summary.json`, `events.jsonl`, per-case `oracle.json` and `verdict.json`, immutable journal records and any failure stderr files. Record actual operation counts, attempted payload bytes, independently hashed bytes, batch rehash bytes, expected/unexpected failures and resource trends. An interrupted or failed run is not accepted as a full endurance pass. Keep logs and test data until the review is complete.

After the worker has exited and the empty test drive is no longer busy, perform a normal user-authorized clean unmount/remount of that exact drive, using the existing desktop or OS tools. Confirm the drive UUID and expected mount path again. Then run read-back using the printed repository run folder:

```sh
python3 -B file-manager/run-validation.py readback \
  --run target/file-manager-tests/run-<printed-run-id>
```

This reads the retained fixtures, independently compares their manifest and journal identity, verifies guard files and records a separate read-back verdict. It permits a new mount identity when the same verified filesystem/device and fixture inode identities remain valid. An unexpected identity change stops rather than making a guess. A read-back without remount is a logical integrity check; the harness records whether the mount identity changed. A hard power-loss test or actual hot-unplug test is a later controlled VM/removable-media exercise.

An individual failed soak payload can be recreated in a fresh fixture by using its saved generator recipe:

```sh
python3 -B file-manager/run-validation.py replay \
  --run target/file-manager-tests/run-<printed-run-id> --case soak-0000123
```

Do not delete retained failure cases, recovery objects or journals while investigating. Successful completion of this first run provides evidence only for this narrow copy milestone and the evaluated filesystem/toolchain/runtime. It does not approve replacement, moves, archive extraction, permanent deletion, GUI integration or other filesystems.

## Home-PC quick qualification · 21 December 2026

The user designated the empty Samsung SSD 970 EVO 1 TB for synthetic test writes and run-owned fixture cleanup. Inventory identified `<block-device>`, ext4, UUID `<filesystem-uuid>`, mounted at `/confirmed/mountpoint`. The volume held only `lost+found` before the run and had 870 GiB available. The separate repository ext4 filesystem had 1.7 TiB available. The home PC uses an AMD Ryzen 7 7800X3D and Linux 7.3.8-arch1-1.

The installed `/usr/bin/rsync` reported `3.5.2-g41bbd895`, matched the pinned SHA-256 `245d32392d01cab0f3e1fc358c600660a7e7001f304281eb372f962a62c31b0e` byte for byte, and resolved all shared libraries. The runner therefore used `--rsync /usr/bin/rsync` explicitly. The locked offline release build and strict Clippy completed successfully. Source revision `7f300d3` and built engine SHA-256 `2bcf5f8d8e2d527f3fad3f4d51fbf1179832d85f382f9a8f07132445ce014d47` identify this run.

| Check | Run ID | Result |
|---|---|---|
| Independent checker | `20261221-165949-db90c100` | PASS, 16 sabotage cases with clean controls, one expected-failure control, two journal-oracle sabotage checks and separate capability sabotage |
| Repository-local quick | `20261221-165950-df1e2a9e` | PASS, 48/48 in 10.281 s |
| 970 EVO quick | `20261221-170000-5bff0ae1` | PASS, 48/48 in 9.842 s |

Both quick suites independently checked 1,760 terminal bytes and passed all three capability probes (occupied-name and absent-name no-replace, directory synchronization). Expected recovery and cancellation outcomes passed. The run ended without unexpected errors or remaining transfer processes. The drive fixtures remain in `/confirmed/mountpoint/file-manager-run-20261221-170000-5bff0ae1` (1.3 MiB allocated). The complete logs remain under repository-local `target/file-manager-tests/run-<run-id>/`.

Next step is the user-requested evening endurance run. The available capacity permits retain-all mode with a suitably bounded payload and live-data budget, followed by independent read-back after a clean remount. Repeat the drive identity and free-space checks before starting, and use the explicitly verified rsync executable as above. No endurance run or remount was performed during quick qualification.

## Overnight launch · 21 December 2026

The user explicitly authorized the eight-hour retain-all run on the 970 EVO with up to 140 GiB of retained synthetic fixtures. Run `20261221-220909-993c46e8` started at 22:09 local time using the verified `/usr/bin/rsync`, seed 20261221, 64 GiB attempted logical transfer limit, 140 GiB live-data limit, 128 MiB staging limit, 64 MiB file limit, 30,000 operations and one-second interval. Initial qualification passed. The run remains in progress; final evidence and subsequent read-back will be tracked in [TEST-LEDGER.md](TEST-LEDGER.md).

For the morning review, collect drive-health counters before any remount and again after read-back. Compare with the [mid-run SMART baseline](TEST-LEDGER.md#970-evo-hardware-health-baseline--21-december-2026) and check relevant kernel and ext4 error records. Keep any health changes correlated with the run timestamps and failure evidence.

## Round 3 tree-copy qualification · 22 December 2026

The isolated new build avoids modifying the executable already running copy-v1. Build and run repository-local tests with the pinned toolchain and cache:

```sh
CARGO_HOME="$PWD/target/local-cargo" TMPDIR="$PWD/target/local-tmp" \
  CARGO_TARGET_DIR="$PWD/target/file-manager-tree-build" \
  cargo build --offline --locked --release --manifest-path file-manager/backend/Cargo.toml
python3 -B file-manager/run-tree-validation.py quick
python3 -B file-manager/run-tree-validation.py bulk --counts 1000 --seeds 20261222
```

The drive workload requires the prior duration-complete PASS and clean-remount read-back, local tree qualification and an expressly authorized drive. The transition helper waits for the prior summary, captures drive-health data, requests normal unmount/remount through UDisks2, rehashes the previous corpus, performs tree quick qualification and runs the next workload. It stops on an unmet prerequisite, so a denied or failed mount requires review. Set `test_mount`, `test_uuid` and `test_serial` from a fresh inventory before using the example below. Use your own verified prior run ID.

```sh
systemd-inhibit --what=sleep --mode=block \
  --why="File manager tree qualification and endurance" \
  bash file-manager/run-home-tree-round.sh 20261221-220909-993c46e8 \
  "$test_mount" "$test_uuid" "$test_serial"
```

The default bulk workload schedules 12 synthetic trees, three seeds across four sizes, 483,000 source files and 13.34 GiB logical payload. It retains all test roots, verifies each case and rereads the entire corpus at its end. Limits are 100,000 files per tree, up to four counts and three seeds, 64 GiB logical and 140 GiB estimated live data, plus free-space reserves. Per-operation failures stop the run and retain evidence. After the round, use a separately authorized normal clean remount and `python3 -B file-manager/run-tree-validation.py readback --run target/file-manager-tests/run-tree-<id>` for persisted verification. Read-back after an expected interrupted tree validates its retained stage/output and journal; it does not perform automatic recovery. Record results and drive-health deltas in the ledger.

The original copy-v1 run completed with PASS (22,747/22,747) and the normal clean remount and complete 52,295,446,831-byte independent read-back also passed. The five drive tree quick cases passed. Bulk run `run-tree-20261222-061213-52ec6f73` is active, with health snapshots and exact evidence linked in the [test ledger](TEST-LEDGER.md#persisted-read-back-and-round-3-launch--22-december-2026).

The 483,000-file tree workload completed all 12 trees and same-mount retained read-through successfully. The [round 3 completion report](TEST-LEDGER.md#round-3-completion-and-master-plan-reconciliation--22-december-2026) records counters, limitations and evidence paths. Before any new capability workload, follow the work checkout’s master gate order and review the outstanding AR cases. A separate authorized clean-remount read-back of the retained tree corpus is still pending.

## G0 corrective checkpoints · 22 December 2026

The current repository-local candidate passed the 48-case preliminary subset and 44 checker controls; E01–07 actual fault evidence was confirmed and three deliberately invalid schedules rejected. Full details and run IDs are in the [test ledger](TEST-LEDGER.md#g0-checkpoint-2--individual-io-fault-evidence). Further G0 and G1 correction and qualification precede the next endurance round under the [master plan](MASTER-VALIDATION.md#gate-sequence-and-scope). The previous Samsung endurance results remain recorded against their original build.

Checkpoint 3 expands the quick registry to 49, including J04. Run `python3 -B file-manager/run-validation.py quick`, then `python3 -B file-manager/run-validation.py audit-history --run target/file-manager-tests/run-<ID>` for the completed full quick run. The audit reads retained journal evidence only and writes its own repository-local report. The corrected local candidate passed both commands, 60 checker controls and 86 repeat recoveries. G0/G1 remain open.

Checkpoint 4 expands the current local subset to 52 cases with distinct journal and coordinator sync failures and a real short worker write. All 52 quick cases and the separate history audit passed, along with 67 checker controls and 92 repeat recoveries. Further G0/G1 work is required before the next endurance phase.

Checkpoint 5 adds AR06 runtime semantic history refusal. The local batch command `file-manager/run-local-qualification.sh` runs the offline build, full 53-case quick subset and history audit. An optional positive repetition count (for example `file-manager/run-local-qualification.sh 5`) repeats the deterministic suite and audit on fresh repository-local fixtures. It stops at the first failure and prints a batch evidence directory for review. Repeated cases measure reproducibility, with broader workload and gate qualification still pending.
