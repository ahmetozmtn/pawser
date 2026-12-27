#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
case "${1:-}" in
    baseline) ;;
    pawser|trace) cargo build --locked --release -p pawser-daemon ;;
    *) exit 2 ;;
esac
sandbox=$(mktemp -d)
trap 'rm -rf -- "$sandbox"' EXIT
g++ -O2 -fPIC -std=c++20 -I/usr/include/KWayland tools/benchmark/motion.cpp \
    $(pkg-config --libs --cflags Qt6Gui wayland-client) -lKWaylandClient -o "$sandbox/motion"
env -i PATH="$PATH" HOME="$sandbox" XDG_RUNTIME_DIR="$sandbox" LANG=C \
    XDG_CURRENT_DESKTOP=KDE XDG_SESSION_TYPE=wayland WAYLAND_DISPLAY=paw-test \
    MODE="$1" dbus-run-session -- python3 tools/benchmark/measure.py
