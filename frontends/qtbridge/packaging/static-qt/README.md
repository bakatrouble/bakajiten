# Static Qt for the Linux binary (and the shared link-line recipe)

`Dockerfile` builds Qt 6.12.1 statically (qtbase, shadertools,
declarative, wayland) on Rocky 8 (glibc 2.28 floor) and installs
rustup. The qtbridge crate links only `-lQt6{Core,Gui,Qml,QuickTest}`,
so the static plugins and system libs come from a generated link
file:

    docker build -t bakajiten-static-qt:6.12.1 frontends/qtbridge/packaging/static-qt
    docker run --rm -v $PWD:/work -w /work bakajiten-static-qt:6.12.1 \
      frontends/qtbridge/packaging/static-qt/gen-link-args.sh /work/target/static-link-args.txt
    # then, inside the image:
    QMAKE=/opt/qt6-static/bin/qmake BAKAJITEN_STATIC_LINK_ARGS=/work/target/static-link-args.txt \
      cargo build --release -p bakajiten-qtbridge

`imports.cpp` lists the Q_IMPORT_PLUGIN / Q_IMPORT_QML_PLUGIN
entries; add a line there (and the target in `CMakeLists.txt`)
when the app imports another QML module or platform plugin.
`build.rs` consumes the file via `BAKAJITEN_STATIC_LINK_ARGS`.

## Other platforms

- `../static-qt-win/`: Windows cross image (Fedora MinGW, Qt 6.10.3
  static, windows-gnu Rust target). Same `gen-link-args.sh` with
  `STUB_CMAKE_ARGS=--toolchain /opt/toolchain/win64-toolchain.cmake`.
- `../static-qt-mac/build-qt.sh`: builds the static Qt on a macOS
  runner (cached by CI); `gen-link-args.sh` then runs with
  `QT_STATIC_PREFIX` pointing at it.
- The Linux and Windows images are built locally and pushed by
  hand to `ghcr.io/bakatrouble/bakajiten-static-qt` (tags
  `linux-6.12.1`, `win64-6.10.3`); `qt.yml` pulls them. Rebuild and
  re-push after changing a Dockerfile.
