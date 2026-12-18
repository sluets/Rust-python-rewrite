"""Interrupt and replace a private session bus while native workers stay alive."""
import os
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path
from queue import Queue

import dbus
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib

# Python's isolated mode omits the script directory from sys.path.
sys.path.insert(0, str(Path(__file__).resolve().parent))
from mpris_fixture import NAME as PLAYER_NAME, PATH as PLAYER_PATH, Player
from tray_fixture import ITEM_NAME, ITEM_PATH, WATCHER, WATCHER_PATH, Item, Menu

NOTIFICATIONS = "org.freedesktop.Notifications"
NOTIFICATION_PATH = "/org/freedesktop/Notifications"
CONFIG = Path(__file__).with_suffix(".conf")


class Fixture:
    def __init__(self, address):
        self.address = address
        self.daemon = subprocess.Popen(
            ["dbus-daemon", "--nofork", "--config-file=" + str(CONFIG),
             "--address=" + address, "--print-address=1"],
            stdout=subprocess.PIPE, text=True,
        )
        self.connections = []
        try:
            assert self.daemon.stdout.readline().split(",")[0].strip() == address
            # Allocate the player first on both buses, deliberately reusing its
            # unique name when the replacement bus starts.
            self.player_bus = self.connect()
            assert self.player_bus.request_name(PLAYER_NAME, dbus.bus.NAME_FLAG_DO_NOT_QUEUE) == 1
            self.player = Player(self.player_bus, PLAYER_PATH)
            self.item_bus = self.connect()
            assert self.item_bus.request_name(ITEM_NAME, dbus.bus.NAME_FLAG_DO_NOT_QUEUE) == 1
            self.events = Queue()
            self.item = Item(self.item_bus, ITEM_PATH, "Fixture", self.events)
            self.menu = Menu(self.item_bus, self.events)
            self.client = self.connect()
        except BaseException:
            self.close()
            raise

    def connect(self):
        connection = dbus.bus.BusConnection(self.address)
        self.connections.append(connection)
        return connection

    def publish(self, summary):
        deadline = time.monotonic() + 5
        while not all(self.client.name_has_owner(name) for name in (WATCHER, NOTIFICATIONS)):
            assert time.monotonic() < deadline, "Service names not acquired"
            time.sleep(0.02)
        watcher = dbus.Interface(
            self.item_bus.get_object(WATCHER, WATCHER_PATH, introspect=False), WATCHER)
        registered = threading.Event()
        errors = []

        def complete(*args):
            registered.set()

        def failed(error):
            errors.append(error)
            registered.set()

        # Register as the actual owner and let its main loop serve property calls.
        watcher.RegisterStatusNotifierItem(ITEM_NAME, reply_handler=complete,
                                           error_handler=failed, timeout=2)
        assert registered.wait(3), "Tray registration timed out"
        assert not errors, errors
        notices = dbus.Interface(
            self.client.get_object(NOTIFICATIONS, NOTIFICATION_PATH, introspect=False), NOTIFICATIONS)
        notification_id = notices.Notify(
            "Recovery fixture", dbus.UInt32(0), "", summary, "body",
            dbus.Array([], signature="s"), dbus.Dictionary({}, signature="sv"),
            dbus.Int32(0), timeout=2)
        assert notification_id

    def close(self):
        # Terminate this exact child process, never the desktop session bus.
        if self.daemon.poll() is None:
            self.daemon.terminate()
            try:
                self.daemon.wait(timeout=2)
            except subprocess.TimeoutExpired:
                self.daemon.kill()
                self.daemon.wait()
        for connection in self.connections:
            if connection.get_is_connected():
                connection.close()


def read_until(process, marker):
    for line in process.stdout:
        print(line, end="", flush=True)
        if marker in line:
            return
    raise RuntimeError(f"Recovery test exited before {marker}")


def exercise(address):
    DBusGMainLoop(set_as_default=True)
    loop = GLib.MainLoop()
    worker = threading.Thread(target=loop.run, daemon=True)
    worker.start()
    first = replacement = process = None
    try:
        first = Fixture(address)
        env = dict(os.environ, DBUS_SESSION_BUS_ADDRESS=address,
                   SHELL_LAB_PRIVATE_RECOVERY="1")
        process = subprocess.Popen(sys.argv[1:], env=env, stdout=subprocess.PIPE,
                                   text=True, bufsize=1)
        read_until(process, "recovery ready")
        first.publish("Before reconnect")
        read_until(process, "recovery initial state")
        assert first.player.get_all_calls == 1
        assert first.item.reads == 1
        first.close()
        read_until(process, "recovery state cleared")
        # Leave the bus unavailable across multiple failed connection attempts.
        time.sleep(2.2)
        replacement = Fixture(address)
        replacement.publish("After reconnect")
        read_until(process, "recovery actions passed")
        read_until(process, "recovery idle passed")
        assert replacement.player.status == "Playing"
        assert replacement.player.get_all_calls == 1, replacement.player.get_all_calls
        assert replacement.item.reads == 1, replacement.item.reads
        expected = [("show", 0), ("layout", 0), ("clicked", 1)]
        assert [replacement.events.get(timeout=1) for _ in expected] == expected
        assert replacement.events.empty(), "Stale tray action reached replacement bus"
        replacement.close()
        read_until(process, "recovery shutdown passed")
        for line in process.stdout:
            print(line, end="", flush=True)
        assert process.wait(timeout=3) == 0
        print("Verified recovery, fresh identities, stale action rejection, zero idle property polling and offline shutdown")
    finally:
        if process is not None and process.poll() is None:
            process.terminate()
            process.wait(timeout=3)
        for fixture in (replacement, first):
            if fixture is not None:
                fixture.close()
        loop.quit()
        worker.join(timeout=1)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir=Path(__file__).resolve().parent) as directory:
        exercise("unix:path=" + directory + "/bus")
