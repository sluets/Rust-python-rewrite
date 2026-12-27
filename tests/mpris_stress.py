"""Short private MPRIS burst and slow-player check on a non-reserving Hyprland bar."""
import os
import re
import subprocess
import sys
import tempfile
import time
from pathlib import Path
from threading import Event, Thread

sys.path.insert(0, str(Path(__file__).resolve().parent))
from bar_recovery_fixture import COMMAND, ROOT, process, setup, snapshot, wait_for
from mpris_fixture import CONFIG, DBusGMainLoop, GLib, NAME, PATH, PLAYER, Player, dbus


class SlowPlayer(Player):
    def __init__(self, connection):
        super().__init__(connection, PATH)
        self.stall = Event()
        self.finished = Event()

    def properties(self, interface):
        # The test emits PlaybackStatus directly, so the next property read
        # is the bar's Position request. Block only the private player's loop.
        if self.stall.is_set():
            self.stall.clear()
            time.sleep(1.6)
            self.finished.set()
        return super().properties(interface)


def exercise(directory, address, player):
    namespace = "hyprshell-mpris-" + directory.name
    env = setup(directory, namespace, address)
    outputs, resident = snapshot(namespace)
    assert outputs
    expected = dict(resident)
    expected.update({(name, namespace): 1 for name in outputs})
    trace = directory / "bar.log"
    with trace.open("w") as log, process(COMMAND, directory, env, stdout=log,
                                       stderr=subprocess.STDOUT) as bar:
        def wait_trace(marker, offset, frames=False):
            def ready():
                lines = trace.read_text()[offset:]
                if marker not in lines:
                    return False
                if not frames:
                    return True
                ids = re.findall(r"^frame bar id=(\d+)", lines.split(marker, 1)[1], re.M)
                return len(set(ids)) == len(outputs)
            wait_for(ready, marker, bar)
            assert snapshot(namespace) == (outputs, expected)

        def sample():
            stats = Path(f"/proc/{bar.pid}/status").read_text()
            return {name: int(re.search(rf"^{name}:\s+(\d+)", stats, re.M)[1])
                    for name in ("VmRSS", "VmHWM", "Threads")}

        paused = "Live media refreshed: player=true, playing=false"
        playing = "Live media refreshed: player=true, playing=true"
        try:
            wait_trace(paused, 0, frames=True)
            before = sample()
            offset = len(trace.read_text())
            begin = time.monotonic()
            for index in range(5000):
                player.Seeked(dbus.Int64(index * 1000))
                if index % 5 == 0:
                    player.publish("Metadata")
            player.status = "Playing"
            player.publish("PlaybackStatus")
            wait_trace(playing, offset, frames=True)
            elapsed = time.monotonic() - begin
            lines = trace.read_text()[offset:]
            print(f"Bar {bar.pid}, 5000 seeks and 1000 metadata signals, "
                  f"final playing state in {elapsed:.3f}s, "
                  f"{lines.count('Live media refreshed:')} GUI updates", flush=True)
            print("Before and after (memory in KiB)", before, sample(), flush=True)
            assert player.get_all_calls == 1 and player.get_position_calls == 2
            offset = len(trace.read_text())
            player.stall.set()
            player.status = "Paused"
            player.PropertiesChanged(PLAYER, {"PlaybackStatus": player.status}, [])
            wait_for(lambda: not player.stall.is_set(), "Delayed Position request", bar)
            begin = time.monotonic()
            config = directory / "config/bar.toml"
            config.write_text(config.read_text().replace("height = 38", "height = 39"))
            wait_trace("Configuration reloaded", offset, frames=True)
            assert not player.finished.is_set()
            print(f"Reloaded and rendered {len(outputs)} bars during the stalled request "
                  f"in {time.monotonic()-begin:.3f}s", flush=True)
            wait_trace(paused, offset, frames=True)
            assert not player.finished.is_set(), "Player replied before the timeout"
            print(f"Paused state published after {time.monotonic()-begin:.3f}s", flush=True)
            assert player.finished.wait(3)
            offset = len(trace.read_text())
            player.status = "Playing"
            player.publish("PlaybackStatus")
            wait_trace(playing, offset, frames=True)
            time.sleep(1.1)
            assert player.get_all_calls == 1 and player.get_position_calls == 4
            print("Recovered with one GetAll and four Position reads, including 1.1s idle", flush=True)
        except Exception:
            print(trace.read_text()[-1200:], flush=True)
            raise
    wait_for(lambda: snapshot(namespace) == (outputs, resident), "Test bar cleanup")


if __name__ == "__main__":
    if sys.argv[1:] != ["--live"] or os.environ.get("SHELL_LAB_FIXTURE_SPOTIFY") == "1":
        raise SystemExit("Use --live with the default private player")
    with tempfile.TemporaryDirectory(dir=ROOT / "target") as tmp:
        directory = Path(tmp)
        address = "unix:path=" + str(directory / "bus")
        env = dict(os.environ, TMPDIR=tmp, XDG_CACHE_HOME=tmp)
        with process(["dbus-daemon", "--nofork", "--config-file=" + CONFIG,
                      "--address=" + address, "--print-address=1"], directory, env,
                     stdout=subprocess.PIPE) as daemon:
            assert daemon.stdout.readline().decode().split(",")[0].strip() == address
            DBusGMainLoop(set_as_default=True)
            server = dbus.bus.BusConnection(address)
            assert server.request_name(NAME, dbus.bus.NAME_FLAG_DO_NOT_QUEUE) == dbus.bus.REQUEST_NAME_REPLY_PRIMARY_OWNER
            player = SlowPlayer(server)
            loop = GLib.MainLoop()
            worker = Thread(target=loop.run, daemon=True)
            worker.start()
            try:
                exercise(directory, address, player)
            finally:
                loop.quit()
                worker.join(timeout=3)
                server.close()
