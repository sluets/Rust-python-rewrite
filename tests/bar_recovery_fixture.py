"""Restart only a private, non-reserving test bar on a running Hyprland session."""
import json
import os
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from contextlib import contextmanager
from pathlib import Path

import dbus

ROOT = Path(__file__).resolve().parents[1]
COMMAND = [str(ROOT / "target/release/shell-lab"), "--app", "live-bar"]
WATCHER = "org.kde.StatusNotifierWatcher"


@contextmanager
def process(command, directory, env, **options):
    child = subprocess.Popen(command, cwd=directory, env=env, **options)
    try:
        yield child
    finally:
        if child.poll() is None:
            child.terminate()
            try:
                child.wait(timeout=3)
            except subprocess.TimeoutExpired:
                child.kill()
                child.wait(timeout=3)
                raise


def wait_for(predicate, what, *children):
    deadline = time.monotonic() + 5
    while not predicate():
        for child in children:
            if child.poll() is not None:
                raise RuntimeError(f"{child.args[0]} exited {child.returncode}")
        if time.monotonic() >= deadline:
            raise TimeoutError(what)
        time.sleep(.025)


def snapshot(namespace):
    # Query the real compositor from the parent, outside the test runtime.
    def query(name):
        return json.loads(subprocess.check_output(["hyprctl", "-j", name], timeout=2))

    outputs = {m["name"]: tuple(m["reserved"]) for m in query("monitors")}
    layers = query("layers")
    counts = {}
    for output, monitor in layers.items():
        for level in monitor["levels"].values():
            for surface in level:
                if surface["namespace"] in (namespace, "hyprshell-bar"):
                    key = (output, surface["namespace"])
                    counts[key] = counts.get(key, 0) + 1
    return outputs, counts


def setup(directory, namespace, address):
    shutil.copytree(ROOT / "tests/defaults", directory / "config")
    (directory / "assets").symlink_to(ROOT / "assets", target_is_directory=True)
    bar = directory / "config/bar.toml"
    config = bar.read_text().replace("reserve_space = true", "reserve_space = false")
    assert "reserve_space = false" in config
    bar.write_text(f'namespace = "{namespace}"\n' + config.replace("margin = 8", "margin = 60"))
    session = Path(os.environ["XDG_RUNTIME_DIR"])
    compositor = session / "hypr" / os.environ["HYPRLAND_INSTANCE_SIGNATURE"]
    runtime = directory / "runtime"
    runtime.mkdir(mode=0o700)
    sockets = runtime / "hypr" / "test"
    sockets.mkdir(parents=True)
    for name in (".socket.sock", ".socket2.sock"):
        (sockets / name).symlink_to(compositor / name)
    env = dict(os.environ, XDG_RUNTIME_DIR=str(runtime), HYPRLAND_INSTANCE_SIGNATURE="test",
               WAYLAND_DISPLAY=str(session / os.environ["WAYLAND_DISPLAY"]),
               HOME=str(directory), XDG_CONFIG_HOME=str(directory / "settings"),
               XDG_DATA_HOME=str(directory / "data"), XDG_CACHE_HOME=str(directory / "cache"),
               TMPDIR=str(directory), DBUS_SESSION_BUS_ADDRESS=address,
               DBUS_SYSTEM_BUS_ADDRESS="unix:path=" + str(directory / "no-system-bus"),
               PULSE_SERVER="unix:" + str(directory / "no-pulse"), SHELL_LAB_TRACE="1",
               MESA_SHADER_CACHE_DISABLE="true")
    env.pop("WAYLAND_SOCKET", None)
    return env


def exercise(directory, address):
    namespace = "hyprshell-recovery-" + directory.name
    env = setup(directory, namespace, address)
    outputs, resident = snapshot(namespace)
    assert outputs and not any(key[1] == namespace for key in resident)
    expected = dict(resident)
    expected.update({(output, namespace): 1 for output in outputs})
    print("Baseline reservations", outputs, "resident layers", resident, flush=True)
    bus = dbus.bus.BusConnection(address)
    try:
        for cycle in range(1, 4):
            trace = directory / f"bar-{cycle}.log"
            start = time.monotonic()
            with trace.open("w") as log, subprocess.Popen(
                    COMMAND, cwd=directory, env=env, stdout=log, stderr=subprocess.STDOUT) as bar:
                try:
                    deadline = start + 5
                    while time.monotonic() < deadline:
                        assert bar.poll() is None, trace.read_text()[-1000:]
                        frames = set(re.findall(r"^frame bar id=(\d+)", trace.read_text(), re.M))
                        if (len(frames) == len(outputs) and bus.name_has_owner(WATCHER)
                                and snapshot(namespace) == (outputs, expected)):
                            break
                        time.sleep(.025)
                    else:
                        raise TimeoutError((snapshot(namespace), trace.read_text()[-1000:]))
                    print(f"Cycle {cycle} PID {bar.pid} ready in {time.monotonic()-start:.3f}s "
                          f"on {len(frames)} outputs", flush=True)
                    subprocess.run(COMMAND, cwd=directory, env=env, check=True, timeout=3)
                    assert bar.poll() is None and snapshot(namespace) == (outputs, expected)
                    owner = bus.call_blocking("org.freedesktop.DBus", "/org/freedesktop/DBus",
                                              "org.freedesktop.DBus", "GetConnectionUnixProcessID",
                                              "s", (WATCHER,), timeout=2)
                    assert owner == bar.pid
                    start = time.monotonic()
                    stop = signal.SIGKILL if cycle < 3 else signal.SIGTERM
                    bar.send_signal(stop)
                    status = bar.wait(timeout=3)
                    assert status == -stop, status
                finally:
                    if bar.poll() is None:
                        bar.kill()
                        bar.wait(timeout=3)
            while snapshot(namespace) != (outputs, resident) or bus.name_has_owner(WATCHER):
                if time.monotonic() >= start + 5:
                    raise TimeoutError("Test bar or watcher did not clear")
                time.sleep(.025)
            print(f"Exit {bar.returncode}, layers and watcher cleared in "
                  f"{time.monotonic()-start:.3f}s", flush=True)
    finally:
        bus.close()


if __name__ == "__main__":
    if sys.argv[1:] != ["--live"]:
        raise SystemExit("Use --live to run the visible test and stop its private bar twice")
    with tempfile.TemporaryDirectory(dir=ROOT / "target") as tmp:
        directory = Path(tmp)
        address = "unix:path=" + str(directory / "bus")
        config = Path(__file__).with_name("tray_fixture.conf")
        with subprocess.Popen(["dbus-daemon", "--nofork", "--config-file=" + str(config),
                               "--address=" + address, "--print-address=1"],
                              stdout=subprocess.PIPE) as daemon:
            try:
                assert daemon.stdout.readline().decode().split(",")[0].strip() == address
                exercise(directory, address)
            finally:
                daemon.terminate()
                daemon.wait(timeout=3)
