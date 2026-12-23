# syntax=docker/dockerfile:1
# Windows cross image for the qtbridge binary (old frontends/qt
# win64 recipe, retargeted to Qt Quick): Fedora MinGW stack (kept on
# Fedora for MinGW freshness), self-built static Qt 6.10.3 (qtbase,
# qtshadertools, qtdeclarative) for a single-exe target, Rust with
# the windows-gnu target. Host tools (moc/rcc/qsb/qmlcachegen/...)
# come from the Fedora Qt of the same version via -qt-host-path.
#
# Stages split so later edits never rebuild Qt: sources, qtbase,
# shadertools and declarative cache independently.
#
#   docker build -t bakajiten-static-qt:win64 frontends/qtbridge/packaging/static-qt-win
FROM fedora:43 AS base
SHELL ["/bin/bash", "-euo", "pipefail", "-c"]

RUN --mount=type=cache,target=/var/cache/dnf <<EOT
dnf install -y \
    mingw64-gcc-c++ mingw64-zlib-static \
    ccache \
    qt6-qtbase-devel qt6-qtbase-private-devel \
    qt6-qtshadertools-devel qt6-qtdeclarative-devel \
    cmake ninja-build git curl pkg-config python3-pip
dnf clean all
EOT

ENV RUSTUP_HOME=/opt/rustup CARGO_HOME=/opt/cargo PATH=/opt/cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
ENV CMAKE_GENERATOR=Ninja
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
    | sh -s -- -y --default-toolchain stable --profile minimal \
 && rustup target add x86_64-pc-windows-gnu
WORKDIR /work

# Qt sources alone (re-fetched only when the archive set changes).
FROM base AS qt-src
RUN pip install --break-system-packages aqtinstall==3.3.0 \
 && aqt install-src windows 6.10.3 -O /usr/src/qt6-static-src \
    --archives qtbase qtshadertools qtdeclarative

# Static Qt for Windows: only the windows QPA backend is built
# (-qpa windows keeps host Wayland libs out of the plugin set).
# -system-zlib (static mingw libz.a): a bundled copy would duplicate
# the zlib the app itself links.
FROM base AS qtbase
COPY --from=qt-src /usr/src/qt6-static-src /usr/src/qt6-static-src
COPY qt-toolchain.cmake /opt/toolchain/qt-toolchain.cmake
RUN --mount=type=cache,target=/var/cache/ccache <<EOT
mkdir -p /tmp/qt6-static-build && cd /tmp/qt6-static-build
/usr/src/qt6-static-src/6.10.3/Src/qtbase/configure \
    -static -release -prefix /opt/qt6-static \
    -opensource -confirm-license \
    -nomake tests -nomake examples \
    -no-warnings-are-errors -no-vulkan -qpa windows \
    -system-zlib \
    -qt-host-path /usr \
    -- -DCMAKE_TOOLCHAIN_FILE=/opt/toolchain/qt-toolchain.cmake \
       -DQt6HostInfo_DIR=/usr/lib64/cmake/Qt6HostInfo \
       -DZLIB_INCLUDE_DIR=/usr/x86_64-w64-mingw32/sys-root/mingw/include \
       -DZLIB_LIBRARY=/usr/x86_64-w64-mingw32/sys-root/mingw/lib/libz.a \
       -DZLIB_LIBRARY_RELEASE=/usr/x86_64-w64-mingw32/sys-root/mingw/lib/libz.a
cmake --build . --parallel "$(nproc)"
cmake --install .
rm -rf /tmp/qt6-static-build
EOT

FROM base AS shadertools
COPY --from=qt-src /usr/src/qt6-static-src /usr/src/qt6-static-src
COPY --from=qtbase /opt/qt6-static /opt/qt6-static
COPY win64-toolchain.cmake /opt/toolchain/win64-toolchain.cmake
RUN --mount=type=cache,target=/var/cache/ccache <<EOT
cmake -S /usr/src/qt6-static-src/6.10.3/Src/qtshadertools -B /tmp/b -G Ninja \
    --toolchain /opt/toolchain/win64-toolchain.cmake \
    -DCMAKE_PREFIX_PATH=/opt/qt6-static -DBUILD_SHARED_LIBS=OFF \
    -DQt6HostInfo_DIR=/usr/lib64/cmake/Qt6HostInfo -DCMAKE_BUILD_TYPE=Release
cmake --build /tmp/b --parallel "$(nproc)"
cmake --install /tmp/b --prefix /opt/qt6-static
rm -rf /tmp/b
EOT

FROM base AS declarative
COPY --from=qt-src /usr/src/qt6-static-src /usr/src/qt6-static-src
COPY --from=shadertools /opt/qt6-static /opt/qt6-static
COPY win64-toolchain.cmake /opt/toolchain/win64-toolchain.cmake
RUN --mount=type=cache,target=/var/cache/ccache <<EOT
cmake -S /usr/src/qt6-static-src/6.10.3/Src/qtdeclarative -B /tmp/b -G Ninja \
    --toolchain /opt/toolchain/win64-toolchain.cmake \
    -DCMAKE_PREFIX_PATH=/opt/qt6-static -DBUILD_SHARED_LIBS=OFF \
    -DQt6HostInfo_DIR=/usr/lib64/cmake/Qt6HostInfo -DCMAKE_BUILD_TYPE=Release
cmake --build /tmp/b --parallel "$(nproc)"
cmake --install /tmp/b --prefix /opt/qt6-static
rm -rf /tmp/b
EOT

FROM base AS final
COPY --from=declarative /opt/qt6-static /opt/qt6-static
COPY win64-toolchain.cmake qt-toolchain.cmake /opt/toolchain/
# Fedora ships both static archives and DLL import libraries for
# these; the linker prefers the import libs for a plain -l, which
# makes the exe need libstdc++/winpthread/zlib DLLs. Drop them so
# only the static archives remain (single-exe target).
RUN rm -f /usr/x86_64-w64-mingw32/sys-root/mingw/lib/libstdc++.dll.a \
          /usr/x86_64-w64-mingw32/sys-root/mingw/lib/libwinpthread.dll.a \
          /usr/x86_64-w64-mingw32/sys-root/mingw/lib/libz.dll.a
