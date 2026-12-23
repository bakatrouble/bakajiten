#!/bin/bash
# Cross-build the qtbridge Windows exe inside the static-qt win64
# image (repo mounted at /work). Output:
#   target/win/x86_64-pc-windows-gnu/release/bakajiten-qtbridge.exe
set -euo pipefail
export PATH=/opt/cargo/bin:$PATH
export CARGO_HOME=/work/target/win-cargo-home
export CARGO_TARGET_DIR=/work/target/win
mkdir -p "$CARGO_HOME" target/static
# qmake wrapper: qt-build-utils must see the target Qt's qtpaths.
export QMAKE=/work/frontends/qtbridge/packaging/static-qt-win/qmake-cross.sh
mingw=/usr/x86_64-w64-mingw32/sys-root/mingw
export CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc
export CXX_x86_64_pc_windows_gnu=x86_64-w64-mingw32-g++
export AR_x86_64_pc_windows_gnu=x86_64-w64-mingw32-ar
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-g++
export STUB_CMAKE_ARGS="--toolchain /opt/toolchain/win64-toolchain.cmake -DQt6HostInfo_DIR=/usr/lib64/cmake/Qt6HostInfo -DZLIB_LIBRARY=$mingw/lib/libz.a -DZLIB_LIBRARY_RELEASE=$mingw/lib/libz.a -DZLIB_INCLUDE_DIR=$mingw/include"
frontends/qtbridge/packaging/static-qt/gen-link-args.sh target/static/win-link-args.txt /tmp/stub
export BAKAJITEN_STATIC_LINK_ARGS=/work/target/static/win-link-args.txt
export BAKAJITEN_UPDATE_ARTIFACT=win64
cargo build --release --target x86_64-pc-windows-gnu -p bakajiten-qtbridge
