"""Measure separate live launcher processes without selecting any entries."""
import argparse
import json
import os
from pathlib import Path
import select
import statistics
import subprocess
import time

ROOT = Path(__file__).resolve().parents[1]
MODES = ("applications", "launcher", "windows")


def sample(mode):
    command = ["./run.sh", "--app", mode, "--profile-startup"]
    env = dict(os.environ, XDG_CACHE_HOME=str(ROOT / "target/runtime-cache"),
               TMPDIR=str(ROOT / "target/local-tmp"))
    values = {}
    presented = False
    with subprocess.Popen(command, cwd=ROOT, env=env, stderr=subprocess.PIPE) as process:
        try:
            deadline = time.monotonic() + 10
            pending = b""
            while time.monotonic() < deadline:
                if not select.select([process.stderr], [], [], max(0, deadline - time.monotonic()))[0]:
                    break
                block = os.read(process.stderr.fileno(), 8192)
                if not block:
                    raise RuntimeError(f"{mode} exited before reporting a fresh startup")
                pending += block
                while b"\n" in pending:
                    line, pending = pending.split(b"\n", 1)
                    if not line.startswith(b"startup "):
                        continue
                    fields = dict(word.split("=", 1) for word in line.decode().split()[1:])
                    if "stage" in fields:
                        stage = fields["stage"]
                        if stage == "sqlite":
                            values["sqlite_calls"] = values.get("sqlite_calls", 0) + 1
                            values["sqlite_us"] = values.get("sqlite_us", 0) + int(fields["duration_us"])
                        else:
                            values[stage + "_us"] = int(fields["duration_us"])
                            if stage.endswith("_ready") or stage == "first_swap":
                                values[stage + "_total_us"] = int(fields["total_us"])
                    elif "presentation" in fields or "presentation_us" in fields:
                        if "feedback_us" in fields:
                            values["feedback_us"] = int(fields["feedback_us"])
                        if "presentation_us" in fields:
                            values["presentation_us"] = int(fields["presentation_us"])
                        else:
                            print("Presentation", fields["presentation"], flush=True)
                        presented = True
                    elif fields.get("catalog") == "failed":
                        raise RuntimeError("Application discovery failed")
                    else:
                        for name, value in fields.items():
                            if name != "mode":
                                values[name] = int(value)
                    if presented and (mode != "applications" or "catalog_ready_total_us" in values):
                        return values
            raise TimeoutError(f"{mode} did not finish reporting startup")
        finally:
            if process.poll() is None:
                clients = json.loads(subprocess.check_output(["hyprctl", "-j", "clients"], timeout=2))
                own = [client for client in clients if client["pid"] == process.pid and client["mapped"]]
                if len(own) == 1:
                    address = own[0]["address"]
                    subprocess.run(["hyprctl", "dispatch", f'hl.dsp.window.close({{ window = "address:{address}" }})'],
                                   check=True, stdout=subprocess.DEVNULL, timeout=2)
                else:
                    process.terminate()
                try:
                    process.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    process.kill()
                    raise


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=MODES)
    parser.add_argument("--warm", type=int, default=10, help="additional launches after the first sample")
    args = parser.parse_args()
    if args.warm < 0:
        parser.error("--warm must be nonnegative")
    if not (ROOT / "target/release/shell-lab").is_file():
        parser.error("Build the release binary first")
    first = sample(args.mode)
    print(args.mode, "first sample", json.dumps(first), flush=True)
    warm = [sample(args.mode) for _ in range(args.warm)]
    if warm:
        print(f"{args.mode} warm samples={len(warm)}  median / worst", flush=True)
        for key in first:
            values = [item[key] for item in warm if key in item]
            if values:
                print(f"{key} {statistics.median(values):g} / {max(values)} (n={len(values)})")


if __name__ == "__main__":
    main()
