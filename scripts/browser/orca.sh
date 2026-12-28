#!/usr/bin/env bash
# Run only on a disposable Linux desktop, never a user's active session.
set -euo pipefail
cd "$(dirname "$0")"
if [[ $(uname -s) != Linux ]] || pgrep -u "$(id -u)" -x orca >/dev/null; then
  echo "Use a fresh Linux test account with no active Orca process." >&2
  exit 1
fi

umask 077
session=$(mktemp -d /tmp/reldoc-reader.XXXXXXXXXX)
trap 'rm -rf -- "$session"' EXIT
unset AT_SPI_BUS_ADDRESS DBUS_SESSION_BUS_ADDRESS NO_AT_BRIDGE PULSE_SERVER PULSE_COOKIE WAYLAND_DISPLAY
unset XDG_STATE_HOME XDG_SESSION_ID GSETTINGS_BACKEND
export HOME="$session" XDG_RUNTIME_DIR="$session/run" XDG_CONFIG_HOME="$session/config"
export XDG_CACHE_HOME="$session/cache" XDG_DATA_HOME="$session/data" TMPDIR="$session/tmp"
export GDK_BACKEND=x11 XDG_SESSION_TYPE=x11 LANG=C.UTF-8 LC_ALL=C.UTF-8
mkdir "$XDG_RUNTIME_DIR" "$XDG_CONFIG_HOME" "$XDG_CACHE_HOME" "$XDG_DATA_HOME" "$TMPDIR"
xvfb-run -a -s '-screen 0 1440x1000x24 -nolisten tcp' dbus-run-session -- bash -euo pipefail <<'SESSION'
# All diagnostics remain in this temporary desktop. Only fixed test labels
# and pass/fail counts go to the terminal.
openbox >"$HOME/wm.log" 2>&1 &
wm=$!
trap 'kill "$wm" 2>/dev/null || true' EXIT
pulseaudio -n --daemonize=no --exit-idle-time=-1 -L module-native-protocol-unix -L 'module-null-sink sink_name=reader' >"$HOME/audio.log" 2>&1 &
audio=$!
trap 'kill "$audio" "$wm" 2>/dev/null || true' EXIT
for i in {1..30}; do
  if pactl info >/dev/null 2>&1; then break; fi
  sleep 0.2
done
pactl info >/dev/null
gsettings set org.gnome.desktop.interface toolkit-accessibility true
orca --version
# With a regular file, Python buffers Orca's final speech lines until a later
# event. A private terminal and script -f flush each line as it is generated.
script -qefc 'exec orca --enable=speech --disable=braille --debug-file=/dev/tty' "$HOME/orca.log" >/dev/null 2>&1 &
reader=$!
trap 'kill "$reader" "$audio" "$wm" 2>/dev/null || true' EXIT
sleep 4
kill -0 "$reader"
node orca.mjs
kill -0 "$reader"
SESSION
