"""Exercise one private resident shell on the current Hyprland displays."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
from threading import Thread

import dbus
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib

sys.path.insert(0, str(Path(__file__).resolve().parent))
from bar_recovery_fixture import ROOT, WATCHER, process, setup, snapshot, wait_for
from mpris_fixture import CONFIG, NAME, PATH, Player, PLAYER
from notifications_fixture import NAME as NOTIFICATIONS, PATH as NOTICE_PATH


def exercise(folder, address, bus):
    namespace = "hyprshell-host-" + folder.name
    env = setup(folder, namespace, address)
    config = folder / "config"
    shutil.copytree(ROOT / "config/themes", config / "themes", dirs_exist_ok=True)
    shutil.copy(ROOT / "config/theme.toml", config / "theme.toml")
    notice_config = config / "notifications.toml"
    notice_config.write_text('namespace = "' + namespace + '-notice"\n' + notice_config.read_text())
    wallpaper = folder / "Pictures/Wallpapers"
    wallpaper.mkdir(parents=True)
    shutil.copy(ROOT / "assets/wallpapers/02.jpg", wallpaper)
    binary = str(ROOT / "target/release/shell-lab")
    outputs, resident = snapshot(namespace)
    assert outputs
    expected = dict(resident)
    expected.update({(name, namespace): 1 for name in outputs})
    player = Player(bus, PATH)
    assert bus.request_name(NAME, dbus.bus.NAME_FLAG_DO_NOT_QUEUE) == 1
    player.status = "Playing"
    trace = folder / "host.log"
    with trace.open("w") as log, process([binary, "--app", "live-shell"], folder, env,
                                         stdout=log, stderr=subprocess.STDOUT) as host:
        def open_mode(mode):
            subprocess.run([binary, "--app", mode], cwd=folder, env=env, timeout=3, check=True)

        def windows():
            clients = json.loads(subprocess.check_output(["hyprctl", "-j", "clients"], timeout=2))
            return [(c["class"], c["address"]) for c in clients if c["pid"] == host.pid and c["mapped"]]

        def layers():
            return subprocess.check_output(["hyprctl", "layers"], timeout=2, text=True).count(
                "namespace: " + namespace + "-notice,")

        def ready():
            return snapshot(namespace) == (outputs, expected) and all(
                bus.name_has_owner(name) for name in (NOTIFICATIONS, WATCHER))

        try:
            wait_for(ready, "Combined bar, watcher and notifications", host)
            wait_for(lambda: "Live media refreshed: player=true, playing=true" in trace.read_text(),
                     "Player discovery", host)
            for name in (NOTIFICATIONS, WATCHER):
                assert bus.call_blocking("org.freedesktop.DBus", "/org/freedesktop/DBus",
                                         "org.freedesktop.DBus", "GetConnectionUnixProcessID",
                                         "s", (bus.get_name_owner(name),)) == host.pid
            open_mode("live-shell")
            open_mode("live-bar")
            open_mode("notification-daemon")
            print("Combined owner", host.pid, "outputs", outputs, flush=True)
            modes = ["calculator", "timer", "power-menu", "wallpapers", "theme", "applications", "windows"]
            for count, mode in enumerate(modes, 1):
                open_mode(mode)
                wait_for(lambda: len(windows()) == count, mode, host)
                print("Mapped", mode, windows()[-1][0], flush=True)
            identities = dict(windows())
            assert len(identities) == len(modes)
            for mode in modes:
                open_mode(mode)
            wait_for(lambda: "Application launcher loaded" in trace.read_text(), "Catalog ready", host)
            assert dict(windows()) == identities
            assert len(windows()) == len(modes)
            offset = len(trace.read_text())
            player.status = "Paused"
            player.PropertiesChanged(PLAYER, {"PlaybackStatus": player.status}, [])
            wait_for(lambda: "Live media refreshed: player=true, playing=false" in trace.read_text()[offset:],
                     "Paused state", host)
            bar_config = config / "bar.toml"
            bar_config.write_text(bar_config.read_text().replace("height = 38", "height = 39"))
            wait_for(lambda: "Configuration reloaded" in trace.read_text()[offset:], "Reload", host)
            assert dict(windows()) == identities
            assert "Reopening hyprshell." not in trace.read_text()
            assert "Window switcher refreshed to" in trace.read_text()
            print("Media update and configuration reload with all windows open", flush=True)
            client = dbus.Interface(bus.get_object(NOTIFICATIONS, NOTICE_PATH, introspect=False), NOTIFICATIONS)
            notice = client.Notify("Shell fixture", dbus.UInt32(0), "", "Combined shell", "Test",
                                   dbus.Array([], signature="s"), dbus.Dictionary({}, signature="sv"),
                                   dbus.Int32(0), timeout=2)
            wait_for(lambda: layers() == 1, "Notification overlay", host)
            assert ready()
            client.CloseNotification(notice, timeout=2)
            wait_for(lambda: layers() == 0, "Notification cleanup", host)
            print("One notification with all utilities open", flush=True)
            for name, address in reversed(list(identities.items())):
                assert (name, address) in windows()
                subprocess.run(["hyprctl", "dispatch",
                                f'hl.dsp.window.close({{ window = "address:{address}" }})'],
                               check=True, timeout=2, stdout=subprocess.DEVNULL)
                wait_for(lambda: (name, address) not in windows(), "Close " + name, host)
                assert ready()
            assert not windows()
            print("All utilities closed, both bars and service names retained", flush=True)
        except Exception:
            print(trace.read_text()[-1800:], flush=True)
            raise
    wait_for(lambda: snapshot(namespace) == (outputs, resident) and not layers()
             and not any(bus.name_has_owner(name) for name in (NOTIFICATIONS, WATCHER)),
             "Private host cleanup")
    print("Private layers and names cleared", flush=True)


if __name__ == "__main__":
    if sys.argv[1:] != ["--live"]:
        raise SystemExit("Use --live to open the isolated shell utilities")
    with tempfile.TemporaryDirectory(dir=ROOT / "target") as tmp:
        folder = Path(tmp)
        address = "unix:path=" + tmp + "/bus"
        env = dict(os.environ, TMPDIR=tmp, XDG_CACHE_HOME=tmp)
        with process(["dbus-daemon", "--nofork", "--config-file=" + CONFIG,
                      "--address=" + address, "--print-address=1"], folder, env,
                     stdout=subprocess.PIPE) as daemon:
            assert daemon.stdout.readline().decode().split(",")[0].strip() == address
            DBusGMainLoop(set_as_default=True)
            bus = dbus.bus.BusConnection(address)
            loop = GLib.MainLoop()
            worker = Thread(target=loop.run, daemon=True)
            worker.start()
            try:
                exercise(folder, address, bus)
            finally:
                loop.quit()
                worker.join(timeout=3)
                bus.close()
