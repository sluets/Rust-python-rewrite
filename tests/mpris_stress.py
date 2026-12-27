"""Private MPRIS bursts and slow-player check on a non-reserving Hyprland bar."""
import argparse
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


def exercise(directory, address, player, bursts):
    namespace = "hyprshell-mpris-" + directory.name
    env = setup(directory, namespace, address)
    outputs, resident = snapshot(namespace)
    assert outputs
    expected = dict(resident)
    expected.update({(name, namespace): 1 for name in outputs})
    trace = directory / "bar.log"
    with trace.open("w") as log, process(COMMAND, directory, env, stdout=log,
                                       stderr=subprocess.STDOUT) as bar:
        def read_since(offset):
            with trace.open() as data:
                data.seek(offset)
                return data.read()

        def wait_trace(marker, offset, frames=False):
            def ready():
                lines = read_since(offset)
                if marker not in lines:
                    return False
                if not frames:
                    return True
                ids = re.findall(r"^frame bar id=(\d+)", lines.split(marker, 1)[1], re.M)
                return len(set(ids)) == len(outputs)
            try:
                wait_for(ready, marker, bar)
            except TimeoutError:
                print("Expected outputs", outputs, "current layers", snapshot(namespace), flush=True)
                print("Player reads", player.get_all_calls, player.get_position_calls, flush=True)
                events = [line for line in read_since(offset).splitlines()
                          if line.startswith(("Live media refreshed:", "frame bar", "begin bar"))]
                print("Recent events", events[-12:], flush=True)
                raise
            assert snapshot(namespace) == (outputs, expected)

        def sample():
            proc = Path(f"/proc/{bar.pid}")
            stats = (proc / "status").read_text() + (proc / "smaps_rollup").read_text()
            result = {name: int(re.search(rf"^{name}:\s+(\d+)", stats, re.M)[1])
                      for name in ("VmRSS", "VmHWM", "Pss", "Threads")}
            result["fds"] = len(list((proc / "fd").iterdir()))
            return result

        paused = "Live media refreshed: player=true, playing=false"
        playing = "Live media refreshed: player=true, playing=true"
        try:
            wait_trace(paused, 0, frames=True)
            print("Before bursts (memory in KiB)", sample(), flush=True)
            for number in range(1, bursts + 1):
                offset = trace.stat().st_size
                begin = time.monotonic()
                for index in range(5000):
                    player.Seeked(dbus.Int64(index * 1000))
                    if index % 5 == 0:
                        player.publish("Metadata")
                player.status = "Playing" if number % 2 else "Paused"
                player.publish("PlaybackStatus")
                wait_trace(playing if number % 2 else paused, offset, frames=True)
                elapsed = time.monotonic() - begin
                updates = read_since(offset).count("Live media refreshed:")
                print(f"Bar {bar.pid}, burst {number}/{bursts}, 5000 seeks and 1000 metadata signals, "
                      f"final {player.status} state in {elapsed:.3f}s, {updates} GUI updates",
                      sample(), flush=True)
                assert player.get_all_calls == 1 and player.get_position_calls == number + 1
                if number < bursts:
                    time.sleep(max(0, begin + 5 - time.monotonic()))
            offset = trace.stat().st_size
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
            offset = trace.stat().st_size
            player.status = "Playing"
            player.publish("PlaybackStatus")
            wait_trace(playing, offset, frames=True)
            time.sleep(1.1)
            assert player.get_all_calls == 1 and player.get_position_calls == bursts + 3
            print(f"Recovered with one GetAll and {player.get_position_calls} Position reads, "
                  "including 1.1s idle", flush=True)
        except Exception:
            print(trace.read_text()[-1200:], flush=True)
            raise
    wait_for(lambda: snapshot(namespace) == (outputs, resident), "Test bar cleanup")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--live", action="store_true", required=True)
    parser.add_argument("--bursts", type=int, default=1, help="Odd count from 1 to 359, five seconds apart")
    args = parser.parse_args()
    if args.bursts not in range(1, 360, 2):
        parser.error("Use an odd burst count from 1 to 359 so the last burst ends playing")
    if os.environ.get("SHELL_LAB_FIXTURE_SPOTIFY") == "1":
        parser.error("Use the default private player")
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
                exercise(directory, address, player, args.bursts)
            finally:
                loop.quit()
                worker.join(timeout=3)
                server.close()
