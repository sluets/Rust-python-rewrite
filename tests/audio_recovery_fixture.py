"""Exercise the release bar against a private PipeWire server with two null sinks."""
import json
import re
import subprocess
import sys
import tempfile
from contextlib import ExitStack, contextmanager
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from bar_recovery_fixture import COMMAND, ROOT, process, setup, snapshot, wait_for


@contextmanager
def sound_server(directory, env, default):
    runtime = directory / "runtime"
    with ExitStack() as stack:
        core = stack.enter_context(process(["pipewire", "-c", "pipewire.conf"], directory, env))
        wait_for((runtime / "pipewire-0").is_socket, "PipeWire socket", core)
        pulse = stack.enter_context(process(["pipewire-pulse", "-c", "pipewire-pulse.conf"],
                                            directory, env))
        wait_for((runtime / "pulse/native").is_socket, "Pulse socket", core, pulse)

        def run(*args):
            return subprocess.check_output(args, cwd=directory, env=env, timeout=3, text=True)

        sinks = json.loads(run("pactl", "-f", "json", "list", "sinks"))
        assert {s["name"] for s in sinks} == {"fixture_a", "fixture_b"}
        run("pw-metadata", "-n", "default", "0", "default.audio.sink",
            json.dumps({"name": default}), "Spa:String:JSON")
        wait_for(lambda: run("pactl", "get-default-sink").strip() == default,
                 "Default sink", core, pulse)
        print(f"Private PipeWire {core.pid}, Pulse {pulse.pid}, default {default}", flush=True)
        yield run


def exercise(directory):
    namespace = "hyprshell-audio-" + directory.name
    env = setup(directory, namespace, "unix:path=" + str(directory / "no-session-bus"))
    runtime = directory / "runtime"
    env.update(PIPEWIRE_RUNTIME_DIR=str(runtime), PIPEWIRE_CONFIG_DIR=str(ROOT / "tests/pipewire"),
               PIPEWIRE_REMOTE="pipewire-0", PULSE_RUNTIME_PATH=str(runtime / "pulse"),
               PULSE_SERVER="unix:" + str(runtime / "pulse/native"),
               PULSE_COOKIE=str(directory / "cookie"), PIPEWIRE_LOG_LEVEL="1")
    outputs, resident = snapshot(namespace)
    assert outputs
    expected = dict(resident)
    expected.update({(name, namespace): 1 for name in outputs})
    trace = directory / "bar.log"
    with trace.open("w") as log, process(COMMAND, directory, env, stdout=log,
                                       stderr=subprocess.STDOUT) as bar:
        def wait_audio(connected, start, *, redraw=True):
            marker = ("Live audio refreshed: connected=true outputs=2" if connected
                      else "Live audio refreshed: connected=false outputs=0")

            def ready():
                lines = trace.read_text()[start:]
                if marker not in lines:
                    return False
                frames = set(re.findall(r"^frame bar id=(\d+)", lines.split(marker, 1)[1], re.M))
                return not redraw or len(frames) == len(outputs)

            wait_for(ready, marker, bar)
            assert snapshot(namespace) == (outputs, expected)
            print(f"Bar {bar.pid} {marker}, redraw required={redraw}", flush=True)

        try:
            with sound_server(directory, env, "fixture_a") as run:
                wait_audio(True, 0, redraw=False)
                start = len(trace.read_text())
                run("pactl", "set-sink-volume", "fixture_a", "25%")
                wait_audio(True, start)
                start = len(trace.read_text())
            wait_audio(False, start)
            start = len(trace.read_text())
            with sound_server(directory, env, "fixture_b") as run:
                # The disconnected fallback and a full-volume sink share the high icon.
                wait_audio(True, start, redraw=False)
                start = len(trace.read_text())
                run("pactl", "set-sink-mute", "fixture_b", "1")
                wait_audio(True, start)
                assert run("pactl", "get-sink-mute", "fixture_b").strip() == "Mute: yes"
                assert bar.poll() is None
        except Exception:
            print(trace.read_text()[-1200:], flush=True)
            raise
    wait_for(lambda: snapshot(namespace) == (outputs, resident), "Test layer cleanup")
    print("Private servers stopped and original reservations verified", flush=True)


if __name__ == "__main__":
    if sys.argv[1:] != ["--live"]:
        raise SystemExit("Use --live for the visible, isolated audio recovery test")
    with tempfile.TemporaryDirectory(dir=ROOT / "target") as tmp:
        exercise(Path(tmp))
