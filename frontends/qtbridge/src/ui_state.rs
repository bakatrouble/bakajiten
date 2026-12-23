//! Dialog visibility, owned by Rust (QML `UiState`).
//!
//! QML is a display layer: the flags are read-only there, and a view
//! asks for a change through `open_dialog` / `close_dialog`; the popup
//! follows the `dialog_changed` signal (see `UiDialog.qml`). Popups
//! never close themselves. Set `BAKAJITEN_UI_TRACE=1` to log each
//! change with its new value.

use qtbridge::qobject;

/// Store `new` in `slot`; `true` when the value changed. Traces under
/// `BAKAJITEN_UI_TRACE` so a dialog that opens by itself is attributable.
pub fn change(slot: &mut bool, new: bool, name: &str) -> bool {
    if *slot == new {
        return false;
    }
    *slot = new;
    if std::env::var_os("BAKAJITEN_UI_TRACE").is_some() {
        eprintln!("ui-state: {name} open={new}");
    }
    true
}

#[qobject]
pub mod backend {
    #[derive(Default)]
    pub struct UiState {
        dictionaries: bool,
        settings: bool,
        kanji: bool,
        about: bool,
        about_qt: bool,
    }

    impl UiState {
        qproperty!(
            "dictionariesOpen",
            Member = dictionaries,
            Notify = dictionaries_changed
        );
        qproperty!(
            "settingsOpen",
            Member = settings,
            Notify = settings_changed
        );
        qproperty!(
            "kanjiOpen",
            Member = kanji,
            Notify = kanji_changed
        );
        qproperty!(
            "aboutOpen",
            Member = about,
            Notify = about_changed
        );
        qproperty!(
            "aboutQtOpen",
            Member = about_qt,
            Notify = about_qt_changed
        );

        fn set_dictionaries(&mut self, v: bool) {
            if super::change(&mut self.dictionaries, v, "dictionaries") {
                self.dictionaries_changed();
                self.dialog_changed(String::from("dictionaries"));
            }
        }
        fn set_settings(&mut self, v: bool) {
            if super::change(&mut self.settings, v, "settings") {
                self.settings_changed();
                self.dialog_changed(String::from("settings"));
            }
        }
        fn set_kanji(&mut self, v: bool) {
            if super::change(&mut self.kanji, v, "kanji") {
                self.kanji_changed();
                self.dialog_changed(String::from("kanji"));
            }
        }
        fn set_about(&mut self, v: bool) {
            if super::change(&mut self.about, v, "about") {
                self.about_changed();
                self.dialog_changed(String::from("about"));
            }
        }
        fn set_about_qt(&mut self, v: bool) {
            if super::change(&mut self.about_qt, v, "about_qt") {
                self.about_qt_changed();
                self.dialog_changed(String::from("aboutQt"));
            }
        }

        /// Any dialog flag changed; carries its name (see `UiDialog.qml`).
        #[qsignal]
        fn dialog_changed(&mut self, name: String);
        /// Ask for a dialog (`dictionaries`, `settings`, `kanji`,
        /// `about`, `aboutQt`) to open.
        #[qslot]
        fn open_dialog(&mut self, name: String) {
            self.set_open(&name, true);
        }

        /// Ask for a dialog to close.
        #[qslot]
        fn close_dialog(&mut self, name: String) {
            self.set_open(&name, false);
        }

        fn set_open(&mut self, name: &str, open: bool) {
            match name {
                "dictionaries" => self.set_dictionaries(open),
                "settings" => self.set_settings(open),
                "kanji" => self.set_kanji(open),
                "about" => self.set_about(open),
                "aboutQt" => self.set_about_qt(open),
                _ => {}
            }
        }

        #[qsignal]
        fn dictionaries_changed(&mut self);
        #[qsignal]
        fn settings_changed(&mut self);
        #[qsignal]
        fn kanji_changed(&mut self);
        #[qsignal]
        fn about_changed(&mut self);
        #[qsignal]
        fn about_qt_changed(&mut self);
    }
}
