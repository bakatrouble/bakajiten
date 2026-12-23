#!/bin/sh
# QMAKE for the Windows cross build. The image's target qmake/qtpaths
# are shims over the Fedora host tools, but qt-build-utils looks up
# qtpaths in QT_HOST_BINS, which finds the *host* one (host include
# and lib dirs). Report a QT_HOST_BINS whose qtpaths is the target
# shim and whose other tools (moc, rcc, ...) are the host ones.
set -eu
real=/opt/qt6-static/bin/qmake
hostbins=${QT_CROSS_HOST_BINS:-/tmp/qt-cross-host-bins}
if [ ! -d "$hostbins" ]; then
  mkdir -p "$hostbins"
  for f in /usr/lib64/qt6/bin/*; do ln -sf "$f" "$hostbins/$(basename "$f")"; done
  for name in qtpaths qtpaths6; do
    rm -f "$hostbins/$name"
    printf '#!/bin/sh\nexec /opt/qt6-static/bin/%s "$@"\n' "$name" > "$hostbins/$name"
    chmod +x "$hostbins/$name"
  done
fi
# qt-build-utils prefers the "/get" variant when present.
if [ "${1:-}" = "-query" ]; then
  case "${2:-}" in
    QT_HOST_BINS | QT_HOST_BINS/get) echo "$hostbins"; exit 0 ;;
  esac
fi
"$real" "$@" | sed "s#^QT_HOST_BINS:.*#QT_HOST_BINS:$hostbins#"
