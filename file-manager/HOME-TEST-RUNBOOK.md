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
