#!/bin/sh
set -eu
cd "$(dirname "$0")"
export CARGO_TARGET_DIR="$PWD/target"
cargo fmt --all -- --check
cargo check --locked --all-targets
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --release
./build.sh
./run.sh --check-config
if [ "${1:-}" = "--offscreen" ]; then
    EGL_PLATFORM=surfaceless cargo test --locked --release -- --ignored --nocapture
fi
