#!/usr/bin/env bash
# Decide whether a lockfile change affects one workflow's Rust dependencies.
# Errors and unknown revisions deliberately run the build.
set -uo pipefail

kind="${1:?expected android, utils, or web}"
base="${2:-}"
case "$kind" in
    android) paths='frontends/android/'; packages=(-p libdict -p librecognizer); workflow=android.yml ;;
    utils) paths='utils/'; packages=(-p utils); workflow=utils-image.yml ;;
    web) paths='frontends/web/'; packages=(-p libdict -p librecognizer); workflow=web.yml ;;
    *) echo "unknown workflow: $kind" >&2; exit 2 ;;
esac

run() {
    echo "run=true"
    exit 0
}

# Manual, tag and repository dispatches have no meaningful push comparison.
if [[ -z "$base" || "$base" =~ ^0+$ ]] || ! git cat-file -e "$base^{commit}" 2>/dev/null; then
    run
fi

changed="$(git diff --name-only "$base" HEAD)" || run
while IFS= read -r path; do
    case "$path" in
        "$paths"*|lib/*|Cargo.toml|.cargo/*|rust-toolchain|rust-toolchain.toml|scripts/check-rust-impact.sh|".github/workflows/$workflow") run ;;
    esac
done <<< "$changed"

if ! grep -Fxq 'Cargo.lock' <<< "$changed"; then
    echo "run=false"
    exit 0
fi

tmp="$(mktemp -d)" || run
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/base"
if ! git archive "$base" | tar -x -C "$tmp/base"; then
    run
fi

fingerprint() {
    local dir="$1" output="$2"
    (
        cd "$dir" || exit 1
        cargo tree --locked --target all --edges normal,build --prefix depth "${packages[@]}" \
            --format '{p} {f}'
    ) > "$output.raw" || return 1
    # Local package paths differ between the archived base and checkout.
    sed "s|$dir|WORKSPACE|g" "$output.raw" > "$output"
}

if ! fingerprint "$tmp/base" "$tmp/before" || ! fingerprint "$PWD" "$tmp/after"; then
    run
fi
if cmp -s "$tmp/before" "$tmp/after"; then
    echo "run=false"
else
    run
fi
