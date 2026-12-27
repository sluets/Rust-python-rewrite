#!/usr/bin/env bash
# Start only missing Rust shell processes; safe to run again after a reload.
set -eu

repo=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
if [[ ${1:-} == --help || ${1:-} == -h ]]; then
    printf 'Usage: %s [live-shell | live-bar [notification-daemon] | notification-daemon]\n' "$0"
    exit 0
fi
if [[ -z ${HYPRLAND_INSTANCE_SIGNATURE:-} ]]; then
    printf 'Run this command inside your Hyprland session.\n' >&2
    exit 1
fi
if (( $# )); then modes=("$@"); else modes=(live-shell); fi
for mode in "${modes[@]}"; do
    case "$mode" in live-shell|live-bar|notification-daemon) ;; *) printf "Unknown shell mode: %s\n" "$mode" >&2; exit 2 ;; esac
    if [[ $mode == live-shell && ${#modes[@]} -gt 1 ]]; then
        printf 'Start live-shell alone. It owns both services.\n' >&2
        exit 2
    fi
done
cd "$repo"
binary="$repo/target/release/shell-lab"
if [[ ! -x "$binary" ]]; then
    printf 'Rust shell binary missing: %s\n' "$binary" >&2
    exit 1
fi
mkdir -p "$repo/target/runtime-cache" "$repo/target/local-tmp"
export XDG_CACHE_HOME="$repo/target/runtime-cache"
export TMPDIR="$repo/target/local-tmp"

running_mode() {
    local mode=$1 pid
    local -a args
    while IFS= read -r pid; do
        [[ -r "/proc/$pid/cmdline" ]] || continue
        args=()
        mapfile -d '' -t args < "/proc/$pid/cmdline" || continue
        if [[ ${args[1]:-} == --app && ${args[2]:-} == "$mode" ]]; then
            # A separate Wayland session must not suppress this session's shell.
            if grep -zFxq "HYPRLAND_INSTANCE_SIGNATURE=${HYPRLAND_INSTANCE_SIGNATURE:-}" "/proc/$pid/environ" 2>/dev/null; then
                return 0
            fi
        fi
    done < <(pgrep -u "$UID" -x shell-lab || true)
    return 1
}

if running_mode live-shell; then
    exit 0
fi
if [[ ${modes[0]} == live-shell ]] && { running_mode live-bar || running_mode notification-daemon; }; then
    printf 'Separate services active. Use restart.sh host to switch.\n' >&2
    exit 1
fi
for mode in "${modes[@]}"; do
    if ! running_mode "$mode"; then
        "$binary" --app "$mode" >>"$repo/target/$mode.log" 2>&1 </dev/null &
    fi
done
