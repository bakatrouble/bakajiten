//! QML resource bundle, packed with Qt's own `rcc` (bakavid pattern).
//!
//! Every `src/qml/**/*.qml` file is packed into `OUT_DIR/bakajiten.rcc`
//! under the `/qt/qml/bakajiten/qml` prefix — the same qrc URLs the old
//! `include_bytes_qml!` macro produced, so QML imports are unchanged.
//! The Rust side embeds the bundle with `include_bytes!` and registers
//! it at startup (`src/qml_bundle.rs`).
//!
//! No CJK font is bundled: the picker downloads one (`src/fonts.rs`).

#![allow(
    clippy::expect_used,
    reason = "build script: a missing source file or tool must fail the build loudly"
)]

use std::path::{Path, PathBuf};
use std::process::Command;

/// Resource prefix the bundle registers under (mirrors the qrc URLs).
const PREFIX: &str = "/qt/qml/bakajiten/qml";

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("set by cargo"));
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("set by cargo"));
    let qml_dir = manifest.join("src").join("qml");

    // Icon font generated from src/icons/*.svg (see
    // build_iconfont.rs); packed like the QML files.
    let icon_font = generate_icon_font(&manifest, &out_dir);

    let mut entries: Vec<(String, PathBuf)> = Vec::new();
    collect(&qml_dir, &qml_dir, &mut entries);
    entries.push(("fonts/bakajiten-icons.ttf".to_owned(), icon_font));
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    println!("cargo::rerun-if-changed=build.rs");

    // The collection `rcc` reads (written only when content changes).
    let mut qrc = format!("<RCC>\n  <qresource prefix=\"{PREFIX}\">\n");
    for (alias, path) in &entries {
        assert!(path.is_file(), "bakajiten-qt: missing bundle file {path:?}");
        println!("cargo::rerun-if-changed={}", path.display());
        qrc.push_str(&format!(
            "    <file alias=\"{alias}\">{}</file>\n",
            path.display()
        ));
    }
    qrc.push_str("  </qresource>\n</RCC>\n");
    let qrc_path = out_dir.join("bakajiten.qrc");
    if std::fs::read(&qrc_path).ok().as_deref() != Some(qrc.as_bytes()) {
        std::fs::write(&qrc_path, &qrc).expect("bakajiten-qt: write .qrc");
    }
    println!("cargo::rerun-if-changed={}", qrc_path.display());

    let rcc = rcc_binary();
    let out = out_dir.join("bakajiten.rcc");
    // `--no-zstd`: a cross build's host rcc would zstd-compress the
    // bundle, which a static Qt without zstd refuses to register.
    let status = Command::new(&rcc)
        .arg("--binary")
        .arg("--no-zstd")
        .arg("-o")
        .arg(&out)
        .arg(&qrc_path)
        .status()
        .unwrap_or_else(|_| panic!("bakajiten-qt: could not run `{}`", rcc.display()));
    assert!(
        status.success(),
        "bakajiten-qt: rcc failed for {qrc_path:?}"
    );

    let blob = std::fs::read(&out).expect("bakajiten-qt: read baked .rcc");
    println!("cargo::rustc-env=BAKAJITEN_QML_RCC={}", out.display());
    // Content hash: the bundle path never changes, so without it cargo
    // would keep a stale embedded bundle when only files change.
    println!(
        "cargo::rustc-env=BAKAJITEN_QML_BUNDLE={:x}",
        bundle_hash(&blob)
    );
    // Build-time Qt version for the About Qt dialog (QML has no
    // qVersion API in Qt6); read back via env! in dict_backend.
    println!(
        "cargo::rustc-env=BAKAJITEN_QT_VERSION={}",
        qmake_query("QT_VERSION").display()
    );
    // Self-update artifact kind (appimage/win64/…; empty = the
    // build never checks for updates, like the C++ define).
    let artifact = std::env::var("BAKAJITEN_UPDATE_ARTIFACT").unwrap_or_default();
    println!("cargo::rerun-if-env-changed=BAKAJITEN_UPDATE_ARTIFACT");
    println!("cargo::rustc-env=BAKAJITEN_UPDATE_ARTIFACT={artifact}");

    // qmltypes for qmllint (scripts/check-qmllint.sh); no effect
    // on the shipped binary.
    generate_qmltypes(&manifest, &out_dir);

    link_static_qt();
    build_font_shim();
}

/// Static Qt: the Qt libraries pulled in by qtbridge only carry
/// their own symbols. Static plugins (platform, QML modules) and
/// the system libraries they need come from a link-argument file
/// generated against the static Qt install (one argument per line,
/// see `packaging/static-qt/`); empty/unset = shared Qt, no change.
fn link_static_qt() {
    println!("cargo::rerun-if-env-changed=BAKAJITEN_STATIC_LINK_ARGS");
    let Ok(file) = std::env::var("BAKAJITEN_STATIC_LINK_ARGS") else {
        return;
    };
    if file.is_empty() {
        return;
    }
    println!("cargo::rerun-if-changed={file}");
    let text = std::fs::read_to_string(&file)
        .unwrap_or_else(|e| panic!("bakajiten-qt: read {file}: {e}"));
    // A group lets the plugin archives and Qt libs resolve each
    // other regardless of order (GNU ld only; ld64 resolves
    // archives itself).
    let group = std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os != "macos");
    if group {
        println!("cargo::rustc-link-arg=-Wl,--start-group");
    }
    for arg in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        println!("cargo::rustc-link-arg={arg}");
    }
    // rustc links windows-gnu with -nodefaultlibs: the MinGW C
    // runtime the static Qt archives need comes from here, and
    // `-static` keeps libstdc++/libgcc/winpthreads out of DLLs.
    if std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "windows") {
        println!("cargo::rustc-link-arg=-static");
        for lib in ["-lmingwex", "-lmingw32", "-lmsvcrt", "-lkernel32"] {
            println!("cargo::rustc-link-arg={lib}");
        }
    }
    if group {
        println!("cargo::rustc-link-arg=-Wl,--end-group");
    }
}

include!("build_qmltypes.rs");
include!("build_iconfont.rs");

/// Collect `.qml`, `qmldir`, `.svg`, `.ttf` and `.js` files under `dir`
/// (recursive), alias = path relative to the qml root.
fn collect(root: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("bakajiten-qt: read {}: {e}", dir.display()))
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            collect(root, &path, out);
        } else if path.extension().is_some_and(|ext| {
            ext.eq_ignore_ascii_case("qml")
                || ext.eq_ignore_ascii_case("svg")
                || ext.eq_ignore_ascii_case("ttf")
                || ext.eq_ignore_ascii_case("js")
        }) || path.file_name().is_some_and(|name| name == "qmldir")
        {
            let alias = path
                .strip_prefix(root)
                .expect("qml file under qml root")
                .to_string_lossy()
                .replace('\\', "/");
            out.push((alias, path));
        }
    }
}

/// Pick `qmake` the way qtbridge-build-utils does: `QMAKE` env wins,
/// else `qmake6` on PATH.
fn qmake_binary() -> String {
    std::env::var("QMAKE").unwrap_or_else(|_| "qmake6".to_owned())
}

fn qmake_query(key: &str) -> PathBuf {
    let qmake = qmake_binary();
    let output = Command::new(&qmake)
        .arg("-query")
        .arg(key)
        .output()
        .unwrap_or_else(|_| panic!("bakajiten-qt: could not run `{qmake} -query {key}`"));
    assert!(
        output.status.success(),
        "bakajiten-qt: `{qmake} -query {key}` failed"
    );
    PathBuf::from(String::from_utf8_lossy(&output.stdout).trim())
}

/// The Qt resource compiler next to the selected `qmake` (never PATH's,
/// which may be Qt 5). Major version must be 6 (the bridge links Qt 6).
fn rcc_binary() -> PathBuf {
    let rcc = qmake_query("QT_HOST_LIBEXECS").join("rcc");
    let version = Command::new(&rcc)
        .arg("-version")
        .output()
        .unwrap_or_else(|_| panic!("bakajiten-qt: could not run `{}`", rcc.display()));
    let mut version_text = String::from_utf8_lossy(&version.stdout).into_owned()
        + &String::from_utf8_lossy(&version.stderr);
    version_text = version_text.trim().to_owned();
    let major = version_text
        .split_whitespace()
        .nth(1)
        .and_then(|number| number.split('.').next());
    assert!(
        version.status.success() && major == Some("6"),
        "bakajiten-qt: Qt rcc major version must be 6, got `{version_text}` from `{}`",
        rcc.display()
    );
    rcc
}

/// FNV-1a over the bundle bytes (stable for identical bundles).
fn bundle_hash(blob: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in blob {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

/// Compile `cpp/fontshim.cpp` (QFontDatabase script fallbacks).
fn build_font_shim() {
    const MODULES: [&str; 2] = ["Core", "Gui"];
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("cpp/fontshim.cpp");
    println!("cargo::rerun-if-changed={}", source.display());
    let qt = qtbridge_build_utils::qt_build::QtInstallation::default();
    let mut build = cc::Build::new();
    build.cpp(true).pic(true).file(&source);
    qt.configure_builder(&mut build);
    for dir in qt.include_dirs(MODULES, false) {
        build.include(dir);
    }
    build.compile("bakajiten_font_shim");
    qt.link_modules(MODULES);
}
