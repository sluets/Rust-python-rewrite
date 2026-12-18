"""Private StatusNotifierItem/DBusMenu fixture for the Rust watcher and host."""
import json
import os
import shutil
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path
from queue import Queue

import dbus.service
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib

WATCHER = "org.kde.StatusNotifierWatcher"
WATCHER_PATH = "/StatusNotifierWatcher"
ITEM = "org.kde.StatusNotifierItem"
ITEM_NAME = "org.kde.StatusNotifierItem-fixture"
ITEM_PATH = "/StatusNotifierItem"
MENU = "com.canonical.dbusmenu"
PROPS = dbus.PROPERTIES_IFACE


def pixmap(argb):
    return dbus.Array([dbus.Struct((1, 1, dbus.ByteArray(bytes(argb))), signature="iiay")], signature="(iiay)")


class Item(dbus.service.Object):
    def __init__(self, connection, path, title, events):
        super().__init__(connection, path)
        self.title = title
        self.app_id = "fixture"
        self.status = "Active"
        self.argb = [128, 200, 100, 50]
        self.overlay = [255, 255, 0, 0]
        self.tooltip = "<b>Fixture details</b><br/>Status &amp; more"
        self.events = events
        self.reads = 0

    @dbus.service.method(PROPS, in_signature="s", out_signature="a{sv}")
    def GetAll(self, interface):
        assert interface == ITEM
        self.reads += 1
        return {"Id": self.app_id, "Title": self.title, "Status": self.status,
                "IconName": "", "IconPixmap": pixmap(self.argb),
                "AttentionIconPixmap": pixmap([255, 0, 255, 0]),
                "OverlayIconPixmap": pixmap(self.overlay),
                "ToolTip": dbus.Struct(("", pixmap([255, 20, 40, 60]), "Fixture tip", self.tooltip), signature="sa(iiay)ss"),
                "ItemIsMenu": False, "Menu": dbus.ObjectPath("/MenuBar")}

    @dbus.service.method(ITEM, in_signature="ii")
    def Activate(self, x, y):
        self.events.put(("activate",))

    @dbus.service.method(ITEM, in_signature="ii")
    def SecondaryActivate(self, x, y):
        self.events.put(("secondary",))

    @dbus.service.method(ITEM, in_signature="is")
    def Scroll(self, delta, orientation):
        self.events.put(("scroll", int(delta), str(orientation)))

    @dbus.service.signal(ITEM, signature="s")
    def NewStatus(self, status):
        pass

    @dbus.service.signal(ITEM)
    def NewIcon(self):
        pass

    @dbus.service.signal(ITEM)
    def NewOverlayIcon(self):
        pass

    @dbus.service.signal(ITEM)
    def NewToolTip(self):
        pass


class Menu(dbus.service.Object):
    def __init__(self, connection, events):
        super().__init__(connection, "/MenuBar")
        self.events = events

    @dbus.service.method(MENU, in_signature="i", out_signature="b")
    def AboutToShow(self, id_):
        self.events.put(("show", int(id_)))
        return False

    @dbus.service.method(MENU, in_signature="iias", out_signature="u(ia{sv}av)")
    def GetLayout(self, parent, depth, properties):
        def node(id_, props, children=(), variant=False):
            return dbus.Struct((dbus.Int32(id_), dbus.Dictionary(props, signature="sv"), dbus.Array(children, signature="v")),
                               signature="ia{sv}av", variant_level=int(variant))
        self.events.put(("layout", int(parent)))
        if parent == 2:
            children = [node(5, {"label": "_Play"}, variant=True)]
        else:
            children = [node(1, {"label": "_Open"}, variant=True),
                        node(2, {"label": "_More", "children-display": "submenu"}, variant=True),
                        node(3, {"type": "separator"}, variant=True),
                        node(4, {"label": "Disabled", "enabled": False}, variant=True),
                        node(6, {"label": "Hidden", "visible": False}, variant=True)]
        return 1, node(parent, {}, children)

    @dbus.service.method(MENU, in_signature="isvu")
    def Event(self, id_, event, data, timestamp):
        self.events.put((str(event), int(id_)))


class Watcher(dbus.service.Object):
    def __init__(self, connection):
        super().__init__(connection, WATCHER_PATH)
        self.items = [ITEM_NAME + ITEM_PATH]
        self.host = threading.Event()

    @dbus.service.method(WATCHER, in_signature="s")
    def RegisterStatusNotifierHost(self, name):
        assert str(name).startswith("org.kde.StatusNotifierHost-")
        self.host.set()

    @dbus.service.method(PROPS, in_signature="ss", out_signature="v")
    def Get(self, interface, property_):
        assert interface == WATCHER and property_ == "RegisteredStatusNotifierItems"
        return dbus.Array(self.items, signature="s")

    @dbus.service.signal(WATCHER, signature="s")
    def StatusNotifierItemRegistered(self, name):
        pass

    @dbus.service.signal(WATCHER, signature="s")
    def StatusNotifierItemUnregistered(self, name):
        pass


def exercise(address, external, command):
    DBusGMainLoop(set_as_default=True)
    client = dbus.bus.BusConnection(address)
    server = dbus.bus.BusConnection(address)
    assert server.request_name(ITEM_NAME, dbus.bus.NAME_FLAG_DO_NOT_QUEUE) == dbus.bus.REQUEST_NAME_REPLY_PRIMARY_OWNER
    events = Queue()
    item = Item(server, ITEM_PATH, "Fixture", events)
    second = Item(server, "/CustomItem", "Custom", events)
    menu = Menu(server, events)
    watcher_ready = threading.Event()
    watcher = None
    watcher_connection = None
    if external:
        watcher_connection = dbus.bus.BusConnection(address)
        assert watcher_connection.request_name(WATCHER, dbus.bus.NAME_FLAG_DO_NOT_QUEUE) == dbus.bus.REQUEST_NAME_REPLY_PRIMARY_OWNER
        watcher = Watcher(watcher_connection)
        watcher_ready.set()
    else:
        client.add_signal_receiver(lambda name, old, new: watcher_ready.set() if new else None,
                                   signal_name="NameOwnerChanged", dbus_interface="org.freedesktop.DBus", arg0=WATCHER)
    loop = GLib.MainLoop()
    worker = threading.Thread(target=loop.run, daemon=True)
    worker.start()
    probe = dbus.Interface(client.get_object(ITEM_NAME, ITEM_PATH, introspect=False), PROPS)
    assert probe.GetAll(ITEM, timeout=2)["Title"] == "Fixture"
    item.reads = 0
    env = dict(os.environ, DBUS_SESSION_BUS_ADDRESS=address, SHELL_LAB_PRIVATE_TRAY="1")
    with subprocess.Popen(command, env=env, stdout=subprocess.PIPE, text=True, bufsize=1) as process:
        def read_until(marker):
            while True:
                line = process.stdout.readline()
                if not line:
                    raise RuntimeError(f"Tray test exited before {marker}")
                print(line, end="", flush=True)
                if marker in line:
                    return

        def register(proxy, name):
            # Never hold the exporting connection in a synchronous call
            # while the host is trying to load properties from that connection.
            finished = threading.Event()
            errors = []
            def success():
                finished.set()
            def failure(error):
                errors.append(error)
                finished.set()
            proxy.RegisterStatusNotifierItem(name, reply_handler=success, error_handler=failure, timeout=2)
            assert finished.wait(3), "Registration did not complete"
            assert not errors, errors

        try:
            assert watcher_ready.wait(3), "Watcher name not acquired"
            if external:
                assert watcher.host.wait(3), "Host not registered with existing watcher"
                assert client.get_name_owner(WATCHER) == watcher_connection.get_unique_name()
            else:
                proxy = dbus.Interface(server.get_object(WATCHER, WATCHER_PATH, introspect=False), WATCHER)
                register(proxy, ITEM_NAME)
                register(proxy, ITEM_NAME)
                props = dbus.Interface(client.get_object(WATCHER, WATCHER_PATH, introspect=False), PROPS)
                assert list(props.Get(WATCHER, "RegisteredStatusNotifierItems")) == [ITEM_NAME + ITEM_PATH]
                assert props.Get(WATCHER, "IsStatusNotifierHostRegistered")
                assert props.Get(WATCHER, "ProtocolVersion") == 0
            read_until("tray actions complete")
            expected = [("activate",), ("secondary",), ("scroll", -120, "vertical"), ("show", 0), ("layout", 0), ("show", 2), ("layout", 2), ("clicked", 5)]
            for event in expected:
                assert events.get(timeout=2) == event, event
            assert item.reads == 1, item.reads
            time.sleep(1.1)
            assert item.reads == 1, "Idle tray queried properties again"
            print("Verified registration, menu actions and zero idle property polling", flush=True)
            item.argb = [255, 12, 34, 56]
            item.NewIcon()
            read_until("tray icon updated")
            item.overlay = [255, 0, 0, 255]
            item.NewOverlayIcon()
            read_until("tray overlay updated")
            item.tooltip = "Updated tooltip"
            item.NewToolTip()
            read_until("tray tooltip updated")
            item.status = "NeedsAttention"
            item.NewStatus(item.status)
            read_until("tray attention")
            item.status = "Passive"
            item.NewStatus(item.status)
            read_until("tray passive")
            if external:
                name = server.get_unique_name() + "/CustomItem"
                watcher.items.append(name)
                watcher.StatusNotifierItemRegistered(name)
            else:
                register(proxy, "/CustomItem")
                assert len(props.Get(WATCHER, "RegisteredStatusNotifierItems")) == 2
            read_until("tray custom item")
            if external:
                old = watcher.items[:]
                watcher.items.clear()
                for name in old:
                    watcher.StatusNotifierItemUnregistered(name)
            else:
                server.release_name(ITEM_NAME)
                server.close()
            read_until("tray empty")
            for line in process.stdout:
                print(line, end="", flush=True)
            assert process.wait(timeout=3) == 0
            assert item.reads == 6, item.reads
            assert second.reads == 1, second.reads
            print("Verified 6 event-triggered reads for initial/icon/overlay/tooltip/attention/passive and 1 custom-item discovery", flush=True)
        finally:
            print(f"Fixture property reads: {item.reads}, {second.reads}", flush=True)
            if process.poll() is None:
                process.terminate()
                process.wait(timeout=3)
            loop.quit()
            worker.join(timeout=1)
            client.close()
            if server.get_is_connected():
                server.close()
            if watcher_connection is not None:
                watcher_connection.close()


def live_exercise(address, directory, check_tooltip=False, check_toggle=False):
    """Render registered tray icons on an isolated non-reserving bar."""
    root = Path(__file__).resolve().parent.parent
    working = Path(directory).resolve() / "live"
    working.mkdir()
    shutil.copytree(root / "config", working / "config")
    (working / "assets").symlink_to(root / "assets", target_is_directory=True)
    config = working / "config" / "bar.toml"
    namespace = "hyprshell-tray-private-test"
    text = config.read_text().replace("reserve_space = true", "reserve_space = false", 1).replace("margin = 8", "margin = 60", 1)
    if check_tooltip:
        text = "\n".join('modules = ["tray", "space"]' if line.startswith("modules =") else line for line in text.splitlines()) + "\n"
    config.write_text(f'namespace = "{namespace}"\n' + text)
    DBusGMainLoop(set_as_default=True)
    server = dbus.bus.BusConnection(address)
    client = dbus.bus.BusConnection(address)
    assert server.request_name(ITEM_NAME, dbus.bus.NAME_FLAG_DO_NOT_QUEUE) == dbus.bus.REQUEST_NAME_REPLY_PRIMARY_OWNER
    item = Item(server, ITEM_PATH, "Fixture", Queue())
    item.app_id = "nm-applet"
    watcher_ready = threading.Event()
    client.add_signal_receiver(lambda name, old, new: watcher_ready.set() if new else None,
                               signal_name="NameOwnerChanged", dbus_interface="org.freedesktop.DBus", arg0=WATCHER)
    loop = GLib.MainLoop()
    worker = threading.Thread(target=loop.run, daemon=True)
    worker.start()
    env = dict(os.environ, DBUS_SESSION_BUS_ADDRESS=address, SHELL_LAB_TRACE="1")
    binary = root / "target" / "release" / "shell-lab"
    command = [str(binary), "--app", "live-bar"]
    if check_tooltip:
        command.append("--debug-input")
    with subprocess.Popen(command, cwd=working, env=env,
                          stderr=subprocess.PIPE, text=True, bufsize=1) as process:
        def read_until(marker):
            while True:
                line = process.stderr.readline()
                if not line:
                    raise RuntimeError(f"Live tray bar exited before {marker}")
                print(line, end="", flush=True)
                if marker in line:
                    return
        try:
            assert watcher_ready.wait(3), "Private watcher not acquired"
            proxy = dbus.Interface(server.get_object(WATCHER, WATCHER_PATH, introspect=False), WATCHER)
            registered = threading.Event()
            errors = []
            proxy.RegisterStatusNotifierItem(ITEM_NAME, reply_handler=lambda: registered.set(),
                                             error_handler=lambda error: (errors.append(error), registered.set()), timeout=2)
            assert registered.wait(3) and not errors, errors
            read_until("Live tray refreshed: 1 visible of 1")
            read_until("frame bar")
            deadline = time.monotonic() + 3
            while True:
                layers = subprocess.check_output(["hyprctl", "layers"], text=True)
                matching = [line for line in layers.splitlines() if f"namespace: {namespace}," in line]
                if matching:
                    break
                assert time.monotonic() < deadline, layers
                time.sleep(.05)
            print("Live isolated tray bar", matching[0].strip(), flush=True)
            if check_toggle:
                def bars():
                    monitors = json.loads(subprocess.check_output(["hyprctl", "-j", "layers"], text=True))
                    return {name: entry["address"] for name, monitor in monitors.items()
                            for entries in monitor["levels"].values() for entry in entries
                            if entry["namespace"] == namespace and entry["pid"] == process.pid}

                monitors = json.loads(subprocess.check_output(["hyprctl", "-j", "monitors"], text=True))
                focused = next(monitor["name"] for monitor in monitors if monitor["focused"])
                expected = {monitor["name"] for monitor in monitors}
                deadline = time.monotonic() + 3
                before = bars()
                while set(before) != expected:
                    assert time.monotonic() < deadline, before
                    time.sleep(.05)
                    before = bars()
                subprocess.run([str(binary), "--toggle-bar"], cwd=working, env=env, check=True)
                read_until(f"Bar hidden on {focused}")
                deadline = time.monotonic() + 3
                other = {name: layer for name, layer in before.items() if name != focused}
                while bars() != other:
                    assert time.monotonic() < deadline, bars()
                    time.sleep(.05)
                subprocess.run([str(binary), "--toggle-bar"], cwd=working, env=env, check=True)
                read_until(f"Bar restored on {focused}")
                read_until("frame bar")
                deadline = time.monotonic() + 3
                while set(bars()) != expected:
                    assert time.monotonic() < deadline, bars()
                    time.sleep(.05)
                assert all(bars()[name] == layer for name, layer in other.items())
                assert process.poll() is None
                print(f"Bar toggle verified on {focused}; {len(other)} other bar(s) retained", flush=True)
            if check_tooltip:
                def layer_by_name(name):
                    monitors = json.loads(subprocess.check_output(["hyprctl", "-j", "layers"], text=True))
                    return next((entry for monitor in monitors.values() for entries in monitor["levels"].values()
                                 for entry in entries if entry["namespace"] == name and entry["pid"] == process.pid), None)

                def move(x, y):
                    result = subprocess.check_output(["hyprctl", "dispatch", f"hl.dsp.cursor.move({{ x = {x}, y = {y} }})"], text=True)
                    assert result.strip() == "ok", result

                original = json.loads(subprocess.check_output(["hyprctl", "-j", "cursorpos"], text=True))
                bar = layer_by_name(namespace)
                tooltip_namespace = "hyprshell-tray-tooltip"
                try:
                    move(bar["x"] + 27, bar["y"] + bar["h"] // 2)
                    time.sleep(.2)
                    assert layer_by_name(tooltip_namespace) is None, "Tooltip opened before hover delay"
                    deadline = time.monotonic() + 3
                    tooltip = layer_by_name(tooltip_namespace)
                    while not tooltip and time.monotonic() < deadline:
                        time.sleep(.05)
                        tooltip = layer_by_name(tooltip_namespace)
                    if not tooltip:
                        print("Cursor at timeout:", subprocess.check_output(["hyprctl", "-j", "cursorpos"], text=True), flush=True)
                        process.terminate()
                        process.wait(timeout=3)
                        print(process.stderr.read(), flush=True)
                        raise RuntimeError("Tooltip did not map after hover")
                    read_until("frame tray-tooltip")
                    assert tooltip and tooltip["y"] >= bar["y"] + bar["h"], tooltip
                    print("Live tooltip mapped below tray after hover delay", tooltip, flush=True)
                    item.tooltip = "Live tooltip updated"
                    item.NewToolTip()
                    read_until("Live tray refreshed")
                    read_until("frame tray-tooltip")
                    assert layer_by_name(tooltip_namespace)["address"] == tooltip["address"]
                    print("Live tooltip refreshed on NewToolTip in the same layer", flush=True)
                    move(bar["x"] + bar["w"] // 2, bar["y"] + bar["h"] // 2)
                    deadline = time.monotonic() + 2
                    while layer_by_name(tooltip_namespace):
                        assert time.monotonic() < deadline, "Tooltip remained after pointer left icon"
                        time.sleep(.05)
                    print("Live tooltip dismissed on pointer leave", flush=True)
                finally:
                    move(original["x"], original["y"])
            item.argb = [255, 40, 90, 220]
            item.NewIcon()
            read_until("Live tray refreshed: 1 visible of 1")
            read_until("frame bar")
            item.status = "Passive"
            item.NewStatus(item.status)
            read_until("Live tray refreshed: 0 visible of 1")
            read_until("frame bar")
            server.release_name(ITEM_NAME)
            read_until("Live tray refreshed: 0 visible of 0")
            read_until("frame bar")
            print("Live icon registration, change, passive state and removal rendered", flush=True)
        finally:
            if process.poll() is None:
                process.terminate()
                process.wait(timeout=3)
            loop.quit()
            worker.join(timeout=1)
            client.close()
            server.close()


if __name__ == "__main__":
    config = str(Path(__file__).with_suffix(".conf"))
    external = sys.argv[1] == "--external"
    command = sys.argv[2:] if external else sys.argv[1:]
    with tempfile.TemporaryDirectory(dir=Path(__file__).parent) as directory:
        address = "unix:path=" + directory + "/bus"
        with subprocess.Popen(["dbus-daemon", "--nofork", "--config-file=" + config,
                               "--address=" + address, "--print-address=1"],
                              stdin=subprocess.DEVNULL, stdout=subprocess.PIPE) as daemon:
            try:
                assert daemon.stdout.readline().decode().split(",")[0].strip() == address
                if sys.argv[1:] in (["--live"], ["--live-tooltip"], ["--live-toggle"]):
                    live_exercise(address, directory, check_tooltip=sys.argv[1:] == ["--live-tooltip"],
                                  check_toggle=sys.argv[1:] == ["--live-toggle"])
                else:
                    exercise(address, external, command)
            finally:
                daemon.terminate()
                daemon.wait(timeout=3)
