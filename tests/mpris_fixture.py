"""Short private MPRIS exercise. Run with python3 -IB under timeout."""
import os
import subprocess
import tempfile
import sys
from threading import Thread
from pathlib import Path

import dbus.service
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib

SPOTIFY = os.environ.get("SHELL_LAB_FIXTURE_SPOTIFY") == "1"
NAME = "org.mpris.MediaPlayer2.spotify" if SPOTIFY else "org.mpris.MediaPlayer2.ShellLabFixture"
PATH = "/org/mpris/MediaPlayer2"
PLAYER = "org.mpris.MediaPlayer2.Player"
PROPS = dbus.PROPERTIES_IFACE
# No service directories or activation helpers.
CONFIG = os.path.splitext(__file__)[0] + ".conf"


class Player(dbus.service.Object):
    index = 0
    status = "Paused"
    get_all_calls = 0
    get_position_calls = 0
    set_position_calls = 0
    position_us = 12_000_000
    custom_title = ""

    @dbus.service.method(PROPS, in_signature="s", out_signature="a{sv}")
    def GetAll(self, interface):
        self.get_all_calls += 1
        return self.properties(interface)

    def properties(self, interface):
        if interface != PLAYER:
            raise dbus.exceptions.DBusException("Unknown interface")
        state = {
            "PlaybackStatus": self.status,
            "Position": dbus.Int64(self.position_us),
            "Rate": dbus.Double(1.0),
            "CanSeek": True,
            "Metadata": dbus.Dictionary({
                "mpris:trackid": dbus.ObjectPath(f"/track/{self.index}"),
                "mpris:length": dbus.Int64((180_000_000, 120_000_000)[self.index]),
                "mpris:artUrl": (Path(__file__).resolve().parent.parent / "assets" / "wallpapers" /
                                 ("02.jpg", "03.webp")[self.index]).as_uri(),
                "xesam:title": self.custom_title or ("First Song", "Café 月")[self.index],
                "xesam:artist": dbus.Array(["Test Artist"], signature="s"),
            }, signature="sv"),
            "CanControl": True, "CanPlay": True, "CanPause": True,
            "CanGoNext": True, "CanGoPrevious": True,
        }
        if SPOTIFY:
            metadata = state["Metadata"]
            metadata["mpris:trackid"] = dbus.String(f"/track/{self.index}")
            metadata["mpris:length"] = dbus.UInt64(metadata["mpris:length"])
            metadata["mpris:artUrl"] = "https://i.scdn.co/image/" + "a" * 40
        return state

    @dbus.service.method(PROPS, in_signature="ss", out_signature="v")
    def Get(self, interface, key):
        if key == "Position":
            self.get_position_calls += 1
        return self.properties(interface)[key]

    @dbus.service.signal(PROPS, signature="sa{sv}as")
    def PropertiesChanged(self, interface, changed, invalidated):
        pass

    def publish(self, key):
        self.PropertiesChanged(PLAYER, {key: self.Get(PLAYER, key)}, [])

    @dbus.service.method(PLAYER)
    def PlayPause(self):
        self.status = "Playing" if self.status == "Paused" else "Paused"
        if SPOTIFY and self.status == "Playing" and not self.set_position_calls:
            # Reproduce the native notification before the bar publishes its cover.
            service = "org.freedesktop.Notifications"
            proxy = self.connection.get_object(service, "/org/freedesktop/Notifications", introspect=False)
            dbus.Interface(proxy, service).Notify(
                "Spotify", dbus.UInt32(0), "", "First Song", "Test Artist · Album",
                dbus.Array(["opaque-id", "Skip"], signature="s"),
                dbus.Dictionary({}, signature="sv"), dbus.Int32(-1), timeout=1)
        self.publish("PlaybackStatus")

    @dbus.service.method(PLAYER)
    def Next(self):
        self.index = (self.index + 1) % 2
        self.position_us = 0
        self.publish("Metadata")

    @dbus.service.signal(PLAYER, signature="x")
    def Seeked(self, position):
        pass

    @dbus.service.method(PLAYER, in_signature="ox", out_signature="")
    def SetPosition(self, track, position):
        self.set_position_calls += 1
        if str(track) == f"/track/{self.index}" and 0 <= position <= (180_000_000, 120_000_000)[self.index]:
            self.position_us = int(position)
            self.Seeked(dbus.Int64(self.position_us))

    @dbus.service.method("org.shelllab.Fixture")
    def JumpExternal(self):
        self.position_us = 42_000_000
        self.Seeked(dbus.Int64(self.position_us))

    @dbus.service.method("org.shelllab.Fixture", in_signature="s", out_signature="")
    def SetTitle(self, title):
        self.custom_title = title
        self.publish("Metadata")

    @dbus.service.method("org.shelllab.Fixture")
    def RemovePlayer(self):
        self.connection.release_name(NAME)

    @dbus.service.method("org.shelllab.Fixture")
    def RestorePlayer(self):
        self.connection.request_name(NAME, dbus.bus.NAME_FLAG_DO_NOT_QUEUE)

    @dbus.service.method("org.shelllab.Fixture")
    def StopPlayer(self):
        self.status = "Stopped"
        self.publish("PlaybackStatus")

    @dbus.service.method("org.shelllab.Fixture")
    def PausePlayer(self):
        self.status = "Paused"
        self.publish("PlaybackStatus")

    @dbus.service.method(PLAYER)
    def Previous(self):
        self.index = (self.index - 1) % 2
        self.position_us = 0
        self.publish("Metadata")


def exercise(address):
    DBusGMainLoop(set_as_default=True)
    server = dbus.bus.BusConnection(address)
    client = dbus.bus.BusConnection(address)
    if server.request_name(NAME, dbus.bus.NAME_FLAG_DO_NOT_QUEUE) != dbus.bus.REQUEST_NAME_REPLY_PRIMARY_OWNER:
        raise RuntimeError("Could not register fixture")
    player = Player(server, PATH)
    browser_server = dbus.bus.BusConnection(address)
    browser_name = "org.mpris.MediaPlayer2.firefox.instance123"
    if browser_server.request_name(browser_name, dbus.bus.NAME_FLAG_DO_NOT_QUEUE) != dbus.bus.REQUEST_NAME_REPLY_PRIMARY_OWNER:
        raise RuntimeError("Could not register browser fixture")
    browser = Player(browser_server, PATH)
    browser.status = "Playing"
    browser.custom_title = "Browser video"
    loop = GLib.MainLoop()
    worker = Thread(target=loop.run, daemon=True)
    worker.start()
    try:
        if len(sys.argv) > 1:
            environment = dict(os.environ, DBUS_SESSION_BUS_ADDRESS=address, SHELL_LAB_PRIVATE_MPRIS="1")
            subprocess.run(sys.argv[1:], env=environment, check=True, timeout=5)
            if browser.get_all_calls or browser.get_position_calls or browser.set_position_calls:
                raise RuntimeError("Browser fixture received media requests")
            print("Firefox fixture ignored")
            expected = os.environ.get("SHELL_LAB_EXPECT_GETALL")
            if expected is not None:
                if player.get_all_calls != int(expected):
                    raise RuntimeError(f"Expected {expected} GetAll, got {player.get_all_calls}")
                print(f"Verified {player.get_all_calls} initial GetAll calls across external changes and idle wait")
            for name, actual in [
                ("SHELL_LAB_EXPECT_POSITION_GET", player.get_position_calls),
                ("SHELL_LAB_EXPECT_POSITION_SET", player.set_position_calls),
            ]:
                expected = os.environ.get(name)
                if expected is not None and actual != int(expected):
                    raise RuntimeError(f"{name}: expected {expected}, got {actual}")
                if expected is not None:
                    print(f"{name}: {actual} verified")
        if NAME not in client.list_names():
            raise RuntimeError("Player discovery failed")
        proxy = client.get_object(NAME, PATH, introspect=False)
        controls = dbus.Interface(proxy, PLAYER)
        props = dbus.Interface(proxy, PROPS)
        for action, status, title in [
            (None, "Paused", "First Song"),
            ("PlayPause", "Playing", "First Song"),
            ("Next", "Playing", "Café 月"),
            ("Previous", "Playing", "First Song"),
            ("PlayPause", "Paused", "First Song"),
        ]:
            if action:
                getattr(controls, action)(timeout=1)
            state = props.GetAll(PLAYER, timeout=1)
            metadata = state["Metadata"]
            actual = state["PlaybackStatus"], metadata["xesam:title"], list(metadata["xesam:artist"])
            if actual != (status, title, ["Test Artist"]):
                raise RuntimeError(f"Unexpected player state {actual!r}")
            print(action or "Discovered", status, title)
        player.remove_from_connection()
        server.release_name(NAME)
        if NAME in client.list_names():
            raise RuntimeError("Player still registered")
        print("Player disconnected")
    finally:
        loop.quit()
        worker.join(timeout=1)
        client.close()
        server.close()
        browser_server.close()


def main(directory):
    address = "unix:path=" + directory + "/bus"
    with subprocess.Popen(
        ["dbus-daemon", "--nofork", "--config-file=" + CONFIG,
         "--address=" + address, "--print-address=1"],
        stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
    ) as daemon:
        try:
            if daemon.stdout.readline().decode().split(",")[0].strip() != address:
                raise RuntimeError("Private bus failed to start")
            exercise(address)
        finally:
            daemon.terminate()
            try:
                daemon.wait(timeout=1)
            except subprocess.TimeoutExpired:
                daemon.kill()


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir=os.path.dirname(__file__)) as directory:
        main(directory)
