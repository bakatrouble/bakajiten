#!/usr/bin/env bash
set -euo pipefail

if [[ $# != 1 ]]; then
  echo "Usage: bash sync-aur.sh /path/to/aur-checkout" >&2
  exit 2
fi

source_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
target_dir=$(cd -- "$1" && pwd -P)
if [[ "$source_dir" == "$target_dir" ]] ||
   [[ $(git -C "$target_dir" rev-parse --show-toplevel) != "$target_dir" ]]; then
  echo "Target must be a separate Git checkout root." >&2
  exit 1
fi

git -C "$target_dir" rev-parse --verify HEAD >/dev/null
for file in PKGBUILD .SRCINFO; do
  if ! git -C "$target_dir" ls-files --error-unmatch "$file" >/dev/null 2>&1 ||
     [[ -n $(git -C "$target_dir" status --porcelain -- "$file") ]]; then
    echo "Target $file must be tracked and unchanged; reconcile it first." >&2
    exit 1
  fi
done

generated=$(mktemp)
trap 'rm -f -- "$generated"' EXIT
(cd "$source_dir" && makepkg --printsrcinfo) > "$generated"
if ! cmp -s "$generated" "$source_dir/.SRCINFO"; then
  echo "Monorepo .SRCINFO is stale; regenerate it before syncing." >&2
  exit 1
fi
cp -- "$source_dir/PKGBUILD" "$target_dir/PKGBUILD"
cp -- "$generated" "$target_dir/.SRCINFO"
git -C "$target_dir" diff -- PKGBUILD .SRCINFO
echo "Review, commit, and push the AUR checkout manually."
