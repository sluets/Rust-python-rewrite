#!/usr/bin/env bash
# Restart the selected Rust shell service(s) in this Hyprland session.
set -euo pipefail
cd "$(dirname "$0")"
repo=$(pwd -P)
binary="$repo/target/release/shell-lab"
startup="$repo/start-rust-shell.sh"

stop_only=false
if [[ ${1:-} == --stop ]]; then
    stop_only=true
    shift
fi
case "${1:-all}" in
    all|host|live-shell) modes=(live-shell) ;;
    separate) modes=(live-bar notification-daemon) ;;
    bar|live-bar) modes=(live-bar) ;;
    notifications|notification-daemon) modes=(notification-daemon) ;;
    -h|--help)
        printf 'Usage: %s [--stop] [all|host|separate|bar|notifications]\n' "$0"
        exit 0 ;;
    *) printf 'Usage: %s [--stop] [all|host|separate|bar|notifications]\n' "$0" >&2; exit 2 ;;
esac
if (( $# > 1 )); then
    printf 'Usage: %s [--stop] [all|host|separate|bar|notifications]\n' "$0" >&2
    exit 2
fi

if [[ -z ${HYPRLAND_INSTANCE_SIGNATURE:-} ]]; then
    printf 'Run this command inside your Hyprland session.\n' >&2
    exit 1
fi
if [[ ! -x "$binary" || ! -x "$startup" ]]; then
    printf 'The release binary or startup helper is missing.\n' >&2
    exit 1
fi
if ! hyprctl version >/dev/null; then
    printf 'Could not reach the current Hyprland session.\n' >&2
    exit 1
fi

# Restrict process matches to this repository, mode, user and compositor session.
# An atomically rebuilt executable may still have a "(deleted)" /proc entry.
matching_pids() {
    local mode=$1 pid exe
    local -a args
    while IFS= read -r pid; do
        exe=$(readlink "/proc/$pid/exe" 2>/dev/null) || continue
        [[ "$exe" == "$binary" || "$exe" == "$binary (deleted)" ]] || continue
        args=()
        mapfile -d '' -t args < "/proc/$pid/cmdline" 2>/dev/null || continue
        [[ ${args[1]:-} == --app && ${args[2]:-} == "$mode" ]] || continue
        grep -zFxq "HYPRLAND_INSTANCE_SIGNATURE=$HYPRLAND_INSTANCE_SIGNATURE" "/proc/$pid/environ" 2>/dev/null || continue
        printf '%s\n' "$pid"
    done < <(pgrep -u "$UID" -x shell-lab || true)
}

if [[ ${1:-all} == bar || ${1:-all} == live-bar || ${1:-all} == notifications || ${1:-all} == notification-daemon ]]; then
    if [[ -n $(matching_pids live-shell) ]]; then
        modes=(live-shell)
    fi
fi
stop_modes=("${modes[@]}")
if (( ${#modes[@]} > 1 )) || [[ ${modes[0]} == live-shell ]]; then
    stop_modes=(live-shell live-bar notification-daemon)
fi
for mode in "${stop_modes[@]}"; do
    mapfile -t pids < <(matching_pids "$mode")
    if (( ${#pids[@]} )); then
        printf 'Stopping %s (%s)\n' "$mode" "${pids[*]}"
        kill -TERM "${pids[@]}" 2>/dev/null || true
    fi
    deadline=$((SECONDS + 10))
    while [[ -n $(matching_pids "$mode") ]]; do
        if (( SECONDS >= deadline )); then
            printf '%s did not exit within 10 seconds. Restart stopped.\n' "$mode" >&2
            exit 1
        fi
        sleep 0.1
    done
done

if $stop_only; then
    exit 0
fi

# Launch from the compositor so the services do not belong to the calling terminal.
printf -v launch '%q' "$startup"
for mode in "${modes[@]}"; do
    printf -v launch '%s %q' "$launch" "$mode"
done
lua=${launch//\\/\\\\}
lua=${lua//\"/\\\"}
hyprctl eval "hl.exec_cmd(\"$lua\")"
printf 'Restart requested for %s\n' "${modes[*]}"
