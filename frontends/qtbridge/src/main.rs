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
//! root from the resource bundle, and runs it. No Quick Controls
//! style is forced: the QML widgets carry their own themed faces.

use bakajiten_qtbridge::prepare_app;
use qtbridge::QApp;

fn main() {
    let mut app = QApp::new();
    prepare_app(&mut app);
    app.load_qml_from_file("qrc:/qt/qml/bakajiten/qml/Main.qml")
        .run();
}
