#!/usr/bin/env bash
# Gate: no .rs or .qml file over 400 lines, except the ratchet
# baseline in scripts/file-lines-baseline.txt (legacy files may
# shrink but must not grow; drop a baseline line once its file
# is split under the limit).
#
# Scope: every .rs/.qml tree in the repo except build output
# (target/, build*/), node_modules, .git, and google-recog/
# (preserved reference tree, not part of the workspace).
set -u

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 2

LIMIT=400
BASELINE="scripts/file-lines-baseline.txt"

declare -A ceiling
while read -r path max; do
    case "$path" in ''|'#'*) continue ;; esac
    ceiling["$path"]="$max"
done < "$BASELINE"

fail=0
seen_stale=()
while IFS= read -r -d '' file; do
    rel="${file#./}"
    lines="$(wc -l < "$file")"
    lines="${lines//[[:space:]]/}"
    if [ "$lines" -le "$LIMIT" ]; then
        if [ -n "${ceiling[$rel]+x}" ]; then
            seen_stale+=("$rel")
        fi
        continue
    fi
    max="${ceiling[$rel]:-}"
    if [ -z "$max" ]; then
        echo "check-file-lines: $rel has $lines lines (limit $LIMIT); split it or baseline it deliberately" >&2
        fail=1
    elif [ "$lines" -gt "$max" ]; then
        echo "check-file-lines: $rel grew to $lines lines (baseline ceiling $max); split it" >&2
        fail=1
    fi
done < <(find . \( -name '*.rs' -o -name '*.qml' \) -type f \
    -not -path './target/*' -not -path './google-recog/*' \
    -not -path './.git/*' -not -path './node_modules/*' \
    -not -path './frontends/qtbridge/src/qml/Shadcn/*' \
    -not -path './frontends/qtbridge/packaging/archlinux/src/*' \
    -not -path './frontends/qtbridge/packaging/archlinux/pkg/*' \
    -not -path './build*/*' -print0)

for rel in "${seen_stale[@]:-}"; do
    [ -n "$rel" ] && echo "check-file-lines: note: $rel is back under $LIMIT lines; drop it from $BASELINE"
done

if [ "$fail" -ne 0 ]; then
    echo "check-file-lines: FAIL - .rs/.qml files must stay at or under $LIMIT lines (baseline: $BASELINE)" >&2
    exit 1
fi

echo "check-file-lines: OK - no .rs/.qml file over $LIMIT lines beyond baseline"
