#!/usr/bin/env bash
# Verify in an isolated virtual KWin session that the X11 adapter refuses XWayland
# even when WAYLAND_DISPLAY is unset and XDG_SESSION_TYPE=x11 is spoofed.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked -p pawser-daemon
sandbox=$(mktemp -d)
trap 'rm -rf --one-file-system -- "$sandbox"' EXIT

env -i PATH="$PATH" HOME="$sandbox" XDG_RUNTIME_DIR="$sandbox" \
    XDG_CONFIG_HOME="$sandbox/config" XDG_CACHE_HOME="$sandbox/cache" \
    XDG_DATA_HOME="$sandbox/data" LANG=C \
    dbus-run-session -- \
    kwin_wayland --virtual --no-lockscreen --xwayland --width 800 --height 600 --socket paw-xw \
    --exit-with-session="bash -eu -c '
test -n \"\${DISPLAY:-}\"
for de in KDE GNOME; do
    if env -i PATH=\"\$PATH\" HOME=\"\$HOME\" XDG_RUNTIME_DIR=\"\$HOME\" \
        DBUS_SESSION_BUS_ADDRESS=\"\$DBUS_SESSION_BUS_ADDRESS\" \
        XDG_CURRENT_DESKTOP=\"\$de\" XDG_SESSION_TYPE=x11 DISPLAY=\"\$DISPLAY\" LANG=C \
        target/debug/pawser-daemon 2>\"\$HOME/err\"; then
        exit 1
    fi
    grep -q \"^XWayland detected\" \"\$HOME/err\"
done
if env -i PATH=\"\$PATH\" HOME=\"\$HOME\" XDG_RUNTIME_DIR=\"\$HOME\" \
    DBUS_SESSION_BUS_ADDRESS=\"\$DBUS_SESSION_BUS_ADDRESS\" \
    XDG_CURRENT_DESKTOP=KDE XDG_SESSION_TYPE=x11 DISPLAY=\"\$DISPLAY\" LANG=tr_TR.UTF-8 \
    target/debug/pawser-daemon 2>\"\$HOME/err_tr\"; then
    exit 1
fi
grep -q \"^X11 kipinde XWayland\" \"\$HOME/err_tr\"
echo \"X11 XWayland guard OK\"
'"
