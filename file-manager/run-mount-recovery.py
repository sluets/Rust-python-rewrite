#!/usr/bin/env python3
"""AR16: real same-path replacement of two disposable private tmpfs volumes."""
import ctypes
import importlib.util
import os
from pathlib import Path
import shutil
import subprocess
import sys
import time
import uuid

from verifier import make_fixture, manifest_digest, observe, verify

RUNNER_PATH = Path(__file__).resolve().with_name("run-validation.py")
RUNNER_SPEC = importlib.util.spec_from_file_location("copy_validation", RUNNER_PATH)
runner = importlib.util.module_from_spec(RUNNER_SPEC)
RUNNER_SPEC.loader.exec_module(runner)

MS_NOSUID = 2
MS_NODEV = 4
MS_NOEXEC = 8
MS_BIND = 4096
DROP_CAPABILITIES = ("setpriv", "--bounding-set=-all", "--inh-caps=-all",
                     "--ambient-caps=-all", "--no-new-privs")
LIBC = runner.LIBC
LIBC.mount.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_char_p,
                       ctypes.c_ulong, ctypes.c_char_p]
LIBC.umount2.argtypes = [ctypes.c_char_p, ctypes.c_int]


def mount(source, target, filesystem, flags, options=None):
    if LIBC.mount(os.fsencode(source), os.fsencode(target), filesystem, flags, options):
        raise OSError(ctypes.get_errno(), "private fixture mount failed", str(target))


def unmount(target):
    if LIBC.umount2(os.fsencode(target), 0):
        raise OSError(ctypes.get_errno(), "private fixture unmount failed", str(target))


def namespace(name):
    return os.readlink(f"/proc/self/ns/{name}")


def private_run(run, parent_mount, parent_user):
    if (namespace("mnt") == parent_mount or namespace("user") == parent_user
            or os.geteuid() == 0 or run.parent != runner.LOG_ROOT
            or run.resolve() != run or not run.name.startswith("run-")):
        raise RuntimeError("AR16 requires a fresh private non-root namespace and repository run directory")
    started = time.monotonic()
    if LIBC.prctl(36, 1, 0, 0, 0) != 0:
        raise OSError(ctypes.get_errno(), "could not become child subreaper")
    if runner.digest_bytes(runner.RSYNC.read_bytes()) != runner.RSYNC_HASH:
        raise RuntimeError("rsync does not match the qualified executable")
    status = subprocess.check_output([*DROP_CAPABILITIES, "cat", "/proc/self/status"], text=True)
    capabilities = {line.split(":", 1)[0]: line.split(":", 1)[1].strip()
                    for line in status.splitlines() if line.startswith(("CapEff:", "CapBnd:", "CapAmb:"))}
    if len(capabilities) != 3 or any(int(value, 16) for value in capabilities.values()):
        raise RuntimeError("engine capability-drop control failed")
    volume_a, volume_b, target = (run / name for name in ("volume-a", "volume-b", "case-AR16"))
    for point in (volume_a, volume_b, target):
        point.mkdir(mode=0o700)
    journal = run / "journals" / "AR16"
    journal.mkdir(mode=0o700, parents=True)
    mounts = []
    with (run / "events.jsonl").open("x", encoding="utf-8") as log:
        runner.emit(log, "run_start", case="AR16", mount_namespace=namespace("mnt"),
                    user_namespace=namespace("user"), uid=os.geteuid(), engine_capabilities=capabilities,
                    engine_sha256=runner.digest_bytes(runner.ENGINE.read_bytes()), rsync_sha256=runner.RSYNC_HASH,
                    fixture_script_sha256=runner.digest_bytes(Path(__file__).read_bytes()),
                    runner_sha256=runner.digest_bytes(RUNNER_PATH.read_bytes()), seed=runner.SPEC["seed"])
        try:
            for point in (volume_a, volume_b):
                mount("tmpfs", point, b"tmpfs", MS_NOSUID | MS_NODEV | MS_NOEXEC, b"size=8388608,mode=0700")
                mounts.append(point)
            if volume_a.stat().st_dev == volume_b.stat().st_dev:
                raise RuntimeError("private volumes do not have distinct filesystem identities")
            original, alternate = volume_a / "fixture", volume_b / "fixture"
            qualification = runner.run_qualification(run / "verifier", log)
            for point in (volume_a, volume_b):
                runner.emit(log, "mount_capability", path=str(point), capabilities=runner.capabilities(point))
            payload = b"new\n"
            pre = make_fixture(original, payload)
            other = make_fixture(alternate, b"other\n", occupied=b"third\n")
            initial_result = {"verdict": "NotAttempted", "worker_count": 0}
            for source, expected in ((original, pre), (alternate, other)):
                errors = verify(source, expected, "NotAttempted", initial_result, manifest_digest(expected))
                if errors:
                    raise RuntimeError(f"initial fixture inventory mismatch: {errors}")
            original_other = observe(alternate)
            mount(original, target, None, MS_BIND)
            mounts.append(target)
            original_binding = runner.mounted_identity(target)
            request = {"fixture": str(target), "fixture_identity": original_binding,
                       "source_dir": runner.mounted_identity(target / "src"),
                       "dest_dir": runner.mounted_identity(target / "dst"), "rsync": str(runner.RSYNC),
                       "expected_sha256": runner.digest_bytes(payload), "expected_size": len(payload),
                       "allow_external": False, "no_replace_supported": True}
            runner.durable_json(journal / "request.json", request)
            runner.durable_json(journal / "oracle.json", {"original_pre": pre, "alternate_pre": other,
                                "interrupted_state": "publish_intent_kill", "terminal_verdict": "RecoveryRequired"})
            result = runner.invoke(runner.ENGINE, journal, log, barrier="after_sync_and_publish_intent_before_rename",
                                   command_prefix=DROP_CAPABILITIES)
            runner.verify_checkpoint(target, journal, {"id": "AR16", "initial": "source_only"},
                                     "publish_intent_kill", pre, payload, result, log, result["observed_identities"])
            expected_a = runner.oracle_inventory("stage_complete", "source_only", pre, payload,
                                                 runner.read_journal(journal), result["observed_identities"])
            original_interrupted = observe(target)
            journal_before = runner.journal_inventory(journal)
            runner.durable_json(run / "interrupted-manifest.json", {"original": original_interrupted, "alternate": original_other,
                                "journal": journal_before})
            unmount(target)
            mounts.pop()
            mount(alternate, target, None, MS_BIND)
            mounts.append(target)
            replacement_binding = runner.mounted_identity(target)
            alternate_identity = runner.mounted_identity(alternate)
            runner.emit(log, "mount_replaced", original=original_binding, alternate=replacement_binding,
                        independently_mounted_alternate=alternate_identity, path=str(target))
            if (replacement_binding["dev"] == original_binding["dev"]
                    or replacement_binding["dev"] != alternate_identity["dev"]
                    or replacement_binding["ino"] != alternate_identity["ino"]):
                raise RuntimeError("same-path alternate volume replacement was not observed")
            for attempt in (1, 2):
                refusal = runner.invoke(runner.ENGINE, journal, log, operation="recover", command_prefix=DROP_CAPABILITIES)
                errors = verify(original, expected_a, "RecoveryRequired", refusal, manifest_digest(expected_a))
                errors += verify(target, other, "RecoveryRequired", refusal, manifest_digest(other))
                if observe(original) != original_interrupted or observe(target) != original_other:
                    errors.append("full observed inventory changed")
                if (refusal.get("exit_code") == 0 or "fixture identity changed" not in refusal.get("detail", "")
                        or runner.journal_inventory(journal) != journal_before):
                    errors.append("mount recovery did not refuse with unchanged journal")
                runner.emit(log, "mount_recovery", attempt=attempt, result=refusal, mismatches=errors,
                            original=observe(original), alternate=observe(target))
                if errors:
                    raise RuntimeError(f"AR16 recovery verification failed: {errors}")
            unmount(target)
            mounts.pop()
            mount(original, target, None, MS_BIND)
            mounts.append(target)
            restored = runner.mounted_identity(target)
            if restored["dev"] != original_binding["dev"] or restored["ino"] != original_binding["ino"]:
                raise RuntimeError("original volume not restored at the original path")
            final_a, final_b = observe(target), observe(alternate)
            if (final_a != original_interrupted or final_b != original_other or runner.journal_inventory(journal) != journal_before):
                raise RuntimeError("final restored-volume read-back did not match both inventories")
            runner.check_copy_history(runner.read_journal_records(journal))
            runner.durable_json(run / "readback-manifest.json", {"original": final_a, "alternate": final_b,
                                "original_binding": original_binding, "alternate_binding": replacement_binding,
                                "restored_binding": restored})
            runner.emit(log, "restored_volume_readback", original=restored, original_digest=manifest_digest(final_a),
                        alternate_digest=manifest_digest(final_b), journal_unchanged=True)
        finally:
            # Preserve the synthetic data as copies and independent original identities in logs.
            # Private tmpfs instances themselves disappear when the namespace exits.
            try:
                for source, name in ((volume_a / "fixture", "retained-a"), (volume_b / "fixture", "retained-b")):
                    if source.is_dir():
                        shutil.copytree(source, run / name, symlinks=True)
            finally:
                for point in reversed(mounts):
                    unmount(point)
        runner.durable_json(run / "summary.json", {"run_id": run.name.removeprefix("run-"), "case": "AR16",
                            "outcome": "PASS", "qualification_controls": qualification,
                            "recovery_refusals": 2, "both_volume_readback": "PASS",
                            "verified_terminal_bytes": sum(entry.get("size", 0) for inventory in (final_a, final_b)
                                                           for entry in inventory.values()),
                            "elapsed_seconds": round(time.monotonic() - started, 3)})
        print("AR16 PASS: both distinct volumes preserved through two refusals and restored-volume read-back", flush=True)
    return 0


def main():
    if len(sys.argv) == 5 and sys.argv[1] == "--private":
        return private_run(Path(sys.argv[2]), sys.argv[3], sys.argv[4])
    if len(sys.argv) != 1:
        raise SystemExit("Usage: python3 -B file-manager/run-mount-recovery.py")
    runner.LOG_ROOT.mkdir(parents=True, exist_ok=True)
    run = runner.LOG_ROOT / f"run-{time.strftime('%Y%m%d-%H%M%S')}-{uuid.uuid4().hex[:8]}"
    run.mkdir(mode=0o700)
    print(f"Run logs: {run}", flush=True)
    result = subprocess.run(["unshare", "--user", "--map-current-user", "--keep-caps", "--mount", "--propagation", "private",
                             sys.executable, "-B", str(Path(__file__).resolve()), "--private", str(run),
                             namespace("mnt"), namespace("user")], capture_output=True, text=True)
    (run / "console.log").write_text(result.stdout + result.stderr)
    print(result.stdout, end="", flush=True)
    print(result.stderr, end="", file=sys.stderr, flush=True)
    if not (run / "summary.json").exists():
        runner.durable_json(run / "summary.json", {"run_id": run.name.removeprefix("run-"), "case": "AR16",
                            "outcome": "FAIL", "exit_code": result.returncode, "reason": result.stderr})
    return result.returncode


if __name__ == "__main__":
    sys.exit(main())
