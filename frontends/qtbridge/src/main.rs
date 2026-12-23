//! bakajiten Qt Quick frontend over `qtbridge` (pure Rust, no C++).
//!
//! One-to-one port of `frontends/qt` (Widgets): the same screens and
//! behaviors — dictionary search row + results + article, floating
//! handwriting panel, kanji dialog, settings, dictionaries manager —
//! rebuilt as QML views over Rust backends. The backends call the
//! core crates (`dict`, `recognizer`) directly as Rust libraries:
//! no UniFFI/FFI modules, no C++ anywhere.
//!
//! Thin shell over the `bakajiten_qtbridge` library: every module
//! lives there (shared with the integration tests); this file only
//! prepares the app (`prepare_app` in the library), loads the QML
//! root from the resource bundle, and runs it. The Quick Controls
//! style defaults to Basic (the QML widgets carry their own themed
//! faces); `QT_QUICK_CONTROLS_STYLE` overrides.

use bakajiten_qtbridge::prepare_app;
use qtbridge::QApp;

fn main() {
    // Only the Basic style is shipped (statically linked builds
    // carry no other); the QML faces are themed in-tree anyway.
    if std::env::var_os("QT_QUICK_CONTROLS_STYLE").is_none() {
        // SAFETY: first statement of `main`, before any thread
        // (Qt, Rust runtime helpers) exists.
        unsafe { std::env::set_var("QT_QUICK_CONTROLS_STYLE", "Basic") };
    }
    let mut app = QApp::new();
    prepare_app(&mut app);
    app.load_qml_from_file("qrc:/qt/qml/bakajiten/qml/Main.qml")
        .run();
}
