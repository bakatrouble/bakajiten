#!/usr/bin/env bash
# Gate: QML is a display layer. Domain state (dialog visibility, search
# buffer, selected row) is owned by the Rust UiState and changed only
# through its slots; QML must not assign those properties or toggle
# dialog visibility itself.
set -u
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 2
DIR=frontends/qtbridge/src/qml
FILES=$(find "$DIR" -name '*.qml' ! -path '*/Shadcn/*' ! -name 'ProbeDriver.qml')
hits=$(grep -nE '\.(dictionariesOpen|settingsOpen|kanjiOpen|aboutOpen|aboutQtOpen|rawInput|currentRow)[[:space:]]*(=|\+\+|--)[^=]|(Dialog|dialog|Popup)[A-Za-z]*\.visible[[:space:]]*=[^=]' $FILES)
if [ -n "$hits" ]; then
    echo "$hits" >&2
    echo "check-qml-state: FAIL - route state changes through UiState slots" >&2
    exit 1
fi
echo "check-qml-state: OK - no QML-side writes to store state"
