#!/bin/sh
# Writes the static link line (one argument per line) for the
# qtbridge binary: plugin init objects, static Qt/QML plugin
# archives and system libs, as CMake resolves them against the
# static Qt install. Runs inside the static-qt image.
# usage: gen-link-args.sh <out-file> [build-dir]
set -eu
out=$(realpath -m "$1")
build=${2:-/tmp/static-qt-stub}
src=$(cd "$(dirname "$0")" && pwd)
rm -rf "$build"
cmake -S "$src" -B "$build" -G Ninja -DCMAKE_PREFIX_PATH=/opt/qt6-static \
  -DCMAKE_BUILD_TYPE=Release >/dev/null
ninja -C "$build" >/dev/null
mkdir -p "$(dirname "$out")"
cp "$build/CMakeFiles/stub.dir/imports.cpp.o" "$(dirname "$out")/imports.o"
cmd=$(ninja -C "$build" -t commands stub | tail -1)
# Everything after "-o stub" is the link line proper; drop the
# stub's own objects (stubmain defines a second `main`).
printf '%s\n' "$(dirname "$out")/imports.o" > "$out"
printf '%s\n' "$cmd" | xargs -n1 | awk -v out="$out" '
  s == 2 && $0 != "&&" && $0 != ":" && $0 !~ /^-Wl,--dependency-file/ { print >> out }
  s == 1 { s = 2 }
  $0 == "-o" && s == 0 { s = 1 }
'
wc -l "$out"
