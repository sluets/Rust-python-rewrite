#!/bin/sh
set -eu
cd "$(dirname "$0")"
export CARGO_TARGET_DIR="$PWD/target"
export CARGO_HOME="$PWD/target/local-cargo"
export TMPDIR="$PWD/target/local-tmp"
export XDG_CACHE_HOME="$PWD/target/test-cache"
mkdir -p "$CARGO_HOME" "$TMPDIR" "$XDG_CACHE_HOME"

cargo fmt --all -- --check
cargo check --locked --all-targets
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --release
./build.sh
./run.sh --check-config

for option in "$@"; do
    case "$option" in
        --offscreen)
            # Select only rendering tests. Other ignored tests need a private
            # player or an explicitly chosen live read-only test session.
            EGL_PLATFORM=surfaceless MESA_SHADER_CACHE_DISABLE=true cargo test --locked --release -- --ignored --exact render::tests::pixels --nocapture
            EGL_PLATFORM=surfaceless MESA_SHADER_CACHE_DISABLE=true cargo test --locked --release -- --ignored --exact render::tests::tray_icon_tint_preserves_alpha_contrast_and_texture --nocapture
            EGL_PLATFORM=surfaceless MESA_SHADER_CACHE_DISABLE=true cargo test --locked --release -- --ignored --exact render::tests::image_worker_failure_keeps_renderer_usable --nocapture
            EGL_PLATFORM=surfaceless MESA_SHADER_CACHE_DISABLE=true cargo test --locked --release -- --ignored --exact render::tests::wallpaper_preload_retains_more_than_the_normal_texture_limit --nocapture
            ;;
        --mpris)
            SHELL_LAB_FIXTURE_SPOTIFY=1 SHELL_LAB_EXPECT_POSITION_SET=1 timeout -k 1s 8s python3 -IB tests/mpris_fixture.py cargo test --locked --release -- --ignored --exact media::private_spotify_timeline_and_notice --nocapture
            SHELL_LAB_EXPECT_GETALL=1 SHELL_LAB_EXPECT_POSITION_GET=7 timeout -k 1s 8s python3 -IB tests/mpris_fixture.py cargo test --locked --release -- --ignored --exact media::private_player_round_trip --nocapture
            timeout -k 1s 8s python3 -IB tests/mpris_fixture.py cargo test --locked --release -- --ignored --exact media::private_player_lifecycle --nocapture
            SHELL_LAB_EXPECT_GETALL=1 SHELL_LAB_EXPECT_POSITION_GET=5 SHELL_LAB_EXPECT_POSITION_SET=1 timeout -k 1s 8s python3 -IB tests/mpris_fixture.py cargo test --locked --release -- --ignored --exact media::private_player_position_artwork_and_seek --nocapture
            ;;
        --notifications)
            timeout -k 1s 15s python3 -IB tests/notifications_fixture.py cargo test --locked --release -- --ignored --exact notifications::private_notification_protocol --nocapture
            ;;
        --tray)
            timeout -k 1s 20s python3 -IB tests/tray_fixture.py cargo test --locked --release -- --ignored --exact tray::private_tray_round_trip --nocapture
            timeout -k 1s 20s python3 -IB tests/tray_fixture.py --external cargo test --locked --release -- --ignored --exact tray::private_tray_round_trip --nocapture
            ;;
        --recovery)
            timeout -k 1s 30s python3 -IB tests/recovery_fixture.py cargo test --locked --release -- --ignored --exact media::private_session_bus_recovery --nocapture
            ;;
        --music-playback)
            timeout -k 2s 40s python3 -IB tests/music_playback_fixture.py cargo test --locked --release -- --ignored --exact music::playback::private_local_playback --nocapture
            ;;
        --egl-recovery)
            timeout -k 2s 120s python3 -IB tests/egl_recovery_fixture.py
            ;;
        *)
            echo "Unknown test option: $option" >&2
            exit 2
            ;;
    esac
done
