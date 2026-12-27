"""Bounded live test of the running Shell Lab notification daemon."""
import statistics
import subprocess
import sys
import time
from collections import Counter
from pathlib import Path

import dbus
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib

NAME = "org.freedesktop.Notifications"
PATH = "/org/freedesktop/Notifications"
PID = int(sys.argv[1])
NAMESPACE = sys.argv[2] if len(sys.argv) > 2 else "hyprshell-notifications"
DBusGMainLoop(set_as_default=True)
bus = dbus.SessionBus()
owner = bus.get_name_owner(NAME)
manager = dbus.Interface(bus.get_object("org.freedesktop.DBus", "/org/freedesktop/DBus", introspect=False), "org.freedesktop.DBus")
assert manager.GetConnectionUnixProcessID(owner) == PID, "Unexpected notification service owner"
assert b"--app\x00notification-daemon" in Path(f"/proc/{PID}/cmdline").read_bytes(), "Not the Rust notification daemon"
client = dbus.Interface(bus.get_object(owner, PATH, introspect=False), NAME)
context = GLib.MainContext.default()
closed = Counter()
latencies = []
ids = set()
current = None


def signal_closed(id_, reason):
    closed[int(id_), int(reason)] += 1


bus.add_signal_receiver(signal_closed, signal_name="NotificationClosed", dbus_interface=NAME, path=PATH, bus_name=owner)


def drain():
    while context.pending():
        context.iteration(False)


def await_closed(expected, seconds=3):
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        drain()
        if all(closed[key] >= count for key, count in expected.items()):
            assert all(closed[key] == count for key, count in expected.items()), "Duplicate close signals"
            return
        time.sleep(.005)  # Test synchronization only, independent of daemon scheduling.
    missing = expected - closed
    raise AssertionError(f"Missing close signals: {list(missing.items())[:10]}")


def memory(label):
    stats = {}
    for line in Path(f"/proc/{PID}/smaps_rollup").read_text().splitlines():
        parts = line.split()
        if len(parts) == 3 and parts[2] == "kB":
            stats[parts[0].rstrip(":")] = int(parts[1])
    stat = Path(f"/proc/{PID}/stat").read_text().rsplit(")", 1)[1].split()
    ticks = int(stat[11]) + int(stat[12])
    values = (stats["Rss"] / 1024, stats["Pss"] / 1024,
              (stats["Private_Clean"] + stats["Private_Dirty"]) / 1024, stats["Swap"] / 1024, ticks)
    print(f"MEM {label}: RSS={values[0]:.2f} MiB PSS={values[1]:.2f} MiB PRIVATE={values[2]:.2f} MiB SWAP={values[3]:.2f} MiB CPU_TICKS={ticks}", flush=True)
    return values


def idle_sample(label, seconds=2):
    before = memory(label + " start")
    time.sleep(seconds)
    after = memory(label + " end")
    print(f"IDLE {label}: {seconds}s CPU tick delta={after[4] - before[4]}", flush=True)
    return after


def layers():
    entries = subprocess.check_output(["hyprctl", "layers"], text=True, timeout=2)
    return [line.strip() for line in entries.splitlines()
            if f"namespace: {NAMESPACE}," in line and f"pid: {PID}" in line]


def expect_layers(count):
    # A cold first frame can take longer than a burst of D-Bus requests.
    start = time.monotonic()
    while True:
        observed = layers()
        elapsed = time.monotonic() - start
        if len(observed) == count:
            print(f"Layers={count} after {elapsed:.3f}s", flush=True)
            return observed
        if len(observed) > 1 or elapsed >= 2:
            raise AssertionError(f"Expected {count} layers after {elapsed:.3f}s, got {observed}")
        time.sleep(.025)


def pixel_hint(index, alpha=True):
    width = height = 128
    channels = 4 if alpha else 3
    pixel = [index % 256, (index * 13) % 256, (index * 29) % 256]
    if alpha:
        pixel.append(180)
    return dbus.Struct((width, height, width * channels, alpha, 8, channels,
                        dbus.ByteArray(bytes(pixel) * width * height)), signature="iiibiiay")


def notify(label, replace=0, timeout=0, hints=None, actions=()):
    global current
    start = time.perf_counter()
    id_ = int(client.Notify("Shell Lab stress test", dbus.UInt32(replace), "", label,
                            "Automated stress check • Unicode Café 月 🎵",
                            dbus.Array(actions, signature="s"), dbus.Dictionary(hints or {}, signature="sv"),
                            dbus.Int32(timeout), timeout=3))
    latencies.append((time.perf_counter() - start) * 1000)
    assert id_ > 0
    if replace:
        assert id_ == replace, (replace, id_)
    else:
        assert id_ not in ids, f"Reused ID {id_}"
        ids.add(id_)
    current = id_
    return id_


def close(id_, reason=3):
    global current
    if reason == 3:
        client.CloseNotification(dbus.UInt32(id_), timeout=3)
    await_closed(Counter({(id_, reason): 1}))
    if current == id_:
        current = None


print("Owner", owner, "PID", PID, "capabilities", list(client.GetCapabilities()), flush=True)
assert not layers(), "A notification is already displayed; wait until it clears"
initial = idle_sample("before")
expected = Counter()
try:
    for round_ in range(1, 4):
        print(f"ROUND {round_}: 200 independent notifications", flush=True)
        previous = None
        for index in range(200):
            id_ = notify(f"Burst {round_} • {index + 1}/200")
            if previous is not None:
                expected[previous, 4] += 1
            previous = id_
        await_closed(expected)
        observed = expect_layers(1)
        print("Single live overlay:", observed[0], flush=True)
        close(previous)
        expected[previous, 3] += 1

        print(f"ROUND {round_}: 150 same-ID replacements with images and variable action rows", flush=True)
        id_ = notify(f"Replacement {round_} • initial", timeout=300)
        for index in range(150):
            hints = {"image-data": pixel_hint(index, alpha=index % 2 == 0)}
            if index % 15 == 0:
                # Deliberately malformed dimensions/stride; daemon must ignore the hint.
                hints = {"image-data": dbus.Struct((128, 128, 1, True, 8, 4, dbus.ByteArray(b"bad")), signature="iiibiiay")}
            actions = ("default", "Open", "reply", "Reply") if index % 3 == 0 else ()
            notify(f"Replacement {round_} • {index + 1}/150", replace=id_, hints=hints, actions=actions)
            # Mixed real rendering and burst rates instead of coalescing everything into one frame.
            if index % 2 == 0:
                time.sleep(.004)
            drain()
        time.sleep(.35)
        drain()
        assert not any(key[0] == id_ for key in closed), "Old deadline or replacement closed live ID"
        observed = layers()
        assert len(observed) == 1, observed
        print("Replacement preserved single overlay:", observed[0], flush=True)
        close(id_)
        expected[id_, 3] += 1
        expect_layers(0)
        memory(f"round {round_} complete")

    print("EXPIRY: 30 individually expiring notifications", flush=True)
    for index in range(30):
        id_ = notify(f"Expiry {index + 1}/30", timeout=45)
        close(id_, 1)
        expected[id_, 1] += 1
    expect_layers(0)
    drain()
    for id_ in [*list(ids)[:4], 0]:
        try:
            client.CloseNotification(dbus.UInt32(id_), timeout=2)
            raise AssertionError("Unknown/already-closed notification unexpectedly succeeded")
        except dbus.DBusException as error:
            assert error.get_dbus_name() == NAME + ".Error.InvalidNotification", error
    drain()
    assert Counter({key: count for key, count in closed.items() if key[0] in ids}) == expected
    assert bus.get_name_owner(NAME) == owner
    print(f"PASS {len(latencies)} Notify requests; {len(ids)} unique notification IDs; {sum(expected.values())} exact close signals", flush=True)
    ordered = sorted(latencies)
    print(f"CALLS median={statistics.median(ordered):.3f} ms p95={ordered[int(len(ordered)*.95)]:.3f} ms max={max(ordered):.3f} ms", flush=True)
    final = idle_sample("after", seconds=5)
    print(f"PSS increase={final[1]-initial[1]:.2f} MiB; private increase={final[2]-initial[2]:.2f} MiB", flush=True)
finally:
    if current is not None and current in ids:
        try:
            client.CloseNotification(dbus.UInt32(current), timeout=2)
        except dbus.DBusException:
            pass
