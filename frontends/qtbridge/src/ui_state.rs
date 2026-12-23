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
    use crate::live_search::LiveSearch;
    use qtbridge::QmlObject;
    use crate::window_track::{Vis, WindowTrack};

    #[derive(Default)]
    pub struct UiState {
        dictionaries: bool,
        settings: bool,
        kanji: bool,
        about: bool,
        about_qt: bool,
        track: WindowTrack,
        live: LiveSearch,
        raw: String,
        update_checks: bool,
        scheduler: bool,
        current_row: i32,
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

        qproperty!(
            "currentRow",
            Member = current_row,
            Notify = current_row_changed
        );
        /// Pick a result row (-1 clears).
        #[qslot]
        fn select_row(&mut self, row: i32) {
            let row = row.max(-1);
            if self.current_row != row {
                self.current_row = row;
                self.current_row_changed();
            }
        }
        /// Arrow-key step within `count` rows; returns the row.
        #[qslot]
        fn step_row(&mut self, delta: i32, count: i32) -> i32 {
            let next = self.current_row + delta;
            if next >= 0 && next < count {
                self.select_row(next);
            }
            self.current_row
        }
        #[qsignal]
        fn current_row_changed(&mut self);
        qproperty!("rawInput", Member = raw, Notify = raw_input_changed);
        /// The field text changed by the user: remember it and
        /// schedule the debounced `search_due` (200 ms, SearchStore parity).
        #[qslot]
        fn search_edited(&mut self, text: String, cursor: usize, japanese: bool) {
            let generation = self.live.edit(&text, cursor);
            self.raw = text;
            self.raw_input_changed();
            let handle = self.get_thread_handle();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(200));
                handle.invoke_mut(move |ui: &mut UiState| {
                    let pending = japanese && crate::ime::pending_at(&ui.live.raw.encode_utf16().collect::<Vec<u16>>(), ui.live.cursor);
                    if let Some(text) = ui.live.due(generation, pending).map(str::to_string) {
                        ui.search_due(text);
                    }
                });
            });
        }
        /// Enable or disable the background update checks (the first
        /// call starts the scheduler: 30 s after start, then hourly).
        #[qslot]
        fn set_update_checks(&mut self, enabled: bool) {
            self.update_checks = enabled;
            if std::mem::replace(&mut self.scheduler, true) {
                return;
            }
            let handle = self.get_thread_handle();
            std::thread::spawn(move || {
                let mut wait = 30;
                loop {
                    std::thread::sleep(std::time::Duration::from_secs(wait));
                    wait = 3600;
                    handle.invoke_mut(|ui: &mut UiState| {
                        if ui.update_checks {
                            ui.update_check_due();
                        }
                    });
                }
            });
        }
        #[qsignal]
        fn update_check_due(&mut self);
        /// Programmatic buffer sync (clear, picks, links): no debounce.
        #[qslot]
        fn search_set(&mut self, text: String) {
            self.live.set(&text);
            self.raw = text;
            self.raw_input_changed();
        }
        #[qsignal]
        fn raw_input_changed(&mut self);
        /// The debounce elapsed: run this search.
        #[qsignal]
        fn search_due(&mut self, text: String);

        /// Remembered windowed width / height / maximized flag.
        #[qslot]
        fn window_state(&self) -> Vec<i32> {
            vec![self.track.width, self.track.height, i32::from(self.track.maximized)]
        }
        /// Seed the remembered state (startup, from settings).
        #[qslot]
        fn window_restore(&mut self, w: i32, h: i32, maximized: bool) {
            self.track = WindowTrack::new(w, h, maximized);
        }
        /// The window was resized; `vis`: 0 windowed, 1 maximized, 2 other.
        #[qslot]
        fn window_resized(&mut self, w: i32, h: i32, vis: i32) {
            self.track.resized(w, h, vis_of(vis));
        }
        /// Visibility changed; emits `window_resize_to` when leaving
        /// maximized state.
        #[qslot]
        fn window_visibility(&mut self, vis: i32) {
            if let Some((w, h)) = self.track.visibility(vis_of(vis)) {
                self.window_resize_to(w, h);
            }
        }
        /// Accept the pending size; returns [w, h, maximized] to save.
        #[qslot]
        fn window_commit(&mut self) -> Vec<i32> {
            self.track.commit();
            self.window_state()
        }
        #[qsignal]
        fn window_resize_to(&mut self, w: i32, h: i32);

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

    fn vis_of(v: i32) -> Vis {
        match v {
            0 => Vis::Windowed,
            1 => Vis::Maximized,
            _ => Vis::Other,
        }
    }
}
