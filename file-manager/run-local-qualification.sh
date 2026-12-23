#!/usr/bin/env bash
# Run the registered local copy fixtures and audit their journals.
set -euo pipefail
cd "$(dirname "$0")/.."
repeat=${1:-1}
if [[ $# -gt 1 || ! $repeat =~ ^[1-9][0-9]{0,2}$ ]]; then
    echo "Usage: $0 [repetitions (1-999)]" >&2
    exit 2
fi
mkdir -p target/file-manager-tests
batch=$(mktemp -d "$PWD/target/file-manager-tests/batch-XXXXXXXX")
printf 'Batch evidence: %s\n' "$batch"
file-manager/build-backend.sh 2>&1 | tee "$batch/build.log"
for ((index=1; index<=repeat; index++)); do
    printf '\nLocal qualification %d/%d\n' "$index" "$repeat"
    transcript="$batch/quick-$index.log"
    python3 -B file-manager/run-validation.py quick 2>&1 | tee "$transcript"
    run=$(python3 -B - "$transcript" <<'PY'
from pathlib import Path
import sys
lines = Path(sys.argv[1]).read_text().splitlines()
runs = [line.removeprefix('Run logs: ') for line in lines if line.startswith('Run logs: ')]
if len(runs) != 1:
    raise SystemExit('Expected one quick run directory')
print(runs[0])
PY
)
    python3 -B file-manager/run-validation.py audit-history --run "$run" 2>&1 | tee "$batch/audit-$index.log"
done
printf 'All %d local qualification batches passed. Evidence: %s\n' "$repeat" "$batch"
