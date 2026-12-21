#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
mkdir -p target/local-cargo target/local-tmp target/file-manager-build
export CARGO_HOME="$PWD/target/local-cargo"
export TMPDIR="$PWD/target/local-tmp"
export CARGO_TARGET_DIR="$PWD/target/file-manager-build"
case "${1:-}" in
    --fetch) cargo fetch --locked --manifest-path file-manager/backend/Cargo.toml ;;
    "") ;;
    *) echo "Usage: $0 [--fetch]" >&2; exit 2 ;;
esac
cargo build --offline --locked --release --manifest-path file-manager/backend/Cargo.toml
cc -Wall -Wextra -Werror -shared -fPIC file-manager/fault-inject.c -ldl -o target/file-manager-build/fault-inject.so
