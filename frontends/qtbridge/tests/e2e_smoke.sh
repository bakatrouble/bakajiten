#!/bin/bash
# E2E smoke: boot the qtbridge app headless, assert the main window
# appears with no fatal QML errors, screenshot for parity review.
#
# Run:  ./frontends/qtbridge/tests/e2e_smoke.sh
# Headless contract (AGENTS.md): unset the Wayland socket var, run on
# Xvfb :99 with the xcb platform. Screenshots land in /tmp/opencode.
set -u
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
BIN="$ROOT/target/debug/bakajiten-qtbridge"
SHOT="${SHOT:-/tmp/opencode/e2e-smoke.png}"
LOG="${LOG:-/tmp/opencode/e2e-smoke.log}"
export PATH="/usr/lib/qt6/bin:$PATH"

cargo build -p bakajiten-qtbridge 2>&1 | tail -2
[ -x "$BIN" ] || { echo "E2E FAIL: no binary at $BIN"; exit 1; }

# Xvfb on :99 like the dev loop; harmless if already running.
if ! xwininfo -root -display :99 >/dev/null 2>&1; then
  Xvfb :99 -screen 0 1280x800x24 >/tmp/opencode/xvfb.log 2>&1 &
  sleep 2
fi

# Fresh settings/state so the run is hermetic.
E2E_TMP="$(mktemp -d)"
cp -r "$ROOT/data"/. "$E2E_TMP/" 2>/dev/null || true
export BAKAJITEN_DATA_DIR="$E2E_TMP"
export BAKAJITEN_SETTINGS="$E2E_TMP/settings.yaml"

# Boot headless: Wayland var MUST be unset or Qt picks wayland over xcb.
# shellcheck disable=SC2046
env -u WAYLAND_DISPLAY DISPLAY=:99 QT_QPA_PLATFORM=xcb \
  QT_ASSUME_STDERR_HAS_CONSOLE=1 QT_FORCE_STDERR_LOGGING=1 \
  timeout 25 "$BIN" >"$LOG" 2>&1 &
APP_PID=$!
sleep 9

FAIL=0
if ! kill -0 $APP_PID 2>/dev/null; then
  echo "E2E FAIL: app exited early; log tail:"; tail -15 "$LOG"; FAIL=1
fi
# Fatal QML errors (the silent-empty-table class of bug).
FATAL=$(grep -iE "failed to load component|Cannot assign to non-existent property|TypeError|ReferenceError" "$LOG" | grep -v "textRole" | head -5)
if [ -n "$FATAL" ]; then
  echo "$FATAL"; echo "E2E FAIL: fatal QML errors above"; FAIL=1
fi
# Main window present.
if ! DISPLAY=:99 xwininfo -root -children 2>/dev/null | grep -q "bakajiten"; then
  echo "E2E FAIL: no bakajiten window"; DISPLAY=:99 xwininfo -root -children 2>/dev/null | head -8; FAIL=1
fi
# Screenshot for parity review.
DISPLAY=:99 import -window root "$SHOT" 2>/dev/null && echo "shot: $SHOT"

kill -9 $APP_PID 2>/dev/null
rm -rf "$E2E_TMP"
[ $FAIL -eq 0 ] && echo "E2E PASS" || echo "E2E FAIL"
exit $FAIL
