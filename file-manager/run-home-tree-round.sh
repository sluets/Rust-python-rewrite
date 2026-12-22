#!/usr/bin/env bash
# Run the authorized next round only after the previous retained run has passed read-back.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $# != 4 ]]; then
    echo 'Usage: run-home-tree-round.sh PREVIOUS_RUN_ID MOUNT UUID SERIAL' >&2
    exit 2
fi
previous_id=$1
test_mount=$2
test_uuid=$3
test_serial=$4
[[ $previous_id =~ ^[0-9]{8}-[0-9]{6}-[a-f0-9]{8}$ ]]
previous="target/file-manager-tests/run-$previous_id"
[[ -d $previous && -x target/file-manager-tree-build/release/file-manager-copy ]]
transition="target/file-manager-tests/transition-$previous_id-$(date +%Y%m%d-%H%M%S)"
mkdir "$transition"
check_mount() {
    [[ $(findmnt -n -o TARGET --target "$test_mount") == "$test_mount" ]]
    [[ $(findmnt -n -o UUID --target "$test_mount") == "$test_uuid" ]]
    test_device=$(findmnt -n -o SOURCE --target "$test_mount")
    [[ $(lsblk -dn -o SERIAL "$test_device" | xargs) == "$test_serial" ]]
}
health_snapshot() {
    local label=$1 drive_object controller
    check_mount
    controller=${test_device##*/}
    controller=${controller%n*}
    drive_object=$(udisksctl info -b "$test_device" | sed -n "s/^[[:space:]]*Drive:[[:space:]]*'\(.*\)'$/\1/p")
    {
        date -Is
        lsblk -dn -o NAME,MODEL,SERIAL,UUID "$test_device"
        udisksctl info -p "${drive_object#/org/freedesktop/UDisks2/}" || true
        busctl --json=short call org.freedesktop.UDisks2 "$drive_object" org.freedesktop.UDisks2.NVMe.Controller SmartGetAttributes 'a{sv}' 0 || true
        if [[ -r /sys/fs/ext4/${test_device##*/}/errors_count ]]; then
            printf 'ext4 errors_count: '
            cat "/sys/fs/ext4/${test_device##*/}/errors_count"
        fi
        journalctl -k -b --no-pager -g "${test_device##*/}|nvme ${controller}" || true
    } > "$transition/health-$label.txt" 2>&1
    printf 'Health snapshot: %s/health-%s.txt\n' "$transition" "$label"
}
check_mount
printf 'Waiting for the previous copy-v1 run %s to finish.\n' "$previous_id"
deadline=$((SECONDS + 7200))
while [[ ! -f $previous/summary.json ]]; do
    if (( SECONDS >= deadline )); then
        echo "Previous run summary did not arrive within two hours; review required." >&2
        exit 1
    fi
    sleep 10
done
# A durable summary is created exclusively and may briefly be visible while being written.
python3 -B - "$previous/summary.json" <<'PY'
import json, sys, time
from pathlib import Path
path = Path(sys.argv[1])
for _ in range(20):
    try:
        summary = json.loads(path.read_text())
        break
    except json.JSONDecodeError:
        time.sleep(0.25)
else:
    raise SystemExit("Previous summary is incomplete")
print(json.dumps(summary, indent=2), flush=True)
if summary["outcome"] != "PASS" or summary["stop_reason"] != "duration reached" or summary["attempted"] != summary["completed"]:
    raise SystemExit("Previous endurance round did not complete its requested duration; review required")
PY
health_snapshot copy-v1-complete
printf 'Cleanly unmounting and remounting %s (%s).\n' "$test_device" "$test_uuid"
udisksctl unmount -b "$test_device"
udisksctl mount -b "$test_device"
check_mount
if ! python3 -B file-manager/run-validation.py readback --run "$previous"; then
    health_snapshot copy-v1-readback-failed
    exit 1
fi
health_snapshot after-copy-v1-readback
printf 'Qualifying the tree-copy engine on the designated volume.\n'
if ! python3 -B file-manager/run-tree-validation.py quick --drive "$test_mount" --uuid "$test_uuid" --allow-drive-writes; then
    health_snapshot tree-quick-failed
    exit 1
fi
health_snapshot before-bulk
printf 'Starting three seeded bulk workloads (1,000 / 10,000 / 50,000 / 100,000 files each).\n'
if python3 -B file-manager/run-tree-validation.py bulk --drive "$test_mount" --uuid "$test_uuid" --allow-drive-writes; then
    health_snapshot bulk-complete
else
    status=$?
    health_snapshot bulk-failed
    exit "$status"
fi
printf 'Bulk workload finished. Preserve all retained fixtures for the next clean-remount read-back.\n'
