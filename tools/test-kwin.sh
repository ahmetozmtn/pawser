#!/usr/bin/env bash
# Run only against a fresh virtual compositor and session bus.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked -p pawser-daemon
sandbox=$(mktemp -d)
trap 'rm -rf -- "$sandbox"' EXIT
env -i PATH="$PATH" HOME="$sandbox" XDG_RUNTIME_DIR="$sandbox" \
    XDG_CONFIG_HOME="$sandbox/config" XDG_CACHE_HOME="$sandbox/cache" \
    XDG_DATA_HOME="$sandbox/data" XDG_CURRENT_DESKTOP=KDE XDG_SESSION_TYPE=wayland \
    WAYLAND_DISPLAY=paw-test LANG=C WRAPPED="${WRAPPED:-0}" \
    dbus-run-session -- bash -eu <<'TEST'
daemon=target/debug/pawser-daemon
if [[ "$WRAPPED" == 1 ]]; then
    compositor=(kwin_wayland_wrapper)
else
    compositor=(kwin_wayland --socket paw-test)
fi
"${compositor[@]}" --no-lockscreen --virtual --width 800 --height 600 >"$HOME/kwin.log" 2>&1 &
kwin=$!
child=
cleanup() {
    if [[ -n "$child" ]]; then kill "$child" 2>/dev/null || true; fi
    kill "$kwin" 2>/dev/null || true
    wait || true
}
trap cleanup EXIT

scripting() {
    busctl --user call org.kde.KWin /Scripting org.kde.kwin.Scripting "$1" s org.pawser.pointer
}
for i in {1..100}; do
    if [[ "$WRAPPED" == 1 ]]; then
        for socket in "$HOME"/wayland-*; do
            if [[ -S "$socket" ]]; then export WAYLAND_DISPLAY="${socket##*/}"; fi
        done
    fi
    if [[ -S "$HOME/$WAYLAND_DISPLAY" ]] && scripting isScriptLoaded >/dev/null 2>&1; then break; fi
    sleep 0.1
done
[[ $(scripting isScriptLoaded) == "b false" ]]
export DISPLAY=:88
if WAYLAND_DISPLAY=missing "$daemon" 2>"$HOME/missing"; then exit 1; fi
grep -q '^Could not connect to KWin' "$HOME/missing"
[[ $(scripting isScriptLoaded) == "b false" ]]

start_source() {
    : >"$HOME/status"
    # Only this private virtual session uses protocol logging.
    WAYLAND_DEBUG=1 "$daemon" 2>"$HOME/status" &
    child=$!
    for i in {1..80}; do
        kill -0 "$child"
        if grep -q '^Connected to the KWin pointer source' "$HOME/status"; then return; fi
        sleep 0.1
    done
    tail -30 "$HOME/status" >&2
    exit 1
}

start_source
if "$daemon" 2>"$HOME/duplicate"; then exit 1; fi
sleep 5
# The surface must never accept keyboard or pointer input, even on its first frame.
awk '
    /set_keyboard_interactivity\(0\)/ { keyboard = 1 }
    /set_input_region\(wl_region@/ { empty = 1 }
    /wl_region@.*\.add\(/ || /set_input_region\(nil/ || /set_keyboard_interactivity\([12]/ { bad = 1 }
    /ack_configure\(/ { configured = 1 }
    /\.attach\(wl_buffer@/ {
        if (!keyboard || !empty || !configured) bad = 1
        frames++
    }
    END { exit (bad || frames < 2) }
' "$HOME/status"
kill -TERM "$child"
wait "$child"
child=
[[ $(scripting isScriptLoaded) == "b false" ]]

start_source
[[ $(scripting unloadScript) == "b true" ]]
for i in {1..70}; do
    if ! kill -0 "$child" 2>/dev/null; then break; fi
    sleep 0.1
done
if kill -0 "$child" 2>/dev/null || wait "$child"; then exit 1; fi
child=
grep -q '^The KWin pointer source is unavailable' "$HOME/status"
echo 'KWin OK'
TEST
