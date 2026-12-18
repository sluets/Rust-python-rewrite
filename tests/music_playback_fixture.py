"""Exercise the native music player and bar on an isolated D-Bus bus.
The generated audio tracks contain silence, including the embedded-art MP3.
"""
import os
import json
import shutil
import select
import signal
import sqlite3
import time
import subprocess
import sys
import tempfile
from pathlib import Path
from threading import Thread

import dbus
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib

sys.path.insert(0, str(Path(__file__).resolve().parent))
from mpris_fixture import Player, PATH

ROOT = Path(__file__).resolve().parent.parent
SPOTIFY = "org.mpris.MediaPlayer2.spotify"

def live_window(folder, env, connection):
    def clients():
        return json.loads(subprocess.check_output(["hyprctl", "-j", "clients"], text=True))

    if any(window.get("class") == "hyprshell.music" for window in clients()):
        print("Existing music window is open; skip live-window fixture.", flush=True)
        return
    working = folder / "live"
    working.mkdir()
    shutil.copytree(ROOT / "config", working / "config")
    (working / "assets").symlink_to(ROOT / "assets", target_is_directory=True)
    # Seed the isolated player's existing playlist schema, leaving metadata
    # indexing to the normal library import path.
    key = 0xcbf29ce484222325
    for byte in os.fsencode(folder.resolve()):
        key = ((key ^ byte) * 0x100000001b3) & ((1 << 64) - 1)
    database = working / f".local-archive/music/library-{key:016x}.sqlite3"
    database.parent.mkdir(parents=True)
    with sqlite3.connect(database) as db:
        db.executescript("""
        CREATE TABLE music_lists(id INTEGER PRIMARY KEY, name TEXT NOT NULL);
        CREATE TABLE music_tracks(list_id INTEGER NOT NULL, position INTEGER NOT NULL, path TEXT NOT NULL, PRIMARY KEY(list_id, position));
        CREATE TABLE music_selection(path TEXT NOT NULL);
        CREATE TABLE music_playback(shuffle INTEGER NOT NULL, cursor INTEGER);
        INSERT INTO music_lists VALUES(0, 'Queue');
        INSERT INTO music_tracks VALUES(0, 0, 'first.mp3'),(0, 1, 'second.wav');
        INSERT INTO music_selection VALUES('first.mp3');
        INSERT INTO music_playback VALUES(0, 0);
        """)
    binary = ROOT / "target/release/shell-lab"
    command = [str(binary), "--app", "music", "--music-root", str(folder)]
    log = working / "player.log"
    with log.open("w") as output:
        process = subprocess.Popen(command, cwd=working, env=env, stdout=output, stderr=output)
        def until(check, label):
            deadline = time.monotonic() + 6
            while time.monotonic() < deadline:
                if process.poll() is not None:
                    raise RuntimeError(f"Player exited during {label}")
                try:
                    result = check()
                except dbus.exceptions.DBusException:
                    result = None
                if result:
                    return result
                time.sleep(.05)
            raise RuntimeError(f"Timed out: {label}")
        def window():
            return next((w for w in clients() if w.get("pid") == process.pid and w.get("mapped")), None)
        name = "org.mpris.MediaPlayer2.ShellLab"
        def proxy():
            return connection.get_object(name, PATH, introspect=False)
        def prop(key):
            return dbus.Interface(proxy(), dbus.PROPERTIES_IFACE).Get("org.mpris.MediaPlayer2.Player", key)
        def player(method):
            getattr(dbus.Interface(proxy(), "org.mpris.MediaPlayer2.Player"), method)()
        try:
            mapped = until(window, "initial music window")
            until(lambda: bool(prop("CanPlay")), "restored queue metadata")
            player("Play")
            until(lambda: prop("PlaybackStatus") == "Playing", "playing")
            result = subprocess.check_output(["hyprctl", "dispatch", f'hl.dsp.window.close({{ window = "address:{mapped["address"]}" }})'], text=True)
            assert result.strip() == "ok", result
            until(lambda: window() is None, "close music window")
            assert prop("PlaybackStatus") == "Playing"
            player("Pause")
            until(lambda: prop("PlaybackStatus") == "Paused", "pause while hidden")
            subprocess.run(command, cwd=working, env=env, check=True, timeout=3)
            until(window, "reopen resident window")
            assert prop("PlaybackStatus") == "Paused"
            print("Live music window closed, audio remained active, paused via MPRIS, and reopened the same process.", flush=True)
            dbus.Interface(proxy(), "org.mpris.MediaPlayer2").Quit()
            assert process.wait(timeout=5) == 0

            def music_stream():
                streams = json.loads(subprocess.check_output(
                    ["pactl", "-f", "json", "list", "sink-inputs"], text=True
                ))
                for stream in streams:
                    properties = stream["properties"]
                    if properties.get("application.name") != "Shell Lab Music":
                        continue
                    pid = int(properties["application.process.id"])
                    try:
                        status = Path(f"/proc/{pid}/status").read_text()
                    except FileNotFoundError:
                        continue
                    parent = next(line.split()[1] for line in status.splitlines()
                                  if line.startswith("PPid:"))
                    if int(parent) == process.pid:
                        return pid, stream["index"]

            for termination in (signal.SIGTERM, signal.SIGKILL):
                process = subprocess.Popen(command, cwd=working, env=env, stdout=output, stderr=output)
                until(window, "music window before termination")
                until(lambda: bool(prop("CanPlay")), "restored track before termination")
                player("Play")
                until(lambda: prop("PlaybackStatus") == "Playing", "playing before termination")
                pid, index = until(music_stream, "actual audio stream before termination")
                fd = os.pidfd_open(pid)
                try:
                    poll = select.poll()
                    poll.register(fd, select.POLLIN)
                    process.send_signal(termination)
                    assert process.wait(timeout=5) == -termination
                    assert poll.poll(2000), f"FFmpeg {pid} survived {termination.name}"
                    deadline = time.monotonic() + 3
                    while True:
                        streams = json.loads(subprocess.check_output(
                            ["pactl", "-f", "json", "list", "sink-inputs"], text=True
                        ))
                        if not any(stream["index"] == index for stream in streams):
                            break
                        assert time.monotonic() < deadline, f"Audio stream {index} survived termination"
                        time.sleep(.05)
                    print(f"FFmpeg {pid} and its PulseAudio stream exited after {termination.name}.", flush=True)
                finally:
                    os.close(fd)
        finally:
            if process.poll() is None:
                process.terminate()
                process.wait(timeout=3)
            print(log.read_text()[-2000:], flush=True)

with tempfile.TemporaryDirectory(dir=ROOT / "tests", prefix="music-playback-") as directory:
    folder = Path(directory)
    first = folder / "first.mp3"
    second = folder / "second.wav"
    subprocess.run([
        "ffmpeg", "-nostdin", "-v", "error", "-f", "lavfi", "-i",
        "anullsrc=r=44100:cl=stereo", "-i", str(ROOT / "assets/wallpapers/02.jpg"),
        "-map", "0:a", "-map", "1:v", "-t", "12", "-c:a", "libmp3lame",
        "-c:v", "mjpeg", "-disposition:v", "attached_pic", str(first)
    ], check=True)
    subprocess.run([
        "ffmpeg", "-nostdin", "-v", "error", "-f", "lavfi", "-i",
        "anullsrc=r=48000:cl=stereo", "-t", "4", str(second)
    ], check=True)
    config = folder / "bus.conf"
    config.write_text("""<busconfig><type>session</type><listen>unix:abstract=shell-lab-music-fixture</listen><auth>EXTERNAL</auth>
    <policy context="default"><allow send_destination="*"/><allow receive_sender="*"/>
    <allow own="org.mpris.MediaPlayer2.ShellLab"/><allow own="org.mpris.MediaPlayer2.spotify"/>
    <allow own="org.freedesktop.Notifications"/>
    </policy></busconfig>""")
    address = "unix:path=" + str(folder / "bus")
    with subprocess.Popen([
        "dbus-daemon", "--nofork", "--config-file=" + str(config),
        "--address=" + address, "--print-address=1"
    ], stdout=subprocess.PIPE) as daemon:
        try:
            assert daemon.stdout.readline().decode().split(",")[0].strip() == address
            DBusGMainLoop(set_as_default=True)
            connection = dbus.bus.BusConnection(address)
            assert connection.request_name(SPOTIFY, dbus.bus.NAME_FLAG_DO_NOT_QUEUE) == dbus.bus.REQUEST_NAME_REPLY_PRIMARY_OWNER
            player = Player(connection, PATH)
            player.status = "Stopped"
            player.custom_title = "Spotify track"
            loop = GLib.MainLoop()
            thread = Thread(target=loop.run, daemon=True)
            thread.start()
            env = dict(os.environ, DBUS_SESSION_BUS_ADDRESS=address,
                       SHELL_LAB_PRIVATE_MUSIC="1", SHELL_LAB_TEST_MUSIC_ROOT=str(folder))
            def spotify(status):
                player.status = status
                player.publish("PlaybackStatus")
                return False
            command = sys.argv[1:]
            run_live = bool(command and command[0] == "--live")
            if run_live:
                command = command[1:]
            with subprocess.Popen(command, cwd=ROOT, env=env, stdout=subprocess.PIPE,
                                  stderr=subprocess.STDOUT, text=True, bufsize=1) as process:
                for line in process.stdout:
                    print(line, end="", flush=True)
                    if "spotify ready" in line:
                        GLib.idle_add(spotify, "Playing")
                    if "spotify selected" in line:
                        GLib.idle_add(spotify, "Stopped")
                assert process.wait() == 0
            if run_live:
                live_window(folder, env, connection)
            loop.quit()
            thread.join(timeout=1)
            connection.close()
        finally:
            daemon.terminate()
            daemon.wait(timeout=3)
