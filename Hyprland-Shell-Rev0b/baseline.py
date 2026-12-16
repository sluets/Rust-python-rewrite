"""Read-only local dependency check and optional aggregate Linux process sample."""
import argparse, os, shutil, time
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("pids", nargs="*", type=int)
pids = sorted(set(parser.parse_args().pids))
for name in "hyprctl kitty nmtui blueman-manager pavucontrol awww hyprshutdown systemctl cargo pkg-config".split():
    print(name, shutil.which(name) or "missing")
for name in ["hyprbar-building/bar-style.css", "hyprbar-building/notif-style.css",
             *[folder + "/style.css" for folder in ("hyprlauncher","wallpick","hyprclock","hyprpower")],
             *["hyprpower/" + icon + "-black.svg" for icon in ("shutdown","restart","restarthyprland")]]:
    path = Path.home()/".config"/name
    print(name, "found" if path.is_file() else "missing")
for folder in ("Pictures/Wallpapers","Pictures/Wallpapers/Thumbs"):
    print(folder, "found" if (Path.home()/folder).is_dir() else "missing")

def sample():
    identities, ticks, pss, private = [], 0, 0, 0
    for pid in pids:
        root = Path("/proc")/str(pid)
        fields = (root/"stat").read_text().rsplit(")",1)[1].split()
        identities.append(fields[19])
        ticks += int(fields[11])+int(fields[12])
        for line in (root/"smaps_rollup").read_text().splitlines():
            if line.startswith("Pss:"):
                pss += int(line.split()[1])
            if line.startswith(("Private_Clean:", "Private_Dirty:")):
                private += int(line.split()[1])
    return identities, ticks, pss, private

if pids:
    try:
        before, ticks, _, _ = sample()
        start = time.monotonic()
        time.sleep(5)
        after, end, pss, private = sample()
    except OSError as error:
        raise SystemExit(f"Incomplete sample: {error}")
    if before != after:
        raise SystemExit("PID reused, discard sample")
    cpu = 100*(end-ticks)/os.sysconf("SC_CLK_TCK")/(time.monotonic()-start)
    print(f"{pids} PSS {pss/1024:.2f} MiB, private clean+dirty {private/1024:.2f} MiB, CPU {cpu:.2f}% of one core")
