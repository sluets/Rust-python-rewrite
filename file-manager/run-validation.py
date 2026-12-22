#!/usr/bin/env python3
"""Headless copy-v1 qualification, local regressions and bounded drive soak."""
import argparse
import ctypes
import errno
import hashlib
import json
import os
from pathlib import Path
import random
import resource
import selectors
import shutil
import signal
import stat
import subprocess
import sys
import time
import uuid

from verifier import (digest_bytes, directory, identity, make_fixture, manifest_digest,
                      observe, qualify, regular, verify, write_fixture_file)

REPO = Path(__file__).resolve().parent.parent
LOG_ROOT = REPO / "target/file-manager-tests"
ENGINE = REPO / "target/file-manager-build/release/file-manager-copy"
FAULT_LIBRARY = REPO / "target/file-manager-build/fault-inject.so"
RSYNC = REPO / "file-manager/.upstream/rsync-runtime/usr/bin/rsync"
RSYNC_HASH = "245d32392d01cab0f3e1fc358c600660a7e7001f304281eb372f962a62c31b0e"
LIBC = ctypes.CDLL(None, use_errno=True)
MIB = 1024 * 1024
SPEC = json.loads((REPO / "file-manager/fixtures/copy-v1.json").read_text())
SPEC_CASES = {case["id"]: case for case in SPEC["cases"]}


def validate_spec():
    if len(SPEC_CASES) != len(SPEC["cases"]):
        raise RuntimeError("duplicate oracle case ID")
    for name, entry in SPEC["contents"].items():
        data = entry["utf8"].encode()
        if len(data) != entry["size"] or digest_bytes(data) != entry["sha256"]:
            raise RuntimeError(f"oracle content digest or size mismatch: {name}")


def quick_options(case):
    """Translate the declarative case's fault controls into the test adapter."""
    name = case["id"]
    faults = case["faults"]
    initial = {"existing_destination": {"occupied": b"old\n"},
               "privileged_source": {"mode": 0o4755}, "hardlinked_source": {"hardlinked": True}}
    options = dict(initial.get(case["initial"], {}))
    if not faults:
        return options
    first = faults[0]
    point = first["at"]
    if point == "after_publish_intent_before_rename":
        point = "after_sync_and_publish_intent_before_rename"
    action = first["action"]
    injection = {"E01": "stage-write", "E02": "stage-sync", "E03": "publish-rename",
                 "E04": "publish-sync", "E05": "journal-write-1-enospc", "E06": "journal-write-6-eio",
                 "E07": "journal-write-8-enospc", "K07": "worker-wait", "K08": "partial-wait",
                 "K08b": "partial-worker-only"}
    if name in injection:
        return options | {"fault": injection[name]}
    if name in ("W02", "W03"):
        return options | {"barrier_action": "supervisor-death" if name == "W02" else "supervisor-unverifiable"}
    if action == "no_replace_unsupported":
        return options | {"no_replace_supported": False}
    if action == "kill_coordinator":
        options["barrier"] = point
        if len(faults) == 2:
            options["recovery_barrier"] = faults[1]["at"]
        return options
    adapters = {"external_create_destination": ("after_sync_and_publish_intent_before_rename", "conflict"),
                "start_second_coordinator_and_recovery": (point, "compete"),
                "cancel": (point, "cancel"), "external_remove_source": (point, "source-remove"),
                "external_change_source_in_place": ("worker_success_before_staged_record", "source-change"),
                "truncate_new_journal_record_then_kill": (point, "journal-tail"),
                "corrupt_earlier_journal_record_then_kill": ("after_staged_record_before_verification", "journal-corrupt"),
                "fixture_claim_published_without_rename_then_kill": (point, "journal-false-published")}
    if name == "X03":
        options["barrier"] = "after_verification_record_before_sync"
        return options | {"barrier_action": "source-remove"}
    if action not in adapters:
        raise RuntimeError(f"fixture action is not implemented: {name}: {action}")
    barrier, adapter = adapters[action]
    return options | {"barrier": barrier, "barrier_action": adapter}


def emit(log, event, **fields):
    record = {"time_ns": time.time_ns(), "event": event, **fields}
    log.write(json.dumps(record, ensure_ascii=True, sort_keys=True) + "\n")
    log.flush()
    os.fsync(log.fileno())


def durable_json(path, value):
    with path.open("x", encoding="utf-8") as handle:
        json.dump(value, handle, indent=2, sort_keys=True)
        handle.write("\n")
        handle.flush()
        os.fsync(handle.fileno())
    fd = os.open(path.parent, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)


def mounted_identity(path):
    fd = os.open(path, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    try:
        meta = os.fstat(fd)
        lines = Path(f"/proc/self/fdinfo/{fd}").read_text().splitlines()
        mount = next(int(line.split()[1]) for line in lines if line.startswith("mnt_id:"))
        return {"dev": meta.st_dev, "ino": meta.st_ino, "mount": mount}
    finally:
        os.close(fd)


def mount_info(path):
    output = subprocess.check_output(["findmnt", "--json", "--target", str(path),
                                      "--output", "TARGET,SOURCE,FSTYPE,UUID,MAJ:MIN"], text=True)
    mounts = json.loads(output)["filesystems"]
    if len(mounts) != 1:
        raise RuntimeError("ambiguous mount identity")
    info = mounts[0]
    # Btrfs source strings can carry a [/subvolume] suffix and a non-root
    # user may need the udev information supplied by lsblk to resolve UUID.
    source = info.get("source", "").split("[", 1)[0]
    info["device_source"] = str(Path(source).resolve()) if source.startswith("/dev/") else source
    if not info.get("uuid") and source.startswith("/dev/") and Path(source).exists():
        try:
            found = subprocess.check_output(["lsblk", "--noheadings", "--nodeps", "--output", "UUID", "--", source], text=True).strip().splitlines()
            if len(found) == 1 and found[0]:
                info["uuid"] = found[0].strip()
        except (OSError, subprocess.CalledProcessError):
            pass
    return info


def drive_root(args):
    if args.drive is None:
        if args.uuid or args.allow_drive_writes:
            raise RuntimeError("drive options require --drive")
        return None, None
    if not args.allow_drive_writes or not args.uuid:
        raise RuntimeError("external testing requires --drive MOUNT --uuid UUID --allow-drive-writes")
    path = args.drive.resolve(strict=True)
    info = mount_info(path)
    protected = [mount_info(REPO), mount_info(Path("/"))]
    if Path(info["target"]).resolve() != path or info.get("uuid") != args.uuid:
        raise RuntimeError("drive must be the exact mounted filesystem and match the supplied UUID")
    if path == Path("/") or any(info.get(key) and info.get(key) == system.get(key)
                               for system in protected for key in ("uuid", "maj:min", "device_source")):
        raise RuntimeError("refusing repository/system filesystem as an external test drive")
    return path, info


def check_drive(path, initial):
    if mounted_identity(path) != initial:
        raise RuntimeError("test drive mount identity changed; stopping before any further writes")


def capabilities(run_data, rename_override=None):
    root = run_data / "capability-probe"
    root.mkdir(mode=0o700)
    write_fixture_file(root / "stage", b"new\n")
    write_fixture_file(root / "occupied", b"old\n")
    before = {name: identity(root / name) for name in ("stage", "occupied")}
    rename = rename_override or LIBC.renameat2
    if rename_override is None:
        rename.argtypes = [ctypes.c_int, ctypes.c_char_p, ctypes.c_int, ctypes.c_char_p, ctypes.c_uint]
        rename.restype = ctypes.c_int
    fd = os.open(root, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    try:
        value = rename(fd, b"stage", fd, b"occupied", 1)
        if value != -1 or ctypes.get_errno() != errno.EEXIST:
            raise RuntimeError("no-replace occupied-name capability failed")
        try:
            identities_preserved = all(identity(root / name) == expected for name, expected in before.items())
        except FileNotFoundError:
            identities_preserved = False
        if not identities_preserved:
            raise RuntimeError("no-replace changed file identities")
        if (root / "stage").read_bytes() != b"new\n" or (root / "occupied").read_bytes() != b"old\n":
            raise RuntimeError("no-replace changed original contents")
        if rename(fd, b"stage", fd, b"absent", 1) != 0:
            raise OSError(ctypes.get_errno(), "no-replace absent-name capability failed")
        if (root / "absent").read_bytes() != b"new\n" or identity(root / "absent") != before["stage"] or (root / "stage").exists():
            raise RuntimeError("no-replace publication verification failed")
        os.fsync(fd)
    finally:
        os.close(fd)
    return {"no_replace_occupied": True, "no_replace_absent": True, "directory_sync": True}


def read_journal(journal):
    last = None
    request_hash = digest_bytes((journal / "request.json").read_bytes())
    for index, path in enumerate(sorted(journal.glob("record-*.json")), 1):
        envelope = json.loads(path.read_text())
        record = envelope["record"]
        encoded = json.dumps(record, ensure_ascii=False, separators=(",", ":")).encode()
        if path.name != f"record-{index:08d}.json" or record["sequence"] != index or hashlib.sha256(encoded).hexdigest() != envelope["sha256"]:
            raise RuntimeError("invalid journal sequence/checksum")
        if record["request_digest"] != request_hash:
            raise RuntimeError("journal request digest mismatch")
        last = record
    return last


def boot_id():
    return Path("/proc/sys/kernel/random/boot_id").read_text().strip()


def journal_label(record, truncated_tail=False):
    if record is None:
        return "none"
    state = record["state"]
    if state == "Finalized" and record.get("reason") is not None:
        raise RuntimeError("finalized journal carries an unexpected recovery reason")
    if state == "RecoveryRequired" and record.get("verdict") != "RecoveryRequired":
        raise RuntimeError("recovery-required journal has incorrect verdict")
    if state not in ("Finalized", "RecoveryRequired") and record.get("verdict") is not None:
        raise RuntimeError("nonterminal journal carries a terminal verdict")
    discriminator = record.get("verdict") if state == "Finalized" else record.get("reason")
    label = state + (":" + discriminator if discriminator else "")
    return label + ("+truncated_tail" if truncated_tail else "")


def check_journal_label(journal, record, expected):
    truncated = expected.endswith("+truncated_tail")
    if truncated and (journal / "pending-injected-truncated-tail").read_bytes() != b'{"record":':
        raise RuntimeError("incomplete journal tail was not injected")
    actual = journal_label(record, truncated)
    if actual != expected:
        raise RuntimeError(f"journal expected {expected}, got {actual}")
    return actual


def proc_info(pid):
    try:
        fields = Path(f"/proc/{pid}/stat").read_text().rsplit(") ", 1)[1].split()
        return {"pid": pid, "state": fields[0], "ppid": int(fields[1]),
                "group": int(fields[2]), "start": int(fields[19])}
    except (OSError, ValueError, IndexError):
        return None


def process_snapshot():
    return [info for name in os.listdir("/proc") if name.isdigit()
            if (info := proc_info(int(name))) is not None]


def reap_adopted():
    while True:
        try:
            pid, _ = os.waitpid(-1, os.WNOHANG)
            if not pid:
                break
        except ChildProcessError:
            break


def stop_owned_children(journal, log):
    """Called only after the coordinator has been reaped; this harness is a subreaper."""
    try:
        record = read_journal(journal)
    except (ValueError, RuntimeError, OSError, KeyError) as error:
        emit(log, "journal_untrusted_for_worker_recovery", reason=str(error))
        # The outer test supervisor still owns its adopted children. It must
        # not derive authority to signal any unrelated process from corrupt data.
        record = None
    worker = record.get("worker") if record else None
    if worker and worker.get("boot_id") != boot_id():
        # Old journal PIDs cannot establish ownership on this boot. Only our
        # actual adopted children may be signaled in that situation.
        emit(log, "worker_boot_identity_untrusted", worker=worker)
        worker = None
    deadline = time.monotonic() + 5
    while time.monotonic() < deadline:
        reap_adopted()
        snapshot = {p["pid"]: p for p in process_snapshot()}
        owned = set()
        parents = {os.getpid()}
        # Include nested descendants of adopted children, not just their direct parent.
        while parents:
            children = {p["pid"] for p in snapshot.values() if p["ppid"] in parents and p["pid"] not in owned}
            owned.update(children)
            parents = children
        group = [p for p in snapshot.values() if worker and p["group"] == worker["pid"]]
        for member in group:
            matches_leader = member["pid"] == worker["pid"] and member["start"] == worker["start"]
            if not matches_leader and not (member["pid"] in owned and member["start"] >= worker["start"]):
                raise RuntimeError(f"cannot establish worker ownership: {member}")
        remaining = [snapshot[pid] for pid in owned | {p["pid"] for p in group}]
        if not remaining:
            return 0
        for process in remaining:
            if process["state"] == "Z":
                continue
            current = proc_info(process["pid"])
            if current and current["start"] == process["start"]:
                try:
                    os.kill(process["pid"], signal.SIGKILL)
                    emit(log, "worker_terminated", process=process)
                except ProcessLookupError:
                    pass
        time.sleep(0.02)
    raise RuntimeError(f"worker group remains: {remaining}")


def coordinator_parent_guard(parent):
    # The harness is single-threaded. On parent death stop the coordinator.
    if LIBC.prctl(1, signal.SIGKILL, 0, 0, 0) != 0 or os.getppid() != parent:
        os._exit(126)


def supervisor_death(engine, journal, log, unverifiable=False):
    """Exercise the same child setup under a killable nested supervisor."""
    read_fd, write_fd = os.pipe()
    helper = os.fork()
    if helper == 0:
        os.close(read_fd)
        try:
            parent = os.getpid()
            env = os.environ.copy()
            command = [str(engine), "copy", str(journal)]
            if unverifiable:
                env["FM_TEST_WORKER_WAIT"] = "1"
            else:
                command.append("after_registration_before_gate_release")
            with (journal / "stderr.log").open("ab") as stderr:
                coordinator = subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                               stderr=stderr, start_new_session=True, env=env,
                                               preexec_fn=lambda: coordinator_parent_guard(parent))
                if unverifiable:
                    deadline = time.monotonic() + 20
                    while "FM_WORKER_WAIT " not in (journal / "stderr.log").read_text():
                        if time.monotonic() > deadline or coordinator.poll() is not None:
                            raise RuntimeError("worker did not reach supervised start gate")
                        time.sleep(0.01)
                else:
                    barrier = json.loads(coordinator.stdout.readline())
                    if barrier.get("barrier") != "after_registration_before_gate_release":
                        raise RuntimeError("wrong nested supervisor barrier")
                ready = {"coordinator": coordinator.pid, "worker": read_journal(journal)["worker"]}
                os.write(write_fd, json.dumps(ready).encode() + b"\n")
                while True:
                    signal.pause()
        except BaseException as error:
            os.write(write_fd, json.dumps({"error": str(error)}).encode() + b"\n")
        finally:
            os.close(write_fd)
            os._exit(1)
    os.close(write_fd)
    try:
        with os.fdopen(read_fd, "rb") as pipe, selectors.DefaultSelector() as selector:
            selector.register(pipe, selectors.EVENT_READ)
            if not selector.select(timeout=30):
                raise RuntimeError("nested supervisor ready timeout")
            ready = json.loads(pipe.readline())
        if "error" in ready:
            raise RuntimeError(ready["error"])
        emit(log, "fault_fired", action="kill_nested_supervisor", helper=helper, **ready)
    finally:
        try:
            os.kill(helper, signal.SIGKILL)
        except ProcessLookupError:
            pass
        os.waitpid(helper, 0)
    # First establish automatic parent-death termination without using the outer reaper to kill workers.
    deadline = time.monotonic() + 5
    while time.monotonic() < deadline:
        reap_adopted()
        remaining = [p for p in process_snapshot() if p["ppid"] == os.getpid() or p["group"] == ready["worker"]["pid"]]
        if not remaining:
            break
        time.sleep(0.02)
    else:
        stop_owned_children(journal, log)
        raise RuntimeError("nested supervisor death left working processes")
    emit(log, "supervisor_death_reaped", coordinator=ready["coordinator"], worker=ready["worker"])
    if not unverifiable:
        return {"verdict": "Interrupted", "worker_count": 0, "observed_identities": {}}

    # A deliberately mismatched worker identity must block recovery. Use only
    # an isolated child created for this test, never an arbitrary host PID.
    blocker = subprocess.Popen(["/usr/bin/sleep", "30"], start_new_session=True)
    try:
        identity_data = proc_info(blocker.pid)
        record = read_journal(journal)
        record.update(sequence=record["sequence"] + 1,
                      worker={"pid": blocker.pid, "start": identity_data["start"] + 1, "boot_id": boot_id()})
        encoded = json.dumps(record, ensure_ascii=False, separators=(",", ":")).encode()
        envelope = {"record": record, "sha256": hashlib.sha256(encoded).hexdigest()}
        file = journal / f"record-{record['sequence']:08d}.json"
        with file.open("x") as handle:
            json.dump(envelope, handle, separators=(",", ":"))
            handle.flush()
            os.fsync(handle.fileno())
        output = subprocess.run([str(engine), "recover", str(journal)], capture_output=True, timeout=15)
        response = json.loads(output.stdout)
        if response.get("verdict") != "RecoveryRequired" or output.returncode == 0 or blocker.poll() is not None:
            raise RuntimeError("unverifiable worker did not block recovery or was signaled")
        emit(log, "unverifiable_worker_refused", response=response, blocker=blocker.pid)
        # The PID belongs to our disposable blocker, but a previous boot's
        # identity must never authorize signaling or recovery on this boot.
        record["sequence"] += 1
        record["worker"]["boot_id"] = "00000000-0000-0000-0000-000000000000"
        record["worker"]["start"] = identity_data["start"]
        encoded = json.dumps(record, ensure_ascii=False, separators=(",", ":")).encode()
        envelope = {"record": record, "sha256": hashlib.sha256(encoded).hexdigest()}
        file = journal / f"record-{record['sequence']:08d}.json"
        with file.open("x") as handle:
            json.dump(envelope, handle, separators=(",", ":"))
            handle.flush()
            os.fsync(handle.fileno())
        output = subprocess.run([str(engine), "recover", str(journal)], capture_output=True, timeout=15)
        response = json.loads(output.stdout)
        if response.get("verdict") != "RecoveryRequired" or "boot identity" not in response.get("detail", "") or output.returncode == 0 or blocker.poll() is not None:
            raise RuntimeError("foreign boot worker identity did not block recovery safely")
        emit(log, "foreign_boot_worker_refused", response=response, blocker=blocker.pid)
        response.update(exit_code=output.returncode, worker_count=0)
        return response
    finally:
        blocker.kill()
        blocker.wait()


class FaultEvidenceError(RuntimeError):
    pass


def journal_fault_evidence(lines, invocation, pid, journal, requested):
    """Compare one observed journal write fault with the declarative schedule."""
    sequences = {"reserve_intent_write": 1, "publish_intent_write": 6,
                 "durable_commit_record_write": 8}
    sequence = sequences[requested["at"]]
    expected = [invocation, "write", str(pid), str(sequence),
                str(getattr(errno, requested["errno"])), str(journal / f"pending-{pid}-{sequence}")]
    observed = [line.split(" ", 6)[1:] for line in lines if line.startswith("FM_JOURNAL_FAULT ")]
    unexpected = [line for line in lines if line.startswith(("FM_INJECTED ", "FM_IO_FAULT ", "FM_WORKER_WAIT ", "FM_PARTIAL_WAIT "))]
    return {"requested": expected, "observed": observed, "unexpected": unexpected,
            "fault_confirmed": observed == [expected] and not unexpected}


def io_fault_evidence(lines, invocation, pid, worker_group, fixture, requested):
    """Check persistent worker I/O faults or a single coordinator fault."""
    stage = fixture / "dst/.fm-staging-copy-v1"
    destination = fixture / "dst"
    operations = {"stage_write": ("write", "worker"), "staging_file_sync": ("fsync", "worker"),
                  "before_rename": ("renameat2", "coordinator"),
                  "destination_parent_sync_after_rename": ("fsync", "coordinator")}
    operation, role = operations[requested["at"]]
    error = str(getattr(errno, requested["errno"]))
    expected_group = worker_group if role == "worker" else pid
    observed = [line.split(" ", 7)[1:] for line in lines if line.startswith("FM_IO_FAULT ")]
    unexpected = [line for line in lines if line.startswith(("FM_INJECTED ", "FM_JOURNAL_FAULT ", "FM_WORKER_WAIT ", "FM_PARTIAL_WAIT "))]
    confirmed = bool(observed) and expected_group is not None and not unexpected
    occurrences = {}
    for item in observed:
        if len(item) != 7:
            confirmed = False
            continue
        token, actual_operation, actor, group, occurrence, actual_error, target = item
        occurrences[actor] = occurrences.get(actor, 0) + 1
        if role == "worker":
            target_path = Path(target)
            target_matches = target_path.parent == stage and (target_path.name == "f" or target_path.name.startswith(".f."))
            actor_matches = actor.isdecimal() and int(actor) > 0 and actor != str(pid)
        else:
            target_matches = target == (f"{stage / 'f'} -> {destination / 'f'}" if operation == "renameat2" else str(destination))
            actor_matches = actor == str(pid)
        confirmed &= (token == invocation and actual_operation == operation and actor_matches and
                      group == str(expected_group) and occurrence == str(occurrences[actor]) and
                      actual_error == error and target_matches)
    if role == "coordinator" and len(observed) != 1:
        confirmed = False
    return {"requested": requested, "operation": operation, "role": role, "expected_group": expected_group,
            "observed": observed, "unexpected": unexpected, "fault_confirmed": bool(confirmed)}


def invoke(engine, journal, log, operation="copy", barrier=None, barrier_action="kill", fault=None, timeout=120, barrier_timeout=90,
           journal_fault=None, io_fault=None):
    args = [str(engine), operation, str(journal)] + ([barrier] if barrier else [])
    emit(log, "invoke", argv=args)
    parent = os.getpid()
    env = {key: value for key, value in os.environ.items()
           if key not in ("LD_PRELOAD", "LD_LIBRARY_PATH") and not key.startswith(("RSYNC_", "FM_INJECT_", "FM_TEST_"))}
    env["TMPDIR"] = str(REPO / "target/local-tmp")
    invocation = uuid.uuid4().hex
    if fault:
        request = json.loads((journal / "request.json").read_text())
        env.update(LD_PRELOAD=str(FAULT_LIBRARY), FM_INJECT_MODE="partial-wait" if fault == "partial-worker-only" else fault, FM_INJECT_FIXTURE=request["fixture"], FM_INJECT_JOURNAL=str(journal))
        env["FM_INJECT_INVOCATION"] = invocation
    if fault == "worker-wait":
        env["FM_TEST_WORKER_WAIT"] = "1"
    with (journal / "stderr.log").open("ab") as stderr:
        stderr_offset = stderr.tell()
        process = subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=stderr,
                                   start_new_session=True, preexec_fn=lambda: coordinator_parent_guard(parent), env=env)
        output = b""
        fired = False
        partial = None
        observed_identities = {}
        try:
            if barrier:
                with selectors.DefaultSelector() as selector:
                    selector.register(process.stdout, selectors.EVENT_READ)
                    if not selector.select(timeout=barrier_timeout):
                        raise TimeoutError(f"barrier {barrier} not reached")
                line = process.stdout.readline()
                observed = json.loads(line)
                if observed.get("barrier") != barrier:
                    raise RuntimeError(f"expected barrier {barrier}, received {observed}")
                emit(log, "fault_fired", barrier=barrier, action=barrier_action, pid=process.pid)
                fired = True
                fixture = Path(json.loads((journal / "request.json").read_text())["fixture"])
                for alias, relative in (("stage_dir", "dst/.fm-staging-copy-v1"),
                                        ("stage_file", "dst/.fm-staging-copy-v1/f")):
                    path = fixture / relative
                    if path.exists() and not path.is_symlink():
                        observed_identities[alias] = list(identity(path))
                if barrier_action in ("kill", "journal-tail", "journal-corrupt", "journal-false-published"):
                    if barrier_action == "journal-tail":
                        with (journal / "pending-injected-truncated-tail").open("xb") as incomplete:
                            incomplete.write(b'{"record":')
                            incomplete.flush()
                            os.fsync(incomplete.fileno())
                    elif barrier_action == "journal-corrupt":
                        path = journal / "record-00000001.json"
                        with path.open("r+b") as corrupt:
                            corrupt.seek(0)
                            corrupt.write(b"!")
                            corrupt.flush()
                            os.fsync(corrupt.fileno())
                    elif barrier_action == "journal-false-published":
                        record = read_journal(journal)
                        record.update(sequence=record["sequence"] + 1, state="Published")
                        record.pop("reason", None)
                        encoded = json.dumps(record, ensure_ascii=False, separators=(",", ":")).encode()
                        envelope = {"record": record, "sha256": hashlib.sha256(encoded).hexdigest()}
                        path = journal / f"record-{record['sequence']:08d}.json"
                        with path.open("x") as forged:
                            # Keep field order identical to serde's journal encoding.
                            json.dump(envelope, forged, separators=(",", ":"))
                            forged.flush()
                            os.fsync(forged.fileno())
                        descriptor = os.open(journal, os.O_RDONLY | os.O_DIRECTORY)
                        try:
                            os.fsync(descriptor)
                        finally:
                            os.close(descriptor)
                    process.kill()
                elif barrier_action == "conflict":
                    request = json.loads((journal / "request.json").read_text())
                    write_fixture_file(Path(request["fixture"]) / "dst/f", b"third\n")
                    observed_identities["third_file"] = list(identity(Path(request["fixture"]) / "dst/f"))
                    process.stdin.write(b"continue\n")
                    process.stdin.flush()
                elif barrier_action == "tree-conflict":
                    request = json.loads((journal / "request.json").read_text())
                    target = Path(request["fixture"]) / "dst/tree"
                    target.mkdir(mode=0o700)
                    write_fixture_file(target / "old", b"concurrent destination")
                    observed_identities["third_tree"] = list(identity(target))
                    observed_identities["third_file"] = list(identity(target / "old"))
                    process.stdin.write(b"continue\n")
                    process.stdin.flush()
                elif barrier_action == "compete":
                    for rival_operation in ("copy", "recover"):
                        rival = subprocess.run([str(engine), rival_operation, str(journal)], capture_output=True, timeout=10)
                        reply = json.loads(rival.stdout)
                        emit(log, "competing_coordinator", operation=rival_operation, reply=reply, exit_code=rival.returncode)
                        if reply.get("verdict") != "Busy" or rival.returncode == 0:
                            raise RuntimeError("competing coordinator did not reject the active lock")
                    process.stdin.write(b"continue\n")
                    process.stdin.flush()
                elif barrier_action == "cancel":
                    process.stdin.write(b"cancel\n")
                    process.stdin.flush()
                elif barrier_action in ("source-remove", "source-change"):
                    request = json.loads((journal / "request.json").read_text())
                    source = Path(request["fixture"]) / "src/f"
                    if barrier_action == "source-remove":
                        source.unlink()
                    else:
                        source.write_bytes(b"third\n")
                        os.utime(source, ns=(1_700_000_000_000_000_000,) * 2)
                    process.stdin.write(b"continue\n")
                    process.stdin.flush()
                else:
                    raise RuntimeError("unknown barrier action")
                output += line
            if fault in ("worker-wait", "partial-wait", "partial-worker-only"):
                # For the worker-only variant use the same write interposer, but kill its reported receiver PID.
                marker = "FM_WORKER_WAIT " if fault == "worker-wait" else "FM_PARTIAL_WAIT "
                deadline = time.monotonic() + 30
                observed = None
                while time.monotonic() < deadline and process.poll() is None:
                    observed = next((line for line in (journal / "stderr.log").read_text().splitlines() if line.startswith(marker)), None)
                    if observed:
                        break
                    time.sleep(0.01)
                if not observed:
                    raise RuntimeError(f"worker barrier did not fire: {fault}")
                pid = int(observed.split("pid=", 1)[1].split()[0])
                record = read_journal(journal)
                info = proc_info(pid)
                if not record or not record.get("worker") or not info or info["group"] != record["worker"]["pid"]:
                    raise RuntimeError("worker barrier process does not belong to recorded group")
                if marker == "FM_PARTIAL_WAIT ":
                    path = Path(observed.split("path=", 1)[1])
                    fixture = Path(json.loads((journal / "request.json").read_text())["fixture"])
                    if path.parent != fixture / "dst/.fm-staging-copy-v1" or path.read_bytes() != b"ne":
                        raise RuntimeError("partial-write barrier did not produce expected owned bytes")
                    partial = {"name": path.name, "identity": list(identity(path))}
                emit(log, "fault_fired", injected=fault, marker=observed, partial=partial)
                fired = True
                if fault == "partial-worker-only":
                    os.kill(pid, signal.SIGKILL)
                else:
                    process.kill()
            rest, _ = process.communicate(timeout=timeout)
            output += rest
        except BaseException:
            if process.poll() is None:
                process.kill()
                process.wait(timeout=5)
            raise
        finally:
            if process.poll() is None:
                process.kill()
                process.wait(timeout=5)
            worker_count = stop_owned_children(journal, log)
    events = [json.loads(line) for line in output.splitlines() if line]
    results = [event for event in events if "verdict" in event]
    with (journal / "stderr.log").open("rb") as evidence_file:
        evidence_file.seek(stderr_offset)
        evidence_lines = evidence_file.read().decode(errors="replace").splitlines()
    if journal_fault is not None:
        evidence = journal_fault_evidence(evidence_lines, invocation, process.pid, journal, journal_fault)
        emit(log, "journal_fault_evidence", invocation=invocation, role="coordinator", **evidence)
        fired = evidence["fault_confirmed"]
        if not fired:
            raise FaultEvidenceError(f"journal fault did not match requested operation, errno, sequence and target: {evidence}")
    elif io_fault is not None:
        record = read_journal(journal)
        worker = record.get("worker") if record else None
        worker_group = worker["pid"] if worker else None
        fixture = Path(json.loads((journal / "request.json").read_text())["fixture"])
        evidence = io_fault_evidence(evidence_lines, invocation, process.pid, worker_group, fixture, io_fault)
        emit(log, "io_fault_evidence", invocation=invocation, **evidence)
        fired = evidence["fault_confirmed"]
        if not fired:
            raise FaultEvidenceError(f"I/O fault did not match requested operation, role, errno, occurrence and target: {evidence}")
    elif fault and fault not in ("worker-wait", "partial-wait", "partial-worker-only"):
        raise FaultEvidenceError(f"no declarative I/O evidence expectation for {fault}")
    elif not fault and any(line.startswith(("FM_IO_FAULT ", "FM_JOURNAL_FAULT ", "FM_INJECTED ", "FM_PARTIAL_WAIT ", "FM_WORKER_WAIT ")) for line in evidence_lines):
        raise FaultEvidenceError("unexpected injection in invocation without a scheduled I/O fault")
    emit(log, "coordinator_exit", operation=operation, exit_code=process.returncode, events=events,
         fault_fired=fired, worker_count=worker_count)
    if (barrier and barrier_action in ("kill", "journal-tail", "journal-corrupt", "journal-false-published")) or fault in ("worker-wait", "partial-wait"):
        if not fired or process.returncode != -signal.SIGKILL or results:
            raise RuntimeError("kill fault did not produce the required interrupted outcome")
        return {"verdict": "Interrupted", "worker_count": worker_count, "partial": partial,
                "observed_identities": observed_identities}
    if len(results) != 1:
        raise RuntimeError(f"expected exactly one terminal result, got {results}")
    result = results[0]
    result["worker_count"] = worker_count
    result["exit_code"] = process.returncode
    result["observed_identities"] = observed_identities
    return result


def case_recipe(seed, count, size_limit):
    sizes = [0, 1, 4, 4096, 65536, 262144, 1048576, 4 * MIB]
    size = sizes[count % len(sizes)]
    if count % 257 == 256:
        size = 64 * MIB
    elif count % 64 == 63:
        size = 16 * MIB
    return {"seed": seed, "index": count, "size": min(size, size_limit), "kind": "zero" if count % 3 == 0 else "random"}


def case_payload(recipe):
    if recipe["kind"] == "zero":
        return b"\0" * recipe["size"]
    if recipe["kind"] == "random":
        return random.Random(f'{recipe["seed"]}:{recipe["index"]}').randbytes(recipe["size"])
    if recipe["kind"] == "literal":
        return bytes.fromhex(recipe["hex"])
    raise RuntimeError("unknown fixture generator")


def oracle_inventory(inventory_name, initial_name, pre, payload, record=None, observed=None, partial=None):
    """Materialize the declarative inventory without consulting actual file contents."""
    initial_entries = SPEC["common_inventory"] | SPEC["inventories"][initial_name]
    aliases = {entry["identity"]: pre[path]["identity"] for path, entry in initial_entries.items()
               if path in pre and "identity" in pre[path]}
    if record:
        for alias, obj in (("stage_dir", record.get("stage")), ("stage_file", (record.get("staged_file") or {}).get("id"))):
            if obj:
                aliases[alias] = [obj["dev"], obj["ino"]]
    for alias, value in (observed or {}).items():
        if alias in aliases and aliases[alias] != value:
            raise RuntimeError(f"independently observed {alias} differs from recorded identity")
        aliases[alias] = value
    if partial:
        aliases["worker_temp"] = partial["identity"]
    inventory = {}
    for relative, entry in (SPEC["common_inventory"] | SPEC["inventories"][inventory_name]).items():
        path = relative.replace("{stage}", "dst/.fm-staging-copy-v1")
        if "{worker_temp}" in path:
            if not partial:
                raise RuntimeError("partial-worker inventory has no observed temporary name")
            path = path.replace("{worker_temp}", partial["name"])
        object_id = aliases.get(entry["identity"])
        if entry["type"] == "directory":
            inventory[path] = directory(object_id)
            continue
        if entry["type"] != "regular":
            raise RuntimeError(f"unsupported copy-v1 oracle type: {entry['type']}")
        data = payload if entry["content"] == "new" else SPEC["contents"][entry["content"]]["utf8"].encode()
        mode = int(entry.get("mode", SPEC["fixture_rules"]["file_mode"]), 8)
        group = pre[f"{path.split('/')[0]}/guard"]["gid"]
        item = regular(data, mode, identity=object_id, gid=group)
        item["links"] = entry.get("link_count", 1)
        if entry["identity"] == "worker_temp":
            item.pop("mtime_ns")
        inventory[path] = item
    return inventory


def verify_checkpoint(case, journal, spec, state_name, pre, payload, result, log, observed):
    state = SPEC["states"][state_name]
    record = read_journal(journal)
    actual_state = check_journal_label(journal, record, state["journal"])
    inventory = oracle_inventory(state["inventory"], spec["initial"], pre, payload, record,
                                 observed, result.get("partial"))
    # A process killed after persisting Finalized:Copied has interrupted result
    # delivery, even though the durable operation verdict is already Copied.
    expected_result = "Interrupted" if result.get("verdict") == "Interrupted" and state["verdict"] == "Copied" else state["verdict"]
    errors = verify(case, inventory, expected_result, result, manifest_digest(inventory))
    emit(log, "checkpoint_verification", case=spec["id"], expected=state_name,
         journal_state=actual_state, mismatches=errors)
    if errors:
        raise RuntimeError(f"{spec['id']}: checkpoint differs: {errors}")


def run_case(run_data, journals, name, payload, rsync, external, log, barrier=None, expected="Copied", occupied=None, mode=0o644, barrier_action="kill", fault=None, recovery_barrier=None, hardlinked=False, no_replace_supported=True, recipe=None):
    case = run_data / f"case-{name}"
    journal = journals / name
    journal.mkdir(mode=0o700)
    pre = make_fixture(case, payload, occupied=occupied, mode=mode)
    if hardlinked:
        os.link(case / "src/f", case / "src/other")
        pre["src/f"]["links"] = 2
        pre["src/other"] = dict(pre["src/f"])
    request = {"fixture": str(case), "fixture_identity": mounted_identity(case),
               "source_dir": mounted_identity(case / "src"), "dest_dir": mounted_identity(case / "dst"),
               "rsync": str(rsync), "expected_sha256": digest_bytes(payload), "expected_size": len(payload),
               "allow_external": external, "no_replace_supported": no_replace_supported}
    spec = SPEC_CASES.get(name)
    if spec is None:
        if not name.startswith("soak-") or recipe is None:
            raise RuntimeError(f"no declarative oracle for case {name}")
        spec = SPEC_CASES["N01"]
    terminal = SPEC["states"][spec["terminal"]]
    if expected != terminal["verdict"]:
        raise RuntimeError(f"{name}: runner verdict differs from fixture specification")
    initial = oracle_inventory(spec["initial"], spec["initial"], pre, payload)
    if initial != pre:
        raise RuntimeError(f"{name}: generated initial fixture differs from oracle inventory")
    pre = initial
    post = oracle_inventory(terminal["inventory"], spec["initial"], pre, payload)
    pre_digest = manifest_digest(pre)
    post_digest = manifest_digest(post)
    durable_json(journal / "request.json", request)
    durable_json(journal / "oracle.json", {"pre": pre, "pre_digest": pre_digest, "post": post,
                                          "post_digest": post_digest, "verdict": expected,
                                          "payload_recipe": recipe or {"kind": "literal", "hex": payload.hex()},
                                          "barrier": barrier, "barrier_action": barrier_action, "fault": fault})
    emit(log, "case_start", case=name, fixture=str(case), expected=expected, bytes=len(payload), oracle=post_digest)
    clean = verify(case, pre, "NotAttempted", {"verdict": "NotAttempted", "worker_count": 0}, pre_digest)
    if clean:
        raise RuntimeError(f"initial fixture differs from pre-manifest: {clean}")
    if barrier_action in ("supervisor-death", "supervisor-unverifiable"):
        result = supervisor_death(ENGINE, journal, log, barrier_action == "supervisor-unverifiable")
    else:
        journal_fault = next((event for event in spec["faults"] if event["action"] == "inject_journal_errno"), None)
        io_fault = next((event for event in spec["faults"] if event["action"] == "inject_errno"), None)
        try:
            result = invoke(ENGINE, journal, log, barrier=barrier, barrier_action=barrier_action, fault=fault,
                            journal_fault=journal_fault, io_fault=io_fault)
        except FaultEvidenceError as error:
            # An invalid schedule is still evidence. Preserve the full inventory
            # and check the objects these faults may never change.
            actual = observe(case)
            violations = [f"protected object changed: {path}" for path, entry in pre.items()
                          if any(actual.get(path, {}).get(field) != value for field, value in entry.items())]
            if "dst/f" in actual and any(actual["dst/f"].get(field) != value
                                         for field, value in regular(payload, mode).items()):
                violations.append("published destination differs from source manifest")
            emit(log, "invalid_fault_inventory", case=name, inventory=actual, violations=violations,
                 reason=str(error))
            if violations:
                raise RuntimeError(f"{name}: {'; '.join(violations)}; invalid fault evidence: {error}") from error
            raise
    observed = dict(result.get("observed_identities", {}))
    if barrier_action in ("journal-corrupt", "journal-false-published"):
        result = invoke(ENGINE, journal, log, operation="recover")
    elif (barrier and barrier_action in ("kill", "journal-tail")) or fault in ("worker-wait", "partial-wait") or barrier_action == "supervisor-death":
        verify_checkpoint(case, journal, spec, spec["interrupted"], pre, payload, result, log, observed)
        if recovery_barrier:
            result = invoke(ENGINE, journal, log, operation="recover", barrier=recovery_barrier)
            observed.update(result.get("observed_identities", {}))
            verify_checkpoint(case, journal, spec, spec["recovery_interrupted"], pre, payload, result, log, observed)
        result = invoke(ENGINE, journal, log, operation="recover")
    elif fault and result["verdict"] == "RecoveryRequired":
        if result["exit_code"] == 0:
            raise RuntimeError("failed transfer reported zero exit")
        if "interrupted" in spec:
            verify_checkpoint(case, journal, spec, spec["interrupted"], pre, payload, result, log, observed)
        result = invoke(ENGINE, journal, log, operation="recover")
    elif result["verdict"] == "RecoveryRequired" and expected != "RecoveryRequired":
        raise RuntimeError(f"unexpected recovery-required result: {result}")
    if terminal["journal"] == "corrupt_history":
        try:
            read_journal(journal)
        except (ValueError, RuntimeError):
            record = None
        else:
            raise RuntimeError("corrupt journal was accepted")
    else:
        record = read_journal(journal)
    mismatches = []
    if terminal["journal"] != "corrupt_history":
        try:
            check_journal_label(journal, record, terminal["journal"])
        except RuntimeError as error:
            mismatches.append(str(error))
    observed.update(result.get("observed_identities", {}))
    resolved_post = oracle_inventory(terminal["inventory"], spec["initial"], pre, payload, record, observed)
    if set(resolved_post) != set(post) or any(resolved_post[path].get(field) != value for path, entry in post.items() for field, value in entry.items()):
        mismatches.append("resolved inventory differs from predeclared terminal oracle")
    mismatches += verify(case, resolved_post, expected, result, manifest_digest(resolved_post), require_commit=(expected == "Copied"))
    saved_oracle = json.loads((journal / "oracle.json").read_text())
    if saved_oracle["post_digest"] != post_digest or manifest_digest(saved_oracle["post"]) != post_digest:
        mismatches.append("saved oracle changed during operation")
    if expected == "Copied" and result.get("exit_code") != 0:
        mismatches.append("copied result had nonzero exit")
    if expected == "Copied" and (not record or not record.get("staged_file")):
        mismatches.append("copied result missing journaled staged-file identity")
    if expected != "Copied" and result.get("exit_code") == 0:
        mismatches.append("unsuccessful result had zero exit")
    passed = not mismatches
    checked_bytes = sum(entry.get("size", 0) for entry in post.values()) if passed else 0
    result["verified_bytes"] = checked_bytes
    emit(log, "verdict", case=name, pass_=passed, result=result, mismatches=mismatches,
         independently_verified_bytes=checked_bytes)
    durable_json(journal / "verdict.json", {"pass": passed, "result": result, "mismatches": mismatches})
    if not passed:
        raise RuntimeError(f"{name}: {'; '.join(mismatches)}; retained at {case}")
    return case, result


def run_qualification(root, log):
    validate_spec()
    root.mkdir(mode=0o700)
    results = qualify(root)
    for item in results:
        emit(log, "verifier_qualification", **item)
    failures = [item for item in results if not item["clean_control"] or not item["detected"]]
    if failures:
        raise RuntimeError(f"verifier failed qualification: {failures}")
    for record, wrong_label in (({"state": "RecoveryRequired", "reason": "SourceChanged", "verdict": "RecoveryRequired"}, "RecoveryRequired:SourceMissing"),
                                ({"state": "Finalized", "verdict": "Copied"}, "Finalized:FailedBeforeCommit")):
        try:
            check_journal_label(root, record, wrong_label)
        except RuntimeError as error:
            emit(log, "journal_oracle_sabotage", detected=True, reason=str(error))
        else:
            raise RuntimeError("journal oracle accepted incorrect reason or verdict")
    def falsely_claim_no_replace(oldfd, oldname, newfd, newname, flags):
        os.rename(oldname, newname, src_dir_fd=oldfd, dst_dir_fd=newfd)
        ctypes.set_errno(errno.EEXIST)
        return -1

    try:
        capabilities(root, falsely_claim_no_replace)
    except RuntimeError as error:
        if "changed file identities" not in str(error):
            raise
        emit(log, "capability_sabotage", detected=True, reason=str(error))
    else:
        raise RuntimeError("capability probe accepted a false no-replace claim")
    requested = {"at": "reserve_intent_write", "action": "inject_journal_errno", "errno": "ENOSPC"}
    invocation, pid = "qualification-control", 123
    target = root / "pending-123-1"
    marker = f"FM_JOURNAL_FAULT {invocation} write {pid} 1 {errno.ENOSPC} {target}"
    controls = {"correct": [marker], "missing": [], "wrong-operation": [marker.replace(" write ", " fsync ")],
                "wrong-errno": [marker.replace(f" {errno.ENOSPC} ", f" {errno.EIO} ")],
                "wrong-sequence": [marker.replace(" 123 1 ", " 123 8 ")],
                "stale-invocation": [marker.replace(invocation, "previous-invocation")],
                "wrong-pid": [marker.replace(" 123 ", " 124 ")],
                "wrong-target": [marker + ".other"], "duplicate": [marker, marker],
                "unexpected-fault": [marker, "FM_INJECTED stage-sync errno=5"]}
    for name, lines in controls.items():
        evidence = journal_fault_evidence(lines, invocation, pid, root, requested)
        accepted = evidence["fault_confirmed"]
        emit(log, "journal_fault_checker_control", case=name, **evidence)
        if accepted != (name == "correct"):
            raise RuntimeError(f"journal fault checker incorrectly classified {name}")
    worker_request = {"at": "stage_write", "action": "inject_errno", "errno": "ENOSPC"}
    worker_group = 234
    stage_target = root / "dst/.fm-staging-copy-v1/.f.test"
    worker_marker = f"FM_IO_FAULT {invocation} write 235 {worker_group} 1 {errno.ENOSPC} {stage_target}"
    worker_controls = {
        "correct": [worker_marker],
        "persistent-second-occurrence": [worker_marker, worker_marker.replace(" 234 1 ", " 234 2 ")],
        "missing": [], "wrong-operation": [worker_marker.replace(" write ", " fsync ")],
        "wrong-errno": [worker_marker.replace(f" {errno.ENOSPC} ", f" {errno.EIO} ")],
        "wrong-group": [worker_marker.replace(" 234 ", " 567 ")],
        "coordinator-as-worker": [worker_marker.replace(" 235 ", f" {pid} ")],
        "wrong-occurrence": [worker_marker.replace(" 234 1 ", " 234 2 ")],
        "wrong-target": [worker_marker.replace(str(stage_target), str(root / "dst/guard"))],
        "stale-invocation": [worker_marker.replace(invocation, "stale")],
        "unexpected-journal-fault": [worker_marker, marker],
    }
    for name, lines in worker_controls.items():
        evidence = io_fault_evidence(lines, invocation, pid, worker_group, root, worker_request)
        emit(log, "io_fault_checker_control", case=name, **evidence)
        if evidence["fault_confirmed"] != (name in ("correct", "persistent-second-occurrence")):
            raise RuntimeError(f"I/O fault checker incorrectly classified {name}")
    coordinator_request = {"at": "before_rename", "action": "inject_errno", "errno": "EIO"}
    rename_marker = f"FM_IO_FAULT {invocation} renameat2 {pid} {pid} 1 {errno.EIO} {stage_target.parent / 'f'} -> {root / 'dst/f'}"
    coordinator_controls = {"correct": [rename_marker], "duplicate": [rename_marker, rename_marker],
                            "wrong-destination": [rename_marker + ".other"]}
    for name, lines in coordinator_controls.items():
        evidence = io_fault_evidence(lines, invocation, pid, worker_group, root, coordinator_request)
        emit(log, "io_fault_checker_control", case=f"rename-{name}", **evidence)
        if evidence["fault_confirmed"] != (name == "correct"):
            raise RuntimeError(f"rename fault checker incorrectly classified {name}")
    print(f"Verifier qualification PASS ({len(results)} cases)", flush=True)
    print("Capability-probe sabotage PASS", flush=True)
    print(f"Journal fault evidence controls PASS ({len(controls)} cases)", flush=True)
    print(f"I/O fault evidence controls PASS ({len(worker_controls) + len(coordinator_controls)} cases)", flush=True)
    return len(results) + 2 + 1 + len(controls) + len(worker_controls) + len(coordinator_controls)


def safe_remove_case(case, run_root, root_identity, case_identity):
    if mounted_identity(run_root) != root_identity or case.parent != run_root or not case.name.startswith("case-") or case.is_symlink() or mounted_identity(case) != case_identity:
        raise RuntimeError("refusing cleanup of unowned case")
    fd = os.open(run_root, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    # Claim the owned fixture by a no-replace rename, then revalidate its identity.
    claimed = f".cleanup-{case.name}"
    try:
        if LIBC.renameat2(fd, os.fsencode(case.name), fd, os.fsencode(claimed), 1) != 0:
            raise OSError(ctypes.get_errno(), "fixture cleanup reservation failed")
        if mounted_identity(run_root / claimed) != case_identity:
            raise RuntimeError("cleanup identity changed; retained reserved object")
        shutil.rmtree(claimed, dir_fd=fd)
        os.fsync(fd)
    finally:
        os.close(fd)


def read_case(case, journal):
    oracle = json.loads((journal / "oracle.json").read_text())
    verdict = json.loads((journal / "verdict.json").read_text())
    record = read_journal(journal)
    if not verdict["pass"] or not record:
        raise RuntimeError(f"{case.name}: no verified terminal copy record")
    check_journal_label(journal, record, "Finalized:Copied")
    errors = verify(case, oracle["post"], oracle["verdict"], verdict["result"], oracle["post_digest"], True)
    published_id = record["staged_file"]["id"]
    if identity(case / "dst/f") != (published_id["dev"], published_id["ino"]):
        errors.append("published identity differs from journal")
    if errors:
        raise RuntimeError(f"{case.name}: batch/read-back integrity failure: {errors}")
    return sum(entry.get("size", 0) for entry in oracle["post"].values())


def guard_manifest(run_data):
    manifest = {}
    for name, payload in (("guard-a", b"outside fixture guard A\n"), ("guard-b", b"outside fixture guard B\n")):
        path = run_data / name
        write_fixture_file(path, payload)
        manifest[name] = {"sha256": digest_bytes(payload), "identity": list(identity(path))}
    return manifest


def check_guards(run_data, guards):
    for name, expected in guards.items():
        path = run_data / name
        if path.is_symlink() or list(identity(path)) != expected["identity"] or digest_bytes(path.read_bytes()) != expected["sha256"]:
            raise RuntimeError(f"run guard changed: {path}")


def batch_readback(run_data, journals, retained, guards, log, verify_items=None):
    check_guards(run_data, guards)
    expected_names = set(guards) | {"capability-probe"} | {item["case"] for item in retained}
    if {path.name for path in run_data.iterdir()} != expected_names:
        raise RuntimeError("unexpected run-root inventory")
    bytes_hashed = 0
    items = retained if verify_items is None else verify_items
    for item in items:
        case = run_data / item["case"]
        if mounted_identity(case) != item["identity"]:
            raise RuntimeError(f"fixture identity changed: {case}")
        bytes_hashed += read_case(case, journals / item["journal"])
    emit(log, "batch_readback", cases=len(items), bytes_hashed=bytes_hashed, guards_preserved=True)
    return bytes_hashed


def readback_completed_run(run):
    run = run.resolve(strict=True)
    if not run.is_relative_to(LOG_ROOT) or not run.name.startswith("run-"):
        raise RuntimeError("read-back requires a recorded repository run directory")
    saved = json.loads((run / "retained.json").read_text())
    data = Path(saved["data"])
    old_identity = saved["root_identity"]
    actual = mounted_identity(data)
    if (actual["dev"], actual["ino"]) != (old_identity["dev"], old_identity["ino"]):
        raise RuntimeError("retained run identity changed")
    if saved["drive"]:
        current = mount_info(data)
        if current.get("uuid") != saved["drive"].get("uuid") or current["target"] != saved["drive"]["target"]:
            raise RuntimeError("retained drive UUID or mount path changed")
    retained = saved["retained"]
    # A clean remount changes mount IDs; matching volume, device and inode are required.
    for item in retained:
        current = mounted_identity(data / item["case"])
        old = item["identity"]
        if (current["dev"], current["ino"]) != (old["dev"], old["ino"]):
            raise RuntimeError(f"retained case identity changed: {item['case']}")
        item["identity"] = current
    log_path = run / f"readback-{time.time_ns()}.jsonl"
    with log_path.open("x") as log:
        try:
            hashed = batch_readback(data, run / "journals", retained, saved["guards"], log)
        except Exception as error:
            emit(log, "readback_end", outcome="FAIL", reason=str(error))
            raise
        emit(log, "readback_end", outcome="PASS", bytes_hashed=hashed, cases=len(retained),
             mount_changed=actual["mount"] != old_identity["mount"])
    print(f"Read-back PASS: {len(retained)} cases, {hashed} bytes; {log_path}")
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("qualify", "quick", "soak", "readback", "replay"))
    parser.add_argument("--run", type=Path, help="existing soak run for read-only verification after remount")
    parser.add_argument("--case", help="run exactly one named JSON oracle case in quick mode")
    parser.add_argument("--drive", type=Path)
    parser.add_argument("--uuid")
    parser.add_argument("--allow-drive-writes", action="store_true")
    parser.add_argument("--rsync", type=Path, default=RSYNC)
    parser.add_argument("--seconds", type=int, default=60)
    parser.add_argument("--operations", type=int, default=100)
    parser.add_argument("--max-bytes", type=int, default=2 * 1024 * MIB)
    parser.add_argument("--max-live-bytes", type=int, default=256 * MIB)
    parser.add_argument("--max-stage-bytes", type=int, default=128 * MIB)
    parser.add_argument("--max-file-bytes", type=int, default=4 * MIB)
    parser.add_argument("--retain-all", action="store_true", help="keep every verified source/destination for a complete later read-back; stop at live-data budget")
    parser.add_argument("--interval", type=float, default=0.1)
    parser.add_argument("--seed", type=int, default=20261221)
    args = parser.parse_args()
    if args.case and args.mode not in ("quick", "replay"):
        parser.error("--case is valid only with quick or replay mode")
    if args.mode == "readback":
        if args.run is None:
            parser.error("readback requires --run")
        return readback_completed_run(args.run)
    if args.mode == "replay" and (not args.run or not args.case):
        parser.error("replay requires --run and --case")
    if min(args.seconds, args.operations, args.max_bytes, args.max_live_bytes, args.max_stage_bytes, args.max_file_bytes) <= 0 or args.interval < 0:
        parser.error("duration, counts and budgets must be positive; interval nonnegative")
    if args.retain_all and args.mode != "soak":
        parser.error("--retain-all is valid only with soak mode")
    if args.mode == "qualify" and args.drive:
        parser.error("qualification always uses repository-local fixtures")
    if LIBC.prctl(36, 1, 0, 0, 0) != 0:  # PR_SET_CHILD_SUBREAPER
        raise OSError(ctypes.get_errno(), "could not become child subreaper")
    drive, drive_info = drive_root(args)
    LOG_ROOT.mkdir(parents=True, exist_ok=True)
    run_id = time.strftime("%Y%m%d-%H%M%S") + "-" + uuid.uuid4().hex[:8]
    run = LOG_ROOT / f"run-{run_id}"
    run.mkdir(mode=0o700)
    print(f"Run logs: {run}", flush=True)
    started = time.monotonic()
    attempted = completed = verified_bytes = attempted_bytes = batch_hash_bytes = qualification_controls = 0
    outcome = "FAIL"
    reason = ""
    stop_reason = "completed requested tests"
    with (run / "events.jsonl").open("x", encoding="utf-8") as log:
        try:
            evidence_files = [Path(__file__), REPO / "file-manager/verifier.py",
                              REPO / "file-manager/fixtures/copy-v1.json", REPO / "file-manager/fault-inject.c"]
            if FAULT_LIBRARY.is_file():
                evidence_files.append(FAULT_LIBRARY)
            emit(log, "qualification_start", run=run_id, mode=args.mode, seed=args.seed,
                 git_revision=subprocess.check_output(["git", "-C", str(REPO), "rev-parse", "HEAD"], text=True).strip(),
                 repository_mount=mounted_identity(REPO),
                 artifacts={str(path.relative_to(REPO)): digest_bytes(path.read_bytes()) for path in evidence_files})
            qualification_controls = run_qualification(run / "verifier", log)
            if args.mode == "qualify":
                outcome = "PASS"
                return 0
            if not ENGINE.is_file():
                raise RuntimeError("build the copy binary first with file-manager/build-backend.sh")
            rsync = args.rsync.resolve(strict=True)
            if hashlib.sha256(rsync.read_bytes()).hexdigest() != RSYNC_HASH:
                raise RuntimeError("rsync executable does not match qualified SHA-256")
            run_data = (drive / f"file-manager-run-{run_id}") if drive else (run / "data")
            drive_identity = mounted_identity(drive) if drive else None
            if drive:
                check_drive(drive, drive_identity)
                fd = os.open(drive, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
                try:
                    if mounted_identity(drive) != drive_identity:
                        raise RuntimeError("drive changed before run creation")
                    os.mkdir(run_data.name, mode=0o700, dir_fd=fd)
                    os.fsync(fd)
                finally:
                    os.close(fd)
                check_drive(drive, drive_identity)
            else:
                run_data.mkdir(mode=0o700)
            run_identity = mounted_identity(run_data)
            journals = run / "journals"
            journals.mkdir(mode=0o700)
            emit(log, "run_start", run=run_id, mode=args.mode, seed=args.seed, args={key: str(value) if isinstance(value, Path) else value for key, value in vars(args).items()} | {"rsync": str(rsync)},
                 data=str(run_data), drive=drive_info, os=os.uname().release,
                 rsync_sha256=RSYNC_HASH, engine_sha256=hashlib.sha256(ENGINE.read_bytes()).hexdigest(),
                 rsync_version=subprocess.check_output([str(rsync), "--version"], text=True).splitlines()[0],
                 capability=capabilities(run_data))
            print(f"Test data: {run_data}", flush=True)
            if args.mode == "replay" and args.case not in SPEC_CASES:
                previous = args.run.resolve(strict=True)
                if not previous.is_relative_to(LOG_ROOT) or not args.case.startswith("soak-") or "/" in args.case:
                    raise RuntimeError("invalid soak replay selector")
                previous_journal = previous / "journals" / args.case
                oracle = json.loads((previous_journal / "oracle.json").read_text())
                request = json.loads((previous_journal / "request.json").read_text())
                if manifest_digest(oracle["pre"]) != oracle["pre_digest"] or manifest_digest(oracle["post"]) != oracle["post_digest"]:
                    raise RuntimeError("saved oracle checksum mismatch")
                recipe = oracle["payload_recipe"]
                payload = case_payload(recipe)
                if digest_bytes(payload) != request["expected_sha256"] or len(payload) != request["expected_size"]:
                    raise RuntimeError("replayed payload does not match original manifest")
                attempted = 1
                attempted_bytes = len(payload)
                _, result = run_case(run_data, journals, args.case, payload, rsync, bool(drive), log, recipe=recipe)
                completed = 1
                verified_bytes = result["verified_bytes"]
            elif args.mode in ("quick", "replay"):
                cases = [case for case in SPEC["cases"] if not args.case or case["id"] == args.case]
                if not cases:
                    raise RuntimeError(f"unknown case ID: {args.case}")
                for case_spec in cases:
                    if drive:
                        check_drive(drive, drive_identity)
                    name = case_spec["id"]
                    verdict = SPEC["states"][case_spec["terminal"]]["verdict"]
                    attempted += 1
                    payload = SPEC["contents"]["new"]["utf8"].encode()
                    attempted_bytes += len(payload)
                    _, result = run_case(run_data, journals, name, payload, rsync, bool(drive), log,
                                         expected=verdict, **quick_options(case_spec))
                    completed += 1
                    verified_bytes += result["verified_bytes"]
                    print(f"{name} PASS ({verdict}) [{completed}/{len(cases)}]", flush=True)
            else:
                reserve = max(64 * MIB, shutil.disk_usage(run_data).total // 10) if drive else MIB * 128
                guards = guard_manifest(run_data)
                retained = []
                live_bytes = 0
                durable_json(run / "storage.json", {"data": str(run_data), "root_identity": run_identity,
                                                      "drive": drive_info, "guards": guards})
                while attempted < args.operations and time.monotonic() - started < args.seconds:
                    if drive:
                        check_drive(drive, drive_identity)
                    if mounted_identity(run_data) != run_identity:
                        raise RuntimeError("test root identity changed")
                    if shutil.disk_usage(run).free < 1024 * MIB or shutil.disk_usage(run_data).free < reserve + args.max_stage_bytes:
                        raise RuntimeError("free-space reserve reached")
                    remaining = args.max_bytes - attempted_bytes
                    if remaining < 1:
                        stop_reason = "logical transfer budget reached"
                        break
                    size_limit = min(args.max_file_bytes, args.max_stage_bytes, args.max_live_bytes // 3, remaining)
                    recipe = case_recipe(args.seed, attempted, size_limit)
                    payload = case_payload(recipe)
                    cost = len(payload) * 2 + 4096
                    if cost > args.max_live_bytes:
                        raise RuntimeError("live-data budget too small for case")
                    if args.retain_all and live_bytes + cost > args.max_live_bytes:
                        print("Retain-all live-data budget reached; ending without removing verified files", flush=True)
                        emit(log, "budget_reached", kind="live_data", live_bytes=live_bytes, next_case_cost=cost)
                        stop_reason = "retain-all live-data budget reached"
                        break
                    if not args.retain_all and retained and (live_bytes + cost > args.max_live_bytes or len(retained) >= 32):
                        batch_hash_bytes += batch_readback(run_data, journals, retained, guards, log)
                        for item in retained:
                            if drive:
                                check_drive(drive, drive_identity)
                            safe_remove_case(run_data / item["case"], run_data, run_identity, item["identity"])
                        retained.clear()
                        live_bytes = 0
                    name = f"soak-{attempted:07d}"
                    attempted += 1
                    attempted_bytes += len(payload)
                    case, result = run_case(run_data, journals, name, payload, rsync, bool(drive), log, recipe=recipe)
                    completed += 1
                    verified_bytes += result["verified_bytes"]
                    retained.append({"case": case.name, "journal": name, "identity": mounted_identity(case)})
                    live_bytes += cost
                    if args.retain_all and len(retained) % 32 == 0:
                        batch_hash_bytes += batch_readback(run_data, journals, retained, guards, log, retained[-32:])
                    if completed == 1 or completed % 10 == 0:
                        print(f"{completed} verified copies | {verified_bytes} bytes hashed | {time.monotonic()-started:.1f}s", flush=True)
                        usage = resource.getrusage(resource.RUSAGE_SELF)
                        children = resource.getrusage(resource.RUSAGE_CHILDREN)
                        emit(log, "resource_sample", completed=completed, attempted_bytes=attempted_bytes,
                             live_bytes=live_bytes, rss_peak_kib=usage.ru_maxrss, child_rss_peak_kib=children.ru_maxrss,
                             supervisor_cpu_seconds=usage.ru_utime+usage.ru_stime,
                             children_cpu_seconds=children.ru_utime+children.ru_stime, open_fds=len(os.listdir("/proc/self/fd")),
                             test_free=shutil.disk_usage(run_data).free, log_free=shutil.disk_usage(run).free)
                    time.sleep(args.interval)
                if stop_reason == "completed requested tests":
                    stop_reason = "operation limit reached" if attempted >= args.operations else "duration reached"
                if retained:
                    batch_hash_bytes += batch_readback(run_data, journals, retained, guards, log)
                durable_json(run / "retained.json", {"data": str(run_data), "root_identity": run_identity,
                                                       "drive": drive_info, "guards": guards, "retained": retained})
                print(f"Retained {len(retained)} verified cases for later independent read-back", flush=True)
            if completed == 0:
                raise RuntimeError("no requested copy operations completed")
            outcome = "PASS"
        except KeyboardInterrupt:
            outcome, reason = "INTERRUPTED", "operator interrupted"
        except FaultEvidenceError as error:
            outcome, reason = "INVALID", str(error)
            print(f"INVALID: {reason}", file=sys.stderr, flush=True)
        except Exception as error:
            reason = str(error)
            print(f"FAIL: {reason}", file=sys.stderr, flush=True)
        finally:
            summary = {"run_id": run_id, "outcome": outcome, "attempted": attempted, "completed": completed,
                       "attempted_logical_bytes": attempted_bytes, "verified_bytes": verified_bytes,
                       "batch_rehashed_bytes": batch_hash_bytes, "elapsed_seconds": round(time.monotonic() - started, 3),
                       "reason": reason, "stop_reason": stop_reason if outcome == "PASS" else outcome.lower(),
                       "qualification_controls": qualification_controls,
                       "scope": "checker qualification only" if args.mode == "qualify" else "single-file new-name copy; preliminary qualification"}
            emit(log, "run_end", **summary)
            durable_json(run / "summary.json", summary)
            print(json.dumps(summary, indent=2), flush=True)
    return 0 if outcome == "PASS" else 1


if __name__ == "__main__":
    sys.exit(main())
