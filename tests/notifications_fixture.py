"""Run a native notification service test on a private D-Bus session."""
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

import dbus
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib

NAME = "org.freedesktop.Notifications"
PATH = "/org/freedesktop/Notifications"


def exercise(address):
    DBusGMainLoop(set_as_default=True)
    bus = dbus.bus.BusConnection(address)
    signals = []
    loop = GLib.MainLoop()
    bus.add_signal_receiver(lambda *args: (signals.append(("closed", *args)), loop.quit()),
                            signal_name="NotificationClosed", dbus_interface=NAME, path=PATH)
    bus.add_signal_receiver(lambda *args: (signals.append(("action", *args)), loop.quit()),
                            signal_name="ActionInvoked", dbus_interface=NAME, path=PATH)
    env = dict(os.environ, DBUS_SESSION_BUS_ADDRESS=address,
               SHELL_LAB_PRIVATE_NOTIFICATIONS="1")
    with subprocess.Popen(sys.argv[1:], env=env, stdout=subprocess.PIPE,
                          text=True, bufsize=1) as server:
        def read_until(marker):
            while True:
                line = server.stdout.readline()
                if not line:
                    raise RuntimeError(f"Server exited before {marker}")
                print(line, end="", flush=True)
                if marker in line:
                    return

        def expect_signal(expected):
            while not signals:
                fired = False

                def timeout():
                    nonlocal fired
                    fired = True
                    loop.quit()
                    return False

                source = GLib.timeout_add(2000, timeout)
                loop.run()
                if fired:
                    raise RuntimeError(f"Missing signal {expected}")
                GLib.source_remove(source)
            actual = signals.pop(0)
            assert actual == expected, (actual, expected)
            print("Verified signal", expected, flush=True)

        try:
            read_until("notification test ready")
            client = dbus.Interface(bus.get_object(NAME, PATH, introspect=False), NAME)
            assert set(client.GetCapabilities()) == {"body", "actions", "icon-static"}
            assert client.GetServerInformation()[3] == "1.3"

            def notify(summary, replace=0, milliseconds=0, actions=(), hints=None):
                return int(client.Notify("Fixture", dbus.UInt32(replace), "", summary, "Fixture body",
                                         dbus.Array(actions, signature="s"),
                                         dbus.Dictionary(hints or {}, signature="sv"),
                                         dbus.Int32(milliseconds), timeout=2))

            rgb = dbus.Struct((2, 1, 8, False, 8, 3, dbus.ByteArray(bytes([255, 0, 0, 0, 255, 0, 0, 0]))), signature="iiibiiay")
            rgba = dbus.Struct((1, 1, 4, True, 8, 4, dbus.ByteArray(bytes([200, 100, 50, 128]))), signature="iiibiiay")
            first = notify("raw", milliseconds=700, hints={"image-data": rgb, "image-path": "/missing.png"})
            assert first > 0
            read_until("notice raw")
            assert notify("replacement", replace=first, milliseconds=50,
                          hints={"image_data": rgba, "urgency": dbus.Byte(2)}) == first
            read_until("notice replacement")
            # Let the former deadline pass on the private bus. The replacement
            # is persistent and the stale dismissal intent must be ignored.
            GLib.timeout_add(850, lambda: (loop.quit(), False)[1])
            loop.run()
            assert not signals, signals
            second = notify("action", actions=("default", "Open", "reply", "Reply"))
            assert second != first
            expect_signal(("closed", first, 4))
            read_until("notice action")
            expect_signal(("action", second, "reply"))
            expect_signal(("closed", second, 2))
            third = notify("expire", milliseconds=100)
            read_until("notice expire")
            expect_signal(("closed", third, 1))
            fourth = notify("explicit")
            read_until("notice explicit")
            try:
                client.CloseNotification(dbus.UInt32(999999), timeout=2)
                raise RuntimeError("Unknown notification close unexpectedly succeeded")
            except dbus.DBusException as error:
                assert error.get_dbus_name() == NAME + ".Error.InvalidNotification"
            client.CloseNotification(dbus.UInt32(fourth), timeout=2)
            expect_signal(("closed", fourth, 3))
            last = notify("finish")
            read_until("notice finish")
            expect_signal(("closed", last, 2))
            for line in server.stdout:
                print(line, end="", flush=True)
            assert server.wait(timeout=3) == 0
        finally:
            if server.poll() is None:
                server.terminate()
                server.wait(timeout=3)
    bus.close()


def live_setup(address, directory):
    root = Path(__file__).resolve().parent.parent
    working = Path(directory).resolve() / "live"
    runtime = working / "runtime"
    runtime.mkdir(mode=0o700, parents=True)
    shutil.copytree(root / "config", working / "config")
    (working / "assets").symlink_to(root / "assets", target_is_directory=True)
    namespace = "hyprshell-notifications-" + Path(directory).name
    config = working / "config/notifications.toml"
    config.write_text(f'namespace = "{namespace}"\n' + config.read_text())
    # Only the daemon needs a separate instance identity. The client must
    # retain the real compositor environment to inspect the private layer.
    client_env = dict(os.environ, DBUS_SESSION_BUS_ADDRESS=address,
                      XDG_CACHE_HOME=str(working / "cache"), TMPDIR=str(working))
    display = Path(os.environ["XDG_RUNTIME_DIR"]) / os.environ["WAYLAND_DISPLAY"]
    env = dict(client_env, XDG_RUNTIME_DIR=str(runtime), WAYLAND_DISPLAY=str(display),
               HYPRLAND_INSTANCE_SIGNATURE=namespace, MESA_SHADER_CACHE_DISABLE="true")
    env.pop("WAYLAND_SOCKET", None)
    binary = root / "target/release/shell-lab"
    return working, namespace, [str(binary), "--app", "notification-daemon"], env, client_env


def live_exercise(address, directory):
    """Display a real isolated notification overlay on the running compositor."""
    working, namespace, command, env, _ = live_setup(address, directory)
    env["SHELL_LAB_TRACE"] = "1"
    bus = dbus.bus.BusConnection(address)
    with subprocess.Popen(command, cwd=working, env=env, stderr=subprocess.PIPE,
                          text=True, bufsize=1) as server:
        def read_until(marker):
            while True:
                line = server.stderr.readline()
                if not line:
                    raise RuntimeError(f"Daemon exited before {marker}")
                print(line, end="", flush=True)
                if marker in line:
                    return

        def layers():
            return [line.strip() for line in subprocess.check_output(["hyprctl", "layers"], text=True).splitlines()
                    if f"namespace: {namespace}," in line]

        try:
            read_until("Notification daemon listening")
            # Bypass only the test instance's open-request forwarding so the
            # second process actually competes for the private bus name.
            duplicate_env = dict(env, HYPRLAND_INSTANCE_SIGNATURE=namespace + "-duplicate")
            duplicate = subprocess.run(command, cwd=working, env=duplicate_env,
                                       capture_output=True, text=True, timeout=4)
            assert duplicate.returncode != 0 and "another notification daemon may be running" in duplicate.stderr, duplicate.stderr
            print("Second daemon correctly refused ownership", flush=True)
            client = dbus.Interface(bus.get_object(NAME, PATH, introspect=False), NAME)
            raw = dbus.Struct((2, 2, 8, True, 8, 4, dbus.ByteArray(bytes([255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 0, 255]))), signature="iiibiiay")
            id_ = client.Notify("Fixture", dbus.UInt32(0), "", "Native notification", "Private bus test", dbus.Array(["default", "Open", "reply", "Reply"], signature="s"), dbus.Dictionary({"image-data": raw}, signature="sv"), dbus.Int32(0), timeout=2)
            read_until("frame notifications")
            current = layers()
            assert len(current) == 1, current
            print("Live notification layer", current[0], flush=True)
            replacement = client.Notify("Fixture", id_, "", "Updated notification", "Same card, no artwork", dbus.Array([], signature="s"), dbus.Dictionary({}, signature="sv"), dbus.Int32(0), timeout=2)
            assert replacement == id_
            read_until("Live notification text step: active=true")
            interrupted = client.Notify("Fixture", id_, "", "Final notification", "Interrupted update Café 月", dbus.Array([], signature="s"), dbus.Dictionary({}, signature="sv"), dbus.Int32(0), timeout=2)
            assert interrupted == id_
            read_until("Live notification text step: active=false")
            read_until("frame notifications")
            updated = layers()
            assert len(updated) == 1 and updated[0].split(":", 1)[0] == current[0].split(":", 1)[0], updated
            print("Replacement retained layer", updated[0], flush=True)
            client.CloseNotification(id_, timeout=2)
            time.sleep(0.2)  # Give the compositor time to process the surface destruction.
            assert not layers(), layers()
            assert client.GetCapabilities(timeout=2)
            print("Notification layer removed, daemon still listening", flush=True)
        finally:
            server.terminate()
            server.wait(timeout=3)
    bus.close()


def live_recovery(address, directory):
    """Force a private daemon exit with a visible notice and verify a fresh owner."""
    working, namespace, command, env, _ = live_setup(address, directory)
    bus = dbus.bus.BusConnection(address)
    manager = dbus.Interface(bus.get_object("org.freedesktop.DBus", "/org/freedesktop/DBus",
                                            introspect=False), "org.freedesktop.DBus")

    def layers():
        return subprocess.check_output(["hyprctl", "layers"], text=True, timeout=2).count(
            f"namespace: {namespace},")

    def wait_for(predicate, description):
        deadline = time.monotonic() + 5
        while not predicate():
            if time.monotonic() >= deadline:
                raise TimeoutError(description)
            time.sleep(.025)

    previous = None
    try:
        for cycle in (1, 2):
            start = time.monotonic()
            with subprocess.Popen(command, cwd=working, env=env) as server:
                try:
                    wait_for(lambda: bus.name_has_owner(NAME), "Notification name acquisition")
                    owner = bus.get_name_owner(NAME)
                    assert owner != previous and manager.GetConnectionUnixProcessID(owner) == server.pid
                    previous = owner
                    client = dbus.Interface(bus.get_object(owner, PATH, introspect=False), NAME)
                    assert client.GetCapabilities(timeout=2)
                    assert layers() == 0
                    notice = client.Notify("Fixture", dbus.UInt32(0), "", "Recovery test",
                                           f"Private daemon {cycle}", dbus.Array([], signature="s"),
                                           dbus.Dictionary({}, signature="sv"), dbus.Int32(0), timeout=2)
                    wait_for(lambda: layers() == 1, "Notification layer")
                    print(f"Daemon {server.pid} owner {owner} displayed a notice in "
                          f"{time.monotonic()-start:.3f}s", flush=True)
                    if cycle == 2:
                        client.CloseNotification(notice, timeout=2)
                        wait_for(lambda: layers() == 0, "Replacement notice cleanup")
                    start = time.monotonic()
                    stop = signal.SIGKILL if cycle == 1 else signal.SIGTERM
                    server.send_signal(stop)
                    assert server.wait(timeout=3) == -stop
                finally:
                    if server.poll() is None:
                        server.kill()
                        server.wait(timeout=3)
            wait_for(lambda: not bus.name_has_owner(NAME) and layers() == 0, "Name and layer cleanup")
            print(f"Exit {server.returncode}, name and layer cleared in "
                  f"{time.monotonic()-start:.3f}s", flush=True)
    finally:
        bus.close()


def private_stress(address, directory, seconds):
    """Repeat the existing workload against one private daemon on the live display."""
    working, namespace, command, env, client_env = live_setup(address, directory)
    env.pop("SHELL_LAB_TRACE", None)
    bus = dbus.bus.BusConnection(address)
    with subprocess.Popen(command, cwd=working, env=env) as server:
        try:
            deadline = time.monotonic() + 5
            while not bus.name_has_owner(NAME):
                if server.poll() is not None or time.monotonic() >= deadline:
                    raise RuntimeError("Private daemon did not acquire its notification name")
                time.sleep(.025)
            start = time.monotonic()
            runs = 0
            while not runs or time.monotonic() - start < seconds:
                subprocess.run([sys.executable, "-IB", str(Path(__file__).resolve().with_name("notifications_stress.py")),
                                str(server.pid), namespace], cwd=working, env=client_env,
                               check=True, timeout=30)
                runs += 1
                proc = Path(f"/proc/{server.pid}")
                print(f"Run {runs} elapsed={time.monotonic()-start:.2f}s "
                      f"threads={len(list((proc/'task').iterdir()))} "
                      f"fds={len(list((proc/'fd').iterdir()))}", flush=True)
        finally:
            server.terminate()
            server.wait(timeout=3)
            bus.close()


if __name__ == "__main__":
    config = str(Path(__file__).with_suffix(".conf"))
    with tempfile.TemporaryDirectory(dir=Path(__file__).parent) as directory:
        address = "unix:path=" + directory + "/bus"
        with subprocess.Popen(["dbus-daemon", "--nofork", "--config-file=" + config,
                               "--address=" + address, "--print-address=1"],
                              stdin=subprocess.DEVNULL, stdout=subprocess.PIPE) as daemon:
            try:
                assert daemon.stdout.readline().decode().split(",")[0].strip() == address
                if sys.argv[1:2] == ["--stress"]:
                    seconds = int(sys.argv[2]) if len(sys.argv) == 3 else 0
                    if len(sys.argv) > 3 or not 0 <= seconds <= 1800:
                        raise SystemExit("Usage: --stress [seconds from 0 to 1800]")
                    private_stress(address, directory, seconds)
                elif sys.argv[1:] == ["--live"]:
                    live_exercise(address, directory)
                elif sys.argv[1:] == ["--live-recovery"]:
                    live_recovery(address, directory)
                else:
                    exercise(address)
            finally:
                daemon.terminate()
                daemon.wait(timeout=3)
