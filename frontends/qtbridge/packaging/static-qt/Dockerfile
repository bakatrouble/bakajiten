# syntax=docker/dockerfile:1
# Static Qt 6.12.1 for the qtbridge Linux binary.
# Adapted from the retired frontends/qt Dockerfile.linux-static:
# Rocky 8 (glibc 2.28 floor) + gcc-toolset-15; OpenGL enabled and
# qtshadertools + qtdeclarative added for Qt Quick; no OpenSSL/svg.
FROM rockylinux:8 AS base
SHELL ["/bin/bash", "-euo", "pipefail", "-c"]
ENV TOOLSET=gcc-toolset-15
ENV PATH=/opt/rh/$TOOLSET/root/usr/bin:$PATH
ENV LD_LIBRARY_PATH=/opt/rh/$TOOLSET/root/usr/lib64:/opt/rh/$TOOLSET/root/usr/lib:/usr/lib64:/usr/lib
ENV PKG_CONFIG_PATH=/opt/rh/$TOOLSET/root/usr/lib64/pkgconfig:/usr/lib64/pkgconfig:/usr/share/pkgconfig
RUN ln -sf /opt/rh/gcc-toolset-15/root/usr/bin/gcc /usr/local/bin/gcc \
 && ln -sf /opt/rh/gcc-toolset-15/root/usr/bin/g++ /usr/local/bin/g++ \
 && ln -sf /opt/rh/gcc-toolset-15/root/usr/bin/cc /usr/local/bin/cc \
 && ln -sf /opt/rh/gcc-toolset-15/root/usr/bin/c++ /usr/local/bin/c++ \
 && ln -sf /opt/rh/gcc-toolset-15/root/usr/bin/ar /usr/local/bin/ar \
 && ln -sf /opt/rh/gcc-toolset-15/root/usr/bin/ranlib /usr/local/bin/ranlib
RUN --mount=type=cache,target=/var/cache/dnf <<EOT
dnf -y install epel-release dnf-plugins-core
dnf config-manager --set-enabled powertools
dnf -y install git curl pkg-config perl tar gzip xz file python3.11-pip \
    fontconfig-devel freetype-devel \
    libxcb-devel libX11-devel libXi-devel \
    xcb-util-wm-devel xcb-util-image-devel xcb-util-keysyms-devel \
    xcb-util-renderutil-devel xcb-util-cursor-devel xcb-util-devel \
    libXrender-devel libXrandr-devel libXcursor-devel \
    dbus-devel libxkbcommon-devel libxkbcommon-x11-devel \
    wayland-devel wayland-protocols-devel \
    mesa-libGL-devel mesa-libEGL-devel libglvnd-devel mesa-libgbm-devel libdrm-devel \
    zlib-devel ccache $TOOLSET-gcc $TOOLSET-gcc-c++ $TOOLSET-binutils
alternatives --set python3 /usr/bin/python3.11
python3 -m pip install cmake ninja
EOT
ENV CC=gcc CXX=g++ CMAKE_GENERATOR=Ninja CCACHE_DIR=/var/cache/ccache CCACHE_MAXSIZE=10G
ENV RUSTUP_HOME=/opt/rustup CARGO_HOME=/opt/cargo PATH=/opt/cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable --profile minimal
WORKDIR /work

FROM base AS src
ARG QT=6.12.1
RUN mkdir -p /usr/src/qt && cd /usr/src/qt && \
    for m in qtbase qtshadertools qtdeclarative qtwayland; do \
      curl -sSfL -O https://download.qt.io/official_releases/qt/6.12/${QT}/submodules/${m}-everywhere-src-${QT}.tar.xz; \
      mkdir $m && tar xf ${m}-everywhere-src-${QT}.tar.xz -C $m --strip-components=1; rm ${m}-everywhere-src-${QT}.tar.xz; \
    done

FROM base AS qtbase
COPY --from=src /usr/src/qt/qtbase /usr/src/qt/qtbase
RUN --mount=type=cache,target=/var/cache/ccache <<EOT
mkdir -p /tmp/b && cd /tmp/b
/usr/src/qt/qtbase/configure -static -release -prefix /opt/qt6-static \
    -opensource -confirm-license -nomake tests -nomake examples \
    -no-warnings-are-errors -no-vulkan -opengl desktop -no-openssl \
    -system-zlib -no-icu \
 && cmake --build . --parallel "$(nproc)" && cmake --install . && rm -rf /tmp/b
EOT

FROM base AS shadertools
COPY --from=src /usr/src/qt/qtshadertools /usr/src/qt/qtshadertools
COPY --from=qtbase /opt/qt6-static /opt/qt6-static
RUN --mount=type=cache,target=/var/cache/ccache <<EOT
cmake -S /usr/src/qt/qtshadertools -B /tmp/b -DCMAKE_PREFIX_PATH=/opt/qt6-static -DBUILD_SHARED_LIBS=OFF -DCMAKE_BUILD_TYPE=Release
cmake --build /tmp/b --parallel "$(nproc)" && cmake --install /tmp/b --prefix /opt/qt6-static && rm -rf /tmp/b
EOT

FROM base AS declarative
COPY --from=src /usr/src/qt/qtdeclarative /usr/src/qt/qtdeclarative
COPY --from=shadertools /opt/qt6-static /opt/qt6-static
RUN --mount=type=cache,target=/var/cache/ccache <<EOT
cmake -S /usr/src/qt/qtdeclarative -B /tmp/b -DCMAKE_PREFIX_PATH=/opt/qt6-static -DBUILD_SHARED_LIBS=OFF -DCMAKE_BUILD_TYPE=Release
cmake --build /tmp/b --parallel "$(nproc)" && cmake --install /tmp/b --prefix /opt/qt6-static && rm -rf /tmp/b
EOT

FROM base AS wayland
COPY --from=src /usr/src/qt/qtwayland /usr/src/qt/qtwayland
COPY --from=declarative /opt/qt6-static /opt/qt6-static
RUN --mount=type=cache,target=/var/cache/ccache <<EOT
cmake -S /usr/src/qt/qtwayland -B /tmp/b -DCMAKE_PREFIX_PATH=/opt/qt6-static -DBUILD_SHARED_LIBS=OFF -DCMAKE_BUILD_TYPE=Release
cmake --build /tmp/b --parallel "$(nproc)" && cmake --install /tmp/b --prefix /opt/qt6-static && rm -rf /tmp/b
EOT

FROM base AS final
COPY --from=wayland /opt/qt6-static /opt/qt6-static
