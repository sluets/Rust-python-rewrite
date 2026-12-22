"""Independent filesystem oracle for the copy milestone. Standard library only."""

import hashlib
import json
import os
import stat
from pathlib import Path

MTIME_NS = 1_700_000_000_000_000_000


def digest_bytes(data):
    return hashlib.sha256(data).hexdigest()


def manifest_digest(manifest):
    return digest_bytes(json.dumps(manifest, sort_keys=True, separators=(",", ":"),
                                   ensure_ascii=True).encode())


def regular(data, mode=0o644, identity=None, gid=None):
    result = {"type": "regular", "size": len(data), "sha256": digest_bytes(data),
              "mode": mode, "mtime_ns": MTIME_NS, "uid": os.getuid(), "links": 1,
              "attributes": []}
    if identity is not None:
        result["identity"] = list(identity)
    if gid is not None:
        result["gid"] = gid
    return result


def directory(identity=None):
    result = {"type": "directory", "mode": 0o700, "uid": os.getuid()}
    if identity is not None:
        result["identity"] = list(identity)
    return result


def identity(path):
    info = path.lstat()
    return info.st_dev, info.st_ino


def write_fixture_file(path, data, mode=0o644):
    with path.open("xb") as handle:
        handle.write(data)
        handle.flush()
        os.fchmod(handle.fileno(), mode)
        os.utime(handle.fileno(), ns=(MTIME_NS, MTIME_NS))
        os.fsync(handle.fileno())


def make_fixture(root, payload, occupied=None, mode=0o644):
    root.mkdir(mode=0o700)
    for name in ("src", "dst"):
        (root / name).mkdir(mode=0o700)
    files = {"src/f": (payload, mode), "src/guard": (b"source guard\n", 0o644),
             "dst/guard": (b"destination guard\n", 0o644)}
    if occupied is not None:
        files["dst/f"] = (occupied, 0o644)
    expected = {name: directory(identity(root / name)) for name in ("src", "dst")}
    for name, (data, permissions) in files.items():
        path = root / name
        write_fixture_file(path, data, permissions)
        expected[name] = regular(data, permissions, identity(path), path.parent.stat().st_gid)
    return expected


def stable_file_hash(path, before):
    fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_CLOEXEC | os.O_NONBLOCK)
    with os.fdopen(fd, "rb") as handle:
        opened = os.fstat(handle.fileno())
        if not stat.S_ISREG(opened.st_mode) or (opened.st_dev, opened.st_ino) != (before.st_dev, before.st_ino):
            raise ValueError("identity changed while opening")
        digest = hashlib.sha256()
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
        after = os.fstat(handle.fileno())
        if (opened.st_size, opened.st_mtime_ns, opened.st_ctime_ns) != (after.st_size, after.st_mtime_ns, after.st_ctime_ns):
            raise ValueError("file changed while hashing")
    return digest.hexdigest()


def observe(root):
    observed = {}

    def visit(path, relative):
        info = path.lstat()
        entry = {"mode": stat.S_IMODE(info.st_mode), "uid": info.st_uid, "gid": info.st_gid,
                 "identity": [info.st_dev, info.st_ino]}
        if stat.S_ISDIR(info.st_mode):
            entry.update(type="directory", mtime_ns=info.st_mtime_ns)
            observed[relative] = entry
            for child in sorted(path.iterdir(), key=lambda item: os.fsencode(item.name)):
                visit(child, f"{relative}/{child.name}")
            return
        if stat.S_ISREG(info.st_mode):
            entry.update(type="regular", size=info.st_size, mtime_ns=info.st_mtime_ns,
                         links=info.st_nlink, sha256=stable_file_hash(path, info),
                         attributes=sorted(name for name in os.listxattr(path, follow_symlinks=False)
                                           if name != "btrfs.compression"))
        elif stat.S_ISLNK(info.st_mode):
            entry.update(type="symlink", target=os.readlink(path))
        else:
            entry.update(type="special")
        observed[relative] = entry

    for child in sorted(root.iterdir(), key=lambda item: os.fsencode(item.name)):
        visit(child, child.name)
    return observed


def verify(root, expected, expected_verdict, result, expected_digest, require_commit=False):
    """Check an independently prepared oracle against filesystem and result evidence."""
    mismatches = []
    if manifest_digest(expected) != expected_digest:
        mismatches.append("expected manifest digest mismatch")
    try:
        actual = observe(root)
    except (OSError, ValueError) as error:
        return mismatches + [f"inventory read failed: {error}"]
    for path in sorted(set(expected) - set(actual)):
        mismatches.append(f"missing path: {path}")
    for path in sorted(set(actual) - set(expected)):
        mismatches.append(f"unexpected path: {path}")
    for path in sorted(set(actual) & set(expected)):
        for field, value in expected[path].items():
            if actual[path].get(field) != value:
                mismatches.append(f"{path}: {field} expected={value!r} actual={actual[path].get(field)!r}")
    if result.get("verdict") != expected_verdict:
        mismatches.append(f"verdict expected={expected_verdict} actual={result.get('verdict')}")
    if require_commit and (result.get("journal_state") != "Finalized" or result.get("verdict") != "Copied"):
        mismatches.append("copied verdict missing durable terminal journal")
    if result.get("worker_count") != 0:
        mismatches.append("worker count is not zero")
    return mismatches


def qualify(root):
    """Known-good controls and sabotage. The backend is never called here."""
    results = []
    def change_bytes(path, data):
        path.write_bytes(data)
        os.utime(path, ns=(MTIME_NS, MTIME_NS))

    cases = {
        "byte-flip": (lambda p, e, r: change_bytes(p / "dst/f", b"New\n"), "dst/f: sha256"),
        "truncation": (lambda p, e, r: change_bytes(p / "dst/f", b"ne"), "dst/f: size"),
        "missing-guard": (lambda p, e, r: (p / "src/guard").unlink(), "missing path: src/guard"),
        "changed-guard": (lambda p, e, r: change_bytes(p / "dst/guard", b"corrupt"), "dst/guard: sha256"),
        "extra-path": (lambda p, e, r: (p / "dst/extra").touch(), "unexpected path: dst/extra"),
        "stray-stage": (lambda p, e, r: (p / "dst/.fm-staging-forged").mkdir(), "unexpected path: dst/.fm-staging-forged"),
        "missing-output": (lambda p, e, r: (p / "dst/f").unlink(), "missing path: dst/f"),
        "wrong-mode": (lambda p, e, r: (p / "dst/f").chmod(0o600), "dst/f: mode"),
        "wrong-time": (lambda p, e, r: os.utime(p / "dst/f", ns=(MTIME_NS + 1_000_000_000,) * 2), "dst/f: mtime_ns"),
        "wrong-result": (lambda p, e, r: r.update(verdict="Skipped"), "verdict expected="),
        "false-journal": (lambda p, e, r: r.update(journal_state="Planned"), "copied verdict missing"),
        "orphan-worker": (lambda p, e, r: r.update(worker_count=1), "worker count"),
        "changed-oracle": (lambda p, e, r: e["dst/f"].update(size=999), "expected manifest digest"),
        "symlink-substitution": (lambda p, e, r: ((p / "dst/f").unlink(), (p / "dst/f").symlink_to("guard")), "dst/f: type"),
        "unexpected-hardlink": (lambda p, e, r: ((p / "dst/f").unlink(), os.link(p / "src/f", p / "dst/f")), "dst/f: links"),
        "unexpected-xattr": (lambda p, e, r: os.setxattr(p / "dst/f", "user.sabotage", b"unexpected"), "dst/f: attributes"),
    }
    for name, (sabotage, required_reason) in cases.items():
        case = root / name
        expected = make_fixture(case, b"new\n")
        write_fixture_file(case / "dst/f", b"new\n")
        expected["dst/f"] = regular(b"new\n")
        result = {"verdict": "Copied", "journal_state": "Finalized", "worker_count": 0}
        digest = manifest_digest(expected)
        clean = verify(case, expected, "Copied", result, digest, True)
        sabotage(case, expected, result)
        broken = verify(case, expected, "Copied", result, digest, True)
        results.append({"case": name, "clean_control": not clean, "detected": any(reason.startswith(required_reason) for reason in broken),
                        "reasons": broken, "control_errors": clean})
    # A correctly handled expected failure must itself pass the verifier.
    case = root / "expected-failure"
    expected = make_fixture(case, b"new\n", b"old\n")
    result = {"verdict": "Conflict", "journal_state": "None", "worker_count": 0}
    errors = verify(case, expected, "Conflict", result, manifest_digest(expected))
    results.append({"case": "expected-failure", "clean_control": not errors,
                    "detected": True, "reasons": [], "control_errors": errors})
    return results
