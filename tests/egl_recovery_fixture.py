"""Run the native mock GUI against EGL failures on its own Wayland surfaces."""
import os
import queue
import re
import shutil
import subprocess
import tempfile
import threading
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def isolated_config(directory):
    shutil.copytree(ROOT / "tests/defaults", directory / "config")
    (directory / "assets").symlink_to(ROOT / "assets", target_is_directory=True)
    bar = directory / "config" / "bar.toml"
    text = re.sub(r"(?m)^reserve_space\s*=\s*(true|false).*", "reserve_space = false", bar.read_text(), count=1)
    text = re.sub(r'(?m)^namespace\s*=.*\n?', "", text)
    bar.write_text('namespace = "hyprshell-egl-probe"\n' + text)
    playground = directory / "config" / "playground.toml"
    text = re.sub(r'(?m)^(app_id|window_title)\s*=.*\n?', "", playground.read_text())
    playground.write_text('app_id = "hyprshell.egl-probe"\nwindow_title = "EGL recovery probe"\n' + text)
    burst = directory / "config" / "burst.toml"
    burst.write_text(burst.read_text().replace('"hyprshell-burst"', '"hyprshell-egl-burst-probe"'))


def exercise(directory, shim, fault, code, *, demo=False, repeat=False,
             two_surfaces=False, expect_error=None, check=None):
    env = dict(os.environ, LD_PRELOAD=str(shim),
               SHELL_LAB_EGL_FAULT=fault, SHELL_LAB_EGL_CODE=code,
               SHELL_LAB_TRACE="1", MESA_SHADER_CACHE_DISABLE="true")
    if repeat:
        env["SHELL_LAB_EGL_REPEAT"] = "1"
    else:
        env.pop("SHELL_LAB_EGL_REPEAT", None)
    if two_surfaces:
        env["SHELL_LAB_EGL_TWO_SURFACES"] = "1"
    else:
        env.pop("SHELL_LAB_EGL_TWO_SURFACES", None)
    command = [str(ROOT / "target/release/shell-lab")]
    command += ["--demo"] if demo else ["--app", "playground"]
    if two_surfaces:
        command += ["--scenario", "animation"]
    print(f"Testing {fault} {code}, repeat={repeat}, demo={demo}", flush=True)
    with subprocess.Popen(command, cwd=directory, env=env, text=True,
                          stdout=subprocess.PIPE, stderr=subprocess.STDOUT) as process:
        messages = queue.Queue()
        lines = []

        def read_output():
            for line in process.stdout:
                messages.put(line)
            messages.put(None)

        reader = threading.Thread(target=read_output, daemon=True)
        reader.start()
        deadline = time.monotonic() + 12
        try:
            while True:
                remaining = deadline - time.monotonic()
                assert remaining > 0, f"Timed out: {fault} {code}"
                line = messages.get(timeout=remaining)
                if line is None:
                    result = process.wait(timeout=2)
                    assert expect_error is not None, f"Unexpected exit {result}"
                    assert result == 1, result
                    assert expect_error in "".join(lines), lines
                    assert not any("panicked at" in item for item in lines), lines
                    if check is not None:
                        assert check(lines), lines
                    break
                print(line, end="", flush=True)
                lines.append(line)
                if expect_error is None and check(lines):
                    # Let the compositor process subsequent requests and callbacks.
                    time.sleep(0.3)
                    assert process.poll() is None
                    break
        finally:
            if process.poll() is None:
                process.terminate()
                try:
                    process.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait()
            reader.join(timeout=1)


def frames(lines):
    return {int(match[1]) for line in lines if (match := re.search(r"^frame .* id=(\d+) total=", line))}


def single_surface_recovered(lines):
    return any("EGL surface recovered:" in line for line in lines) and bool(frames(lines))


def demo_surface_recovered(lines):
    if not single_surface_recovered(lines) or len(frames(lines)) < 2:
        return False
    recovered = next(index for index, line in enumerate(lines) if "EGL surface recovered:" in line)
    failed = re.search(r"id=(\d+)", lines[recovered])
    return (bool(frames(lines[:recovered]) - {int(failed[1])})
            and sum(" / OpenGL ES " in line for line in lines) == 1)


def context_rebuilt(lines):
    rebuilt = next((index for index, line in enumerate(lines) if "EGL shared context rebuilt" in line), None)
    if rebuilt is None:
        return False
    lost = next(index for index, line in enumerate(lines) if "EGL shared context recovery:" in line)
    original = {int(match[1]) for line in lines[:lost]
                if (match := re.search(r"^begin .* id=(\d+)", line))}
    return (len(frames(lines[:lost])) >= 2 and original.issubset(frames(lines[rebuilt:]))
            and sum("fixture: destroyed native window" in line for line in lines[lost:rebuilt]) >= len(original)
            and sum(" / OpenGL ES " in line for line in lines) == 2)


def main():
    work = ROOT / "target" / "egl-recovery"
    work.mkdir(exist_ok=True)
    shim = work / "fault.so"
    subprocess.run(["cc", "-Wall", "-Wextra", "-Werror", "-shared", "-fPIC",
                    str(Path(__file__).with_name("egl_fault.c")), "-ldl", "-o", str(shim)], check=True)
    with tempfile.TemporaryDirectory(dir=work) as directory:
        directory = Path(directory)
        isolated_config(directory)
        exercise(directory, shim, "initialize", "0x3001", expect_error="initialize display failed")
        exercise(directory, shim, "context", "0x3003", expect_error="create context failed",
                 check=lambda lines: any("fixture: terminated display (1)" in line for line in lines))
        exercise(directory, shim, "program", "0", expect_error="Create GL program")
        exercise(directory, shim, "surface", "0x300b",
                 check=lambda lines: single_surface_recovered(lines) and any("fixture: destroyed native window" in line for line in lines))
        exercise(directory, shim, "current", "0x300d", check=single_surface_recovered)
        exercise(directory, shim, "swap", "0x300d", demo=True, check=demo_surface_recovered)
        exercise(directory, shim, "swap", "0x300e", demo=True, two_surfaces=True, check=context_rebuilt)
        exercise(directory, shim, "swap", "0x300d", repeat=True, expect_error="swap failed (EGL 0x300d)",
                 check=lambda lines: sum("fixture: injected swap" in line for line in lines) == 3)
        exercise(directory, shim, "swap", "0x300e", repeat=True, expect_error="swap failed (EGL 0x300e)",
                 check=lambda lines: sum("fixture: injected swap" in line for line in lines) == 2)
    print("EGL recovery fixture passed all nine scenarios", flush=True)


if __name__ == "__main__":
    main()
