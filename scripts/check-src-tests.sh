#!/usr/bin/env bash
# Gate: no tests in src/ (STYLE.md section 5).
#
# Adaptation of the bakasync layout gate to this repo: ast-grep
# (AST matching, so comments/strings mentioning #[cfg(test)] do
# not false-positive) scans every workspace crate's src/ tree for
# test attributes. Any hit fails the gate; tests belong in the
# crate's tests/ directory (tests/main.rs root + tests/cases/).
set -u

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 2

command -v ast-grep >/dev/null 2>&1 || {
    echo "check-src-tests: ast-grep not found on PATH" >&2
    echo "  install: cargo install ast-grep" >&2
    exit 2
}

# Workspace crates' src trees (bins included: tested functions
# live in the lib target, so bin src stays test-free too).
mapfile -t FILES < <(
    find lib/libdict/src lib/librecognizer/src utils/src \
        frontends/qtbridge/src -name '*.rs' -type f
)

PATTERNS=(
    '#[cfg(test)]'
    '#[cfg(all(test, $$ARGS))]'
    '#[test]'
    '#[tokio::test]'
)

fail=0
for pat in "${PATTERNS[@]}"; do
    hits="$(ast-grep run --lang rust --pattern "$pat" "${FILES[@]}" 2>/dev/null)"
    if [ -n "$hits" ]; then
        echo "check-src-tests: pattern '$pat' matched in src/:" >&2
        echo "$hits" >&2
        fail=1
    fi
done

if [ "$fail" -ne 0 ]; then
    echo "check-src-tests: FAIL - tests must live in crates' tests/ (STYLE.md section 5)" >&2
    exit 1
fi

echo "check-src-tests: OK - no test attributes in src/"
