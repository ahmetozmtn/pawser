#!/usr/bin/env bash
# Run only against a fresh virtual compositor and session bus.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked -p pawser-daemon
sandbox=$(mktemp -d)
cleanup_sandbox() {
    # Qt can start a document portal that unmounts after the private bus exits.
    for i in {1..100}; do
        if ! mountpoint -q "$sandbox/doc"; then break; fi
        sleep 0.1
    done
    if mountpoint -q "$sandbox/doc"; then
        fusermount3 -u "$sandbox/doc" 2>/dev/null || true
    fi
    rm -rf --one-file-system -- "$sandbox"
}
trap cleanup_sandbox EXIT
env -i PATH="$PATH" HOME="$sandbox" XDG_RUNTIME_DIR="$sandbox" \
    XDG_CONFIG_HOME="$sandbox/config" XDG_CACHE_HOME="$sandbox/cache" \
    XDG_DATA_HOME="$sandbox/data" XDG_CURRENT_DESKTOP=KDE XDG_SESSION_TYPE=wayland \
    WAYLAND_DISPLAY=paw-test LANG=C MULTI="${MULTI:-0}" WRAPPED="${WRAPPED:-0}" \
    dbus-run-session -- bash -eu <<'TEST'
daemon=target/debug/pawser-daemon
if [[ "$WRAPPED" == 1 ]]; then
    compositor=(kwin_wayland_wrapper)
else
    compositor=(kwin_wayland --socket paw-test)
fi
if [[ "$MULTI" == 1 ]]; then compositor+=(--output-count 2); fi
"${compositor[@]}" --no-lockscreen --virtual --width 800 --height 600 >"$HOME/kwin.log" 2>&1 &
kwin=$!
child=
locker=
cleanup() {
    if [[ -n "$child" ]]; then kill "$child" 2>/dev/null || true; fi
    if [[ -n "$locker" ]]; then kill "$locker" 2>/dev/null || true; fi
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

# The virtual compositor has no real screen locker. Unknown state must fail closed.
if "$daemon" 2>"$HOME/no-lock"; then exit 1; fi
grep -q '^Cannot verify the screen lock' "$HOME/no-lock"
[[ $(scripting isScriptLoaded) == "b false" ]]
python3 tools/lock-fixture.py &
locker=$!
gdbus wait --session --timeout 5 org.freedesktop.ScreenSaver

screen_lock() {
    busctl --user call org.freedesktop.ScreenSaver /ScreenSaver org.pawser.Test SetLocked b "$1"
}

expect_status() {
    for i in {1..50}; do
        if [[ $("$daemon" status) == "$1" ]]; then return; fi
        sleep 0.1
    done
    tail -20 "$HOME/status" >&2
    exit 1
}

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

if [[ "$MULTI" == 1 ]]; then
    export QT_QPA_PLATFORM=wayland QT_QPA_PLATFORMTHEME=generic
    kscreen-doctor output.Virtual-1.scale.1.5 output.Virtual-1.position.800,120
fi
start_source
if "$daemon" 2>"$HOME/duplicate"; then exit 1; fi
if [[ "$MULTI" == 1 ]]; then
    wait_for_frame() {
        for i in {1..60}; do
            kill -0 "$child"
            if [[ $(grep -c "damage_buffer(0, 0, $1, $1)" "$HOME/status" || true) -gt "$2" ]]; then return; fi
            sleep 0.1
        done
        tail -20 "$HOME/status" >&2
        exit 1
    }
    wait_for_frame 64 0
    kscreen-doctor output.Virtual-0.disable output.Virtual-1.position.0,0
    wait_for_frame 96 0
    kscreen-doctor output.Virtual-0.enable output.Virtual-0.position.0,0 output.Virtual-1.position.800,120
    sleep 1
    kscreen-doctor output.Virtual-1.disable
    count=$(grep -c 'damage_buffer(0, 0, 64, 64)' "$HOME/status")
    wait_for_frame 64 "$count"
    awk '
        /zwlr_layer_surface_v1@.*\.destroy/ { active = 0 }
        /get_layer_surface/ { if (active) bad = 1; active = 1; roles++ }
        END { exit (bad || roles < 3) }
    ' "$HOME/status"
fi
sleep 5
# The surface must never accept keyboard or pointer input, even on its first frame.
awk '
    /get_layer_surface/ { keyboard = empty = configured = 0 }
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
expect_status 'Pawser is running.'
[[ $(LANG=tr_TR.UTF-8 "$daemon" status) == 'Pawser çalışıyor.' ]]
"$daemon" pause
"$daemon" pause
expect_status 'Pawser is paused.'
[[ $(scripting isScriptLoaded) == "b false" ]]
grep -q 'zwlr_layer_surface_v1@.*\.destroy' "$HOME/status"
screen_lock true
expect_status 'The screen is locked. Pawser will stay paused after unlock.'
screen_lock false
expect_status 'Pawser is paused.'
[[ $(scripting isScriptLoaded) == "b false" ]]
"$daemon" resume
expect_status 'Pawser is running.'
screen_lock true
expect_status 'Tracking is suspended while the screen is locked.'
[[ $(scripting isScriptLoaded) == "b false" ]]
"$daemon" resume
[[ $(scripting isScriptLoaded) == "b false" ]]
screen_lock false
expect_status 'Pawser is running.'
"$daemon" quit
wait "$child"
child=
if "$daemon" status 2>"$HOME/offline"; then exit 1; fi
grep -q '^Pawser is not running' "$HOME/offline"
[[ $(scripting isScriptLoaded) == "b false" ]]

screen_lock true
"$daemon" 2>"$HOME/status" &
child=$!
gdbus wait --session --timeout 5 org.pawser.Daemon
expect_status 'Tracking is suspended while the screen is locked.'
[[ $(scripting isScriptLoaded) == "b false" ]]
screen_lock false
expect_status 'Pawser is running.'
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
start_source
kill "$locker"
wait "$locker" || true
locker=
if wait "$child"; then exit 1; fi
child=
[[ $(scripting isScriptLoaded) == "b false" ]]
grep -q '^Cannot verify the screen lock' "$HOME/status"
echo 'KWin OK'
TEST
