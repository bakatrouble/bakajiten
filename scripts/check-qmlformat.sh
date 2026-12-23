#!/usr/bin/env bash
# Gate: qtbridge app QML formatted with qmlformat (config in
# frontends/qtbridge/src/qml/.qmlformat.ini). Vendored Shadcn
# module exempt (top-level files only), like the line gate.
# Fix by running: qmlformat -i frontends/qtbridge/src/qml/*.qml
set -u

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 2

QMLFORMAT=/usr/lib/qt6/bin/qmlformat
[ -x "$QMLFORMAT" ] || QMLFORMAT="$(command -v qmlformat || true)"
if [ -z "$QMLFORMAT" ]; then
    echo "check-qmlformat: qmlformat not found (expected /usr/lib/qt6/bin/qmlformat)" >&2
    exit 2
fi

fail=0
for f in frontends/qtbridge/src/qml/*.qml; do
    if ! "$QMLFORMAT" "$f" | cmp -s - "$f"; then
        echo "check-qmlformat: $f is not formatted" >&2
        fail=1
    fi
done

if [ "$fail" -ne 0 ]; then
    echo "check-qmlformat: FAIL - run: qmlformat -i frontends/qtbridge/src/qml/*.qml" >&2
    exit 1
fi

echo "check-qmlformat: OK - app QML formatted"
