# Static Qt for the Linux binary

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
