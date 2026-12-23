#!/bin/sh
# Static Qt for the macOS qtbridge binary, built natively on a
# macOS runner (no image: Apple's SDK cannot be redistributed).
# qtbase + qtshadertools + qtdeclarative, same set as the Linux
# image. Slow (about an hour): CI caches the prefix keyed on this
# file.
# usage: build-qt.sh <prefix> [work-dir]
set -eu
prefix=$1
work=${2:-${TMPDIR:-/tmp}/qt-static-work}
QT=${QT_VERSION:-6.12.1}
minor=${QT%.*}
mkdir -p "$work" "$prefix"
cd "$work"
for m in qtbase qtshadertools qtdeclarative; do
  if [ ! -d "$m" ]; then
    curl -sSfL -O "https://download.qt.io/official_releases/qt/${minor}/${QT}/submodules/${m}-everywhere-src-${QT}.tar.xz"
    mkdir "$m" && tar xf "${m}-everywhere-src-${QT}.tar.xz" -C "$m" --strip-components=1
    rm -f "${m}-everywhere-src-${QT}.tar.xz"
  fi
done
mkdir -p b-base && (
  cd b-base
  ../qtbase/configure -static -release -prefix "$prefix" \
    -opensource -confirm-license -nomake tests -nomake examples \
    -no-warnings-are-errors -no-openssl -- -DCMAKE_OSX_DEPLOYMENT_TARGET=12.0
  cmake --build . --parallel
  cmake --install .
)
for m in qtshadertools qtdeclarative; do
  cmake -S "$m" -B "b-$m" -G Ninja -DCMAKE_PREFIX_PATH="$prefix" \
    -DBUILD_SHARED_LIBS=OFF -DCMAKE_BUILD_TYPE=Release \
    -DCMAKE_OSX_DEPLOYMENT_TARGET=12.0
  cmake --build "b-$m" --parallel
  cmake --install "b-$m" --prefix "$prefix"
done
