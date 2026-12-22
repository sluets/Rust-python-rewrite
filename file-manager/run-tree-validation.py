#!/usr/bin/env python3
"""Independent new-name tree-copy qualification with retained synthetic corpora."""
import argparse
import importlib.util
import json
import os
from pathlib import Path
import random
import resource
import shutil
import sys
import time
import uuid

from verifier import directory, digest_bytes, identity, manifest_digest, regular, verify, write_fixture_file, MTIME_NS

spec = importlib.util.spec_from_file_location("copy_validation", Path(__file__).with_name("run-validation.py"))
validation = importlib.util.module_from_spec(spec)
spec.loader.exec_module(validation)
ENGINE = validation.REPO / "target/file-manager-tree-build/release/file-manager-copy"
GIB = 1024 ** 3
STAGE = ".fm-staging-tree-v1"


def recipe(index):
    size = (0, 1, 37, 4096, 16384, 65536, 512, 256)[index % 8]
    if index % 1000 == 999:
        size = 16 * 1024 ** 2
    elif index % 128 == 127:
        size = 256 * 1024
    category = ("music/Artist/Album", "wallpapers/Season", ".config/app/settings/deep", ".config/app/cache")[index % 4]
    return f"{category}/group-{index // 128:05d}/file {index:08d}", size, 0o600 if index % 3 == 0 else 0o644


def logical_size(count):
    return sum(recipe(index)[1] for index in range(count))


def create_fixture(case, count, seed, check_identity):
    case.mkdir(mode=0o700)
    for relative in ("src", "dst", "src/tree"):
        (case / relative).mkdir(mode=0o700)
    root = case / "src/tree"
    manifest = {}
    expected = {relative: directory(identity(case / relative)) for relative in ("src", "dst")}
    for relative, data in (("src/guard", b"source guard\n"), ("dst/guard", b"destination guard\n")):
        write_fixture_file(case / relative, data)
        expected[relative] = regular(data, identity=identity(case / relative), gid=(case / relative).stat().st_gid)
    directories = {"", "empty/subdir"}
    for index in range(count):
        if index % 1000 == 0:
            check_identity()
        if index and index % 10000 == 0:
            print(f"  Generated {index:,}/{count:,} source files", flush=True)
        name, size, mode = recipe(index)
        path = Path(name)
        directories.update(str(parent) for parent in path.parents if str(parent) != ".")
        destination = root / path
        destination.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
        data = (b"\0" * size if index % 3 == 0 else random.Random(f"{seed}:{index}").randbytes(size))
        write_fixture_file(destination, data, mode)
        manifest[name] = {"kind": "regular", "mode": mode, "size": size, "mtime_ns": MTIME_NS, "sha256": digest_bytes(data)}
        expected[f"src/tree/{name}"] = regular(data, mode, identity(destination), destination.stat().st_gid)
    (root / "empty/subdir").mkdir(mode=0o700, parents=True)
    directories.add("empty")
    for relative in sorted(directories, key=lambda value: len(Path(value).parts), reverse=True):
        path = root / relative
        path.chmod(0o700)
        os.utime(path, ns=(MTIME_NS, MTIME_NS))
        fd = os.open(path, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
        try:
            os.fsync(fd)
        finally:
            os.close(fd)
        manifest[relative] = {"kind": "directory", "mode": 0o700, "size": 0, "mtime_ns": MTIME_NS, "sha256": ""}
        expected["src/tree" + (f"/{relative}" if relative else "")] = directory(identity(path)) | {"mtime_ns": MTIME_NS, "gid": path.stat().st_gid}
    return manifest, expected


def target_inventory(pre, destination, gid):
    result = dict(pre)
    for name, entry in pre.items():
        if name == "src/tree" or name.startswith("src/tree/"):
            copied = {field: value for field, value in entry.items() if field != "identity"}
            copied["gid"] = gid
            result[destination + name.removeprefix("src/tree")] = copied
    return result


def check(case, expected, outcome, response, require_commit=False):
    errors = verify(case, expected, outcome, response, manifest_digest(expected), require_commit)
    if errors:
        raise RuntimeError("; ".join(errors[:20]))
    return sum(entry.get("size", 0) for entry in expected.values())


def run_case(run_data, journals, label, count, seed, args, log, check_identity, fault=None):
    case = run_data / f"case-{label}"
    journal = journals / label
    journal.mkdir(mode=0o700)
    manifest, pre = create_fixture(case, count, seed, check_identity)
    manifest_path = journal / "tree-manifest.json"
    validation.durable_json(manifest_path, manifest)
    request = {"fixture": str(case), "fixture_identity": validation.mounted_identity(case),
               "source_dir": validation.mounted_identity(case / "src"), "dest_dir": validation.mounted_identity(case / "dst"),
               "rsync": str(args.rsync), "expected_sha256": digest_bytes(manifest_path.read_bytes()),
               "expected_size": logical_size(count), "allow_external": bool(args.drive), "no_replace_supported": True, "tree": True}
    if fault == "conflict":
        (case / "dst/tree").mkdir(mode=0o700)
        sentinel = case / "dst/tree/old"
        write_fixture_file(sentinel, b"existing content")
        pre["dst/tree"] = directory(identity(case / "dst/tree"))
        pre["dst/tree/old"] = regular(b"existing content", identity=identity(sentinel), gid=sentinel.stat().st_gid)
    destination = f"dst/{STAGE}" if fault in ("tree_before_publish", "tree-conflict") else "dst/tree"
    post = pre if fault == "conflict" else target_inventory(pre, destination, (case / "dst").stat().st_gid)
    if fault == "tree-conflict":
        post["dst/tree"] = directory()
        post["dst/tree/old"] = regular(b"concurrent destination", gid=(case / "dst").stat().st_gid)
    expected = "Conflict" if fault == "conflict" else "RecoveryRequired" if fault == "tree-conflict" else "Interrupted" if fault else "Copied"
    oracle = {"pre": pre, "pre_digest": manifest_digest(pre), "post": post, "post_digest": manifest_digest(post), "expected": expected, "seed": seed, "files": count, "fault": fault}
    validation.durable_json(journal / "request.json", request)
    validation.durable_json(journal / "oracle.json", oracle)
    check(case, pre, "NotAttempted", {"verdict": "NotAttempted", "worker_count": 0})
    validation.emit(log, "case_start", case=label, files=count, seed=seed, attempted_logical_bytes=request["expected_size"], fault=fault)
    check_identity()
    barrier = "tree_before_publish" if fault == "tree-conflict" else fault if fault and fault.startswith("tree_") else None
    reply = validation.invoke(ENGINE, journal, log, operation="tree-copy", barrier=barrier,
                              barrier_action="tree-conflict" if fault == "tree-conflict" else "kill",
                              timeout=7200, barrier_timeout=7200)
    record = validation.read_journal(journal)
    if fault == "conflict":
        if record is not None or reply.get("exit_code") == 0:
            raise RuntimeError("conflict changed journal or returned success")
    elif fault:
        if not record or record["state"] != "StagingSynced" or not record.get("stage") or reply["worker_count"] != 0:
            raise RuntimeError("interruption did not preserve the expected publication intent")
    else:
        if not record or record["state"] != "Finalized" or record["verdict"] != "Copied" or reply.get("exit_code") != 0:
            raise RuntimeError("missing successful durable journal")
    if fault == "tree-conflict":
        if reply.get("exit_code") == 0:
            raise RuntimeError("concurrent conflict reported success")
        post["dst/tree"] = post["dst/tree"] | {"identity": reply["observed_identities"]["third_tree"]}
        post["dst/tree/old"] = post["dst/tree/old"] | {"identity": reply["observed_identities"]["third_file"]}
    if fault != "conflict":
        root_id = validation.mounted_identity(case / destination)
        if root_id != record["stage"] or root_id != record["staged_file"]["id"]:
            raise RuntimeError("published or retained stage identity differs from journal")
        post[destination] = post[destination] | {"identity": [root_id["dev"], root_id["ino"]]}
    hashed = check(case, post, expected, reply, require_commit=not fault)
    if manifest_digest(json.loads((journal / "oracle.json").read_text())["post"]) != oracle["post_digest"] or digest_bytes(manifest_path.read_bytes()) != request["expected_sha256"]:
        raise RuntimeError("oracle changed during operation")
    validation.durable_json(journal / "verdict.json", {"pass": True, "result": reply, "verified_bytes": hashed, "resolved_post": post, "resolved_digest": manifest_digest(post)})
    validation.emit(log, "verdict", case=label, pass_=True, checked_bytes=hashed, files=count, result=reply)
    print(f"{label}: PASS | {count} files | {hashed:,} bytes independently checked", flush=True)
    return {"case": case.name, "journal": label, "identity": validation.mounted_identity(case), "files": count, "verified_bytes": hashed}


def reread(run, saved, log):
    data = Path(saved["data"])
    actual = validation.mounted_identity(data)
    old = saved["root_identity"]
    if (actual["dev"], actual["ino"]) != (old["dev"], old["ino"]):
        raise RuntimeError("run root identity changed")
    if saved["drive"]:
        current = validation.mount_info(data)
        if any(current.get(key) != saved["drive"].get(key) for key in ("uuid", "target", "device_source")):
            raise RuntimeError("drive identity changed")
    validation.check_guards(data, saved["guards"])
    if {p.name for p in data.iterdir()} != set(saved["guards"]) | {"capability-probe"} | {item["case"] for item in saved["cases"]}:
        raise RuntimeError("unexpected tree run inventory")
    byte_count = 0
    for item in saved["cases"]:
        case = data / item["case"]
        old_case = item["identity"]
        new = validation.mounted_identity(case)
        if (new["dev"], new["ino"]) != (old_case["dev"], old_case["ino"]):
            raise RuntimeError("tree fixture identity changed")
        journal = run / "journals" / item["journal"]
        verdict = json.loads((journal / "verdict.json").read_text())
        oracle = json.loads((journal / "oracle.json").read_text())
        if not verdict["pass"] or manifest_digest(verdict["resolved_post"]) != verdict["resolved_digest"] or manifest_digest(oracle["post"]) != oracle["post_digest"]:
            raise RuntimeError("saved tree oracle/verdict invalid")
        resolved = verdict["resolved_post"]
        if set(resolved) != set(oracle["post"]) or any(resolved[name].get(key) != value for name, entry in oracle["post"].items() for key, value in entry.items()):
            raise RuntimeError("resolved tree oracle differs from independent expected state")
        record = validation.read_journal(journal)
        if oracle["expected"] == "Copied" and (not record or record["state"] != "Finalized" or record["verdict"] != "Copied"):
            raise RuntimeError("tree read-back lacks successful terminal journal")
        if oracle["expected"] == "Conflict" and record is not None:
            raise RuntimeError("conflict unexpectedly has a journal")
        if oracle["expected"] in ("Interrupted", "RecoveryRequired") and (not record or record["state"] != "StagingSynced"):
            raise RuntimeError("interrupted tree journal changed")
        request = json.loads((journal / "request.json").read_text())
        if digest_bytes((journal / "tree-manifest.json").read_bytes()) != request["expected_sha256"]:
            raise RuntimeError("tree manifest checksum changed")
        byte_count += check(case, resolved, oracle["expected"], verdict["result"], oracle["expected"] == "Copied")
    validation.emit(log, "readback", bytes_hashed=byte_count, cases=len(saved["cases"]), mount_changed=actual["mount"] != old["mount"])
    return byte_count


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("quick", "bulk", "readback"))
    parser.add_argument("--drive", type=Path)
    parser.add_argument("--uuid")
    parser.add_argument("--allow-drive-writes", action="store_true")
    parser.add_argument("--rsync", type=Path, default=Path("/usr/bin/rsync"))
    parser.add_argument("--run", type=Path)
    parser.add_argument("--counts", type=int, nargs="+", default=[1000, 10000, 50000, 100000])
    parser.add_argument("--seeds", type=int, nargs="+", default=[20261222, 20261223, 20261224])
    args = parser.parse_args()
    if args.mode == "readback":
        if args.run is None:
            parser.error("readback requires --run")
        run = args.run.resolve(strict=True)
        if not run.is_relative_to(validation.LOG_ROOT) or not run.name.startswith("run-tree-"):
            raise RuntimeError("expected recorded tree run directory")
        with (run / f"readback-{time.time_ns()}.jsonl").open("x") as log:
            try:
                hashed = reread(run, json.loads((run / "retained.json").read_text()), log)
            except Exception as error:
                validation.emit(log, "readback_end", outcome="FAIL", reason=str(error))
                raise
            validation.emit(log, "readback_end", outcome="PASS", bytes_hashed=hashed)
            print(f"Read-back PASS: {hashed:,} bytes", flush=True)
        return 0
    if any(not 1 <= count <= 100000 for count in args.counts) or len(args.seeds) > 3 or len(args.counts) > 4:
        parser.error("bounded runs require 1–100000 files per tree, up to four counts and three seeds")
    if validation.LIBC.prctl(36, 1, 0, 0, 0) != 0:
        raise OSError("cannot become child subreaper")
    drive, info = validation.drive_root(args)
    args.rsync = args.rsync.resolve(strict=True)
    if digest_bytes(args.rsync.read_bytes()) != validation.RSYNC_HASH:
        raise RuntimeError("unqualified rsync executable")
    plan = [(f"quick-{label}", count, 20261222, fault) for label, count, fault in (("normal", 128, None), ("conflict", 8, "conflict"), ("before-publish", 8, "tree_before_publish"), ("after-publish", 8, "tree_after_publish"), ("concurrent-conflict", 8, "tree-conflict"))] if args.mode == "quick" else [(f"bulk-{seed}-{count}", count, seed, None) for seed in args.seeds for count in args.counts]
    logical = sum(logical_size(count) for _, count, _, _ in plan)
    if logical > 64 * GIB or 2 * logical + sum(count for _, count, _, _ in plan) * 16384 > 140 * GIB:
        raise RuntimeError("planned tree workload exceeds approved budget")
    validation.LOG_ROOT.mkdir(parents=True, exist_ok=True)
    run = validation.LOG_ROOT / f"run-tree-{time.strftime('%Y%m%d-%H%M%S')}-{uuid.uuid4().hex[:8]}"
    run.mkdir(mode=0o700)
    data = drive / run.name if drive else run / "data"
    drive_id = validation.mounted_identity(drive) if drive else None
    if drive:
        validation.check_drive(drive, drive_id)
        fd = os.open(drive, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
        try:
            validation.check_drive(drive, drive_id)
            os.mkdir(data.name, mode=0o700, dir_fd=fd)
            os.fsync(fd)
        finally:
            os.close(fd)
    else:
        data.mkdir(mode=0o700)
    root_id = validation.mounted_identity(data)
    journals = run / "journals"
    journals.mkdir(mode=0o700)
    started = time.monotonic()
    cases = []
    reason = ""
    result = "FAIL"
    def check_identity():
        if drive:
            validation.check_drive(drive, drive_id)
        if validation.mounted_identity(data) != root_id:
            raise RuntimeError("tree run root identity changed")
        usage = shutil.disk_usage(data)
        if usage.free < max(128 * 1024 ** 2, usage.total // 10 if drive else 0) or shutil.disk_usage(run).free < GIB:
            raise RuntimeError("free-space reserve reached")
    print(f"Tree run logs: {run}\nTest data: {data}\nPlanned files: {sum(count for _, count, _, _ in plan):,}; logical bytes: {logical:,}", flush=True)
    with (run / "events.jsonl").open("x") as log:
        try:
            check_identity()
            validation.run_qualification(run / "verifier", log)
            capability = validation.capabilities(data)
            guards = validation.guard_manifest(data)
            validation.emit(log, "run_start", plan=plan, drive=info, root_identity=root_id, engine_sha256=digest_bytes(ENGINE.read_bytes()), rsync_sha256=validation.RSYNC_HASH, capability=capability, os=os.uname().release, logical_bytes=logical)
            for label, count, seed, fault in plan:
                check_identity()
                if shutil.disk_usage(data).free < 2 * logical_size(count) + count * 16384 + (shutil.disk_usage(data).total // 10 if drive else 128 * 1024 ** 2):
                    raise RuntimeError("insufficient reserved space for next tree")
                print(f"Starting {label}: {count:,} files", flush=True)
                cases.append(run_case(data, journals, label, count, seed, args, log, check_identity, fault))
                usage = resource.getrusage(resource.RUSAGE_SELF)
                validation.emit(log, "resource_sample", cases=len(cases), rss_peak_kib=usage.ru_maxrss, free=shutil.disk_usage(data).free)
                validation.check_guards(data, guards)
            saved = {"data": str(data), "root_identity": root_id, "drive": info, "guards": guards, "cases": cases}
            validation.durable_json(run / "retained.json", saved)
            reread(run, saved, log)
            result = "PASS"
        except KeyboardInterrupt:
            result, reason = "INTERRUPTED", "operator interrupted"
        except Exception as error:
            reason = str(error)
            print(f"FAIL: {reason}", file=sys.stderr, flush=True)
        finally:
            summary = {"outcome": result, "reason": reason, "mode": args.mode, "cases_completed": len(cases), "cases_planned": len(plan), "files_verified": sum(case["files"] for case in cases), "verified_bytes": sum(case["verified_bytes"] for case in cases), "elapsed_seconds": round(time.monotonic() - started, 3)}
            validation.emit(log, "run_end", **summary)
            validation.durable_json(run / "summary.json", summary)
            print(json.dumps(summary, indent=2), flush=True)
    return 0 if result == "PASS" else 1


if __name__ == "__main__":
    sys.exit(main())
