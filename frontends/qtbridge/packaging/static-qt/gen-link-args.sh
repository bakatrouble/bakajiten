#!/bin/sh
# Writes the static link line (one argument per line) for the
# qtbridge binary: plugin init objects, static Qt/QML plugin
# archives and system libs, as CMake resolves them against the
# static Qt install. Runs inside the static-qt image (Linux, Windows
# cross) or on a macOS runner with the static Qt built there.
# usage: gen-link-args.sh <out-file> [build-dir]
# env: QT_STATIC_PREFIX (default /opt/qt6-static),
#      STUB_CMAKE_ARGS (extra cmake args, e.g. --toolchain <file>).
set -eu
mkdir -p "$(dirname "$1")"
out=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
build=${2:-/tmp/static-qt-stub}
prefix=${QT_STATIC_PREFIX:-/opt/qt6-static}
src=$(cd "$(dirname "$0")" && pwd)
rm -rf "$build"
# shellcheck disable=SC2086
cmake -S "$src" -B "$build" -G Ninja -DCMAKE_PREFIX_PATH="$prefix" \
  -DCMAKE_BUILD_TYPE=Release ${STUB_CMAKE_ARGS:-} >/dev/null
ninja -C "$build" >/dev/null
mkdir -p "$(dirname "$out")"
# Object extension is .o (ELF/Mach-O) or .obj (Windows toolchains).
obj=$(ls "$build"/CMakeFiles/stub.dir/imports.cpp.o* | head -1)
cp "$obj" "$(dirname "$out")/imports.o"
cmd=$(ninja -C "$build" -t commands stub | tail -1)
# Everything after "-o stub" is the link line proper; drop the
# stub's own objects (stubmain defines a second `main`).
printf '%s\n' "$(dirname "$out")/imports.o" > "$out"
printf '%s\n' "$cmd" | xargs -n1 | awk -v out="$out" '
  s == 2 && $0 != "&&" && $0 != ":" && $0 !~ /^-Wl,--dependency-file/ && $0 !~ /^-Wl,-dependency_info/ { print >> out }
  s == 1 { s = 2 }
  $0 == "-o" && s == 0 { s = 1 }
'
wc -l "$out"
