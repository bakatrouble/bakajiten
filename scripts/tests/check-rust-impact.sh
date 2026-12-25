#!/usr/bin/env bash
set -euo pipefail

script="$(cd "$(dirname "$0")/../.." && pwd)/scripts/check-rust-impact.sh"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/repo/lib" "$tmp/repo/frontends/iced" "$tmp/bin"
cd "$tmp/repo"
git init -q
git config user.name test
git config user.email test@example.invalid
printf 'shared=1\niced=1\n' > Cargo.lock
printf 'initial\n' > lib/source
printf 'initial\n' > frontends/iced/source
git add .
git commit -qm initial
base="$(git rev-parse HEAD)"

cat > "$tmp/bin/cargo" <<'EOF'
#!/usr/bin/env bash
if [[ "${FAIL_CARGO:-}" == 1 ]]; then exit 1; fi
grep '^shared=' Cargo.lock
EOF
chmod +x "$tmp/bin/cargo"
export PATH="$tmp/bin:$PATH"

check() {
    local expected="$1"
    shift
    local actual
    actual="$(bash "$script" "$@")"
    if [[ "$actual" != "run=$expected" ]]; then
        echo "expected run=$expected, got $actual" >&2
        exit 1
    fi
}

check true android missing-revision
printf 'changed\n' > frontends/iced/source
git add .
git commit -qm iced
check false android "$base"
printf 'shared=1\niced=2\n' > Cargo.lock
git add .
git commit -qm iced-lock
check false android "$base"
check false utils "$base"
check false web "$base"
FAIL_CARGO=1 check true web "$base"
printf 'shared=2\niced=2\n' > Cargo.lock
git add .
git commit -qm shared-lock
check true android "$base"
check true utils "$base"
check true web "$base"
printf 'changed\n' > lib/source
git add .
git commit -qm shared-source
check true android "$base"
check true utils "$base"
check true web "$base"
echo "check-rust-impact tests: OK"
