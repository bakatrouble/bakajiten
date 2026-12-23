//! Library surface for the qtbridge frontend's pure logic.
//!
//! The binary (`main.rs`) owns the Qt application; this library
//! re-exports the modules so integration tests under
//! `tests/` can exercise the same files without running the app:
//! search tiering + shaping, persisted settings, artifact store,
//! icon tinting.

pub mod checksum;
pub mod data_backend;
pub mod dict_backend;
pub mod font_backend;
pub mod fonts;
pub mod icons;
pub mod ime;
pub mod kanji_backend;
pub mod model_fetch;
pub mod qml_bundle;
pub mod recognizer_backend;
pub mod search;
pub mod settings;
pub mod settings_backend;
pub mod shape_backend;
pub mod store;
pub mod live_search;
pub mod ui_state;
pub mod window_track;
pub mod update_backend;
pub mod words_backend;

use qtbridge::QApp;

/// App preparation shared by the binary and the offscreen probe
/// tests: QML resource bundle, debug font sidecar URL, backend
/// type registrations, import path. The Quick Controls style is
/// chosen in `main` (default Basic).
pub fn prepare_app(app: &mut QApp) {
    qml_bundle::register();
    app.register::<dict_backend::backend::DictionaryBackend>();
    app.register::<recognizer_backend::backend::RecognizerBackend>();
    app.register::<settings_backend::backend::SettingsBackend>();
    app.register::<shape_backend::backend::ShapeBackend>();
    app.register::<words_backend::backend::WordsBackend>();
    app.register::<data_backend::backend::DataBackend>();
    app.register::<kanji_backend::backend::KanjiBackend>();
    app.register::<ui_state::backend::UiState>();
    app.register::<update_backend::backend::UpdateBackend>();
    app.register::<font_backend::backend::FontBackend>();
    app.add_import_path("qrc:/qt/qml");
    // Parent of the vendored Shadcn module directory (the bundle
    // packs src/qml/** under /qt/qml/bakajiten/qml/).
    app.add_import_path("qrc:/qt/qml/bakajiten/qml");
}
