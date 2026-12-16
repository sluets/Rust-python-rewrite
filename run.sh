#!/bin/sh
set -eu
cd "$(dirname "$0")"
export CARGO_TARGET_DIR="$PWD/target"
[ -x target/release/shell-lab ] || ./build.sh
exec ./target/release/shell-lab "$@"
