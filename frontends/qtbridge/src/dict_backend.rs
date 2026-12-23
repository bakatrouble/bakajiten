//! Dictionary search backend (QML `DictionaryBackend` list model).
//!
//! One-to-one port of `DictionaryWidget` + `DictionaryModel` +
//! `SearchStore` + `KanaInput` (`frontends/qt/src/`), built on the
//! native [`crate::search`] tiering over `dict::gloss`: search-row
//! state (affix toggles, Japanese/meaning mode, scope combo), live +
//! submit search, row shaping, and incremental romaji→kana conversion.

use qtbridge::qobject;

use qtbridge::QModelItem;

pub mod article;
mod build;
pub mod ime_result;
pub mod ruby_span;
pub mod run;
pub mod segment;
pub mod sense;

#[derive(Clone, Default, QModelItem)]
pub struct ResultRow {
    pub idx: i32,
    pub deinflected: bool,
    pub inflection: String,
    pub matched: String,
}

#[qobject(Base = QTableModel)]
pub mod backend {
    use qtbridge::{QTableModel, QTableModelBase};

    use super::ResultRow;
    use crate::search::{SearchMode, decode};
    use crate::settings::Memorized;
    use crate::store::store;
    pub struct DictionaryBackend {
        rows: Vec<ResultRow>,
        query: String,
        scope_index: i32,
        japanese: bool,
        /// Widgets default: prefix on, suffix off (substring needs both).
        prefix_on: bool,
        suffix_on: bool,
        status_text: String,
        col_width_0: i32,
        col_width_1: i32,
        dark_theme: bool,
        /// Headless IME self-test (BAKAJITEN_SELFTEST=1): drives the
        /// real keystroke path and reports into the window title.
        /// Always false unless the env var is set.
        selftest: bool,
    }

    impl Default for DictionaryBackend {
        fn default() -> Self {
            Self {
                rows: Vec::new(),
                query: String::new(),
                scope_index: 0,
                japanese: true,
                prefix_on: true,
                suffix_on: false,
                status_text: String::new(),
                col_width_0: Memorized::load().col0 as i32,
                col_width_1: Memorized::load().col1 as i32,
                dark_theme: true,
                selftest: std::env::var("BAKAJITEN_SELFTEST").is_ok(),
            }
        }
    }

    impl QTableModel for DictionaryBackend {
        type Item = super::ResultRow;

        fn row_count(&self) -> usize {
            self.rows.len()
        }

        fn column_count(&self) -> usize {
            3
        }

        fn get(&self, index: (usize, usize)) -> Option<&super::ResultRow> {
            (index.1 < 3).then(|| self.rows.get(index.0)).flatten()
        }

        fn push_row_unnotified(&mut self, values: &[super::ResultRow]) {
            self.rows.extend(values.iter().cloned());
        }

        fn remove_row_unnotified(&mut self, index: usize) -> Vec<super::ResultRow> {
            if index < self.rows.len() {
                vec![self.rows.remove(index)]
            } else {
                Vec::new()
            }
        }

        fn reset_unnotified(&mut self) {}
    }

    impl DictionaryBackend {
        qproperty!(
            "query",
            Member = query,
            Write = set_query,
            Notify = query_changed
        );
        qproperty!(
            "scopeIndex",
            Member = scope_index,
            Write = set_scope_index,
            Notify = scope_index_changed
        );
        qproperty!(
            "japanese",
            Member = japanese,
            Write = set_japanese,
            Notify = japanese_changed
        );
        qproperty!(
            "prefixOn",
            Member = prefix_on,
            Write = set_prefix_on,
            Notify = prefix_on_changed
        );
        qproperty!(
            "suffixOn",
            Member = suffix_on,
            Write = set_suffix_on,
            Notify = suffix_on_changed
        );
        qproperty!(
            "statusText",
            Member = status_text,
            Write = set_status_text,
            Notify = status_text_changed
        );
        qproperty!("selftest", Member = selftest, Notify = selftest_changed);
        qproperty!(
            "colWidth0",
            Member = col_width_0,
            Write = set_col_width_0,
            Notify = col_width_changed
        );
        qproperty!(
            "colWidth1",
            Member = col_width_1,
            Write = set_col_width_1,
            Notify = col_width_changed
        );
        qproperty!(
            "darkTheme",
            Member = dark_theme,
            Write = set_dark_theme,
            Notify = dark_theme_changed
        );

        fn set_query(&mut self, v: String) {
            self.query = v;
            self.query_changed();
        }
        fn set_scope_index(&mut self, v: i32) {
            self.scope_index = v.clamp(0, 2);
            self.scope_index_changed();
        }
        fn set_japanese(&mut self, v: bool) {
            self.japanese = v;
            self.japanese_changed();
        }
        fn set_prefix_on(&mut self, v: bool) {
            self.prefix_on = v;
            self.prefix_on_changed();
        }
        fn set_suffix_on(&mut self, v: bool) {
            self.suffix_on = v;
            self.suffix_on_changed();
        }
        fn set_status_text(&mut self, v: String) {
            self.status_text = v;
            self.status_text_changed();
        }
        fn set_col_width_0(&mut self, v: i32) {
            self.col_width_0 = v.max(40);
            self.col_width_changed();
        }
        fn set_col_width_1(&mut self, v: i32) {
            self.col_width_1 = v.max(40);
            self.col_width_changed();
        }
        /// Persist header-dragged widths (memorized state parity).
        #[qslot]
        fn save_col_widths(&mut self) {
            let mut mem = Memorized::load();
            mem.col0 = self.col_width_0.max(40) as u32;
            mem.col1 = self.col_width_1.max(40) as u32;
            mem.save();
        }
        /// Remembered main window state: [width, height, maximized].
        #[qslot]
        fn window_state(&self) -> Vec<i32> {
            let mem = Memorized::load();
            vec![mem.win_w as i32, mem.win_h as i32, i32::from(mem.win_max)]
        }
        /// Persist the windowed size and maximized flag on exit.
        #[qslot]
        fn save_window_state(&self, width: i32, height: i32, maximized: bool) {
            Memorized::save_window(width.max(0) as u32, height.max(0) as u32, maximized);
        }
        fn set_dark_theme(&mut self, v: bool) {
            self.dark_theme = v;
            self.dark_theme_changed();
        }

        /// Build-time Qt version (build.rs qmake query), for the
        /// About Qt dialog; Qt6 QML has no qVersion API.
        #[qslot]
        fn qt_version(&self) -> String {
            env!("BAKAJITEN_QT_VERSION").to_string()
        }

        #[qsignal]
        fn query_changed(&mut self);
        #[qsignal]
        fn scope_index_changed(&mut self);
        #[qsignal]
        fn japanese_changed(&mut self);
        #[qsignal]
        fn prefix_on_changed(&mut self);
        #[qsignal]
        fn suffix_on_changed(&mut self);
        #[qsignal]
        fn status_text_changed(&mut self);
        #[qsignal]
        fn selftest_changed(&mut self);
        #[qsignal]
        fn col_width_changed(&mut self);
        #[qsignal]
        fn dark_theme_changed(&mut self);

        fn mode(&self) -> SearchMode {
            super::build::mode_of(self.prefix_on, self.suffix_on)
        }

        fn run_search(&mut self, query: String) {
            let (rows, status) = super::build::execute_search(
                self.scope_index,
                self.japanese,
                self.prefix_on,
                self.suffix_on,
                &query,
            );
            self.rows = rows;
            self.reset();
            self.set_status_text(status);
        }

        /// Submit search (Enter): mirrors `DictionaryWidget` submit.
        /// Japanese mode searches the kana conversion of the raw
        /// buffer (`KanaInput::searchText` parity); meaning mode
        /// searches the text verbatim.
        #[qslot]
        fn submit_search(&mut self, text: String) {
            let raw = text.trim().to_string();
            let Some(query) = super::build::search_query(&raw, self.japanese) else {
                // Mid-composition: never search (batch conversion
                // would misread the pending tail); the settling
                // keystroke resubmits through the debounce.
                return;
            };
            self.set_query(query.clone());
            if query.is_empty() {
                self.run_search(query);
                return;
            }
            self.run_search(query);
        }

        /// Switch Japanese/meaning mode (clears the field, like the Widgets UI).
        #[qslot]
        fn set_mode(&mut self, japanese: bool) {
            self.set_japanese(japanese);
            self.set_query(String::new());
            self.run_search(String::new());
        }

        /// Switch scope combo (English/Names/Kokugo): one dictionary at a time.
        #[qslot]
        fn set_scope(&mut self, index: i32) {
            self.set_scope_index(index);
            self.set_query(String::new());
            self.run_search(String::new());
        }

        /// Plain cell text for window-level kanji hover
        /// (`DictionaryTable::kanjiAt` parity): heading, reading,
        /// or joined glosses — no HTML, so the hover controller can
        /// measure the character under the cursor. Heading/reading
        /// follow the display script option like the article.
        #[qslot]
        fn hover_text(&self, row: i32, col: i32) -> String {
            let dict = store()
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .scope(self.scope_index.clamp(0, 2) as usize);
            let (Some(dict), Some(hit)) = (dict, self.rows.get(row.max(0) as usize)) else {
                return String::new();
            };
            let view = dict.view();
            let blob = dict.blob();
            let Some(entry) = decode(view, blob, hit.idx as usize) else {
                return String::new();
            };
            super::build::cell_text(view, &entry, &self.query, self.mode(), col)
        }

        /// Full article QObject for one row (right pane renders
        /// it). Empty (heading "") when the row does not resolve.
        #[qslot]
        fn article_for(
            &self,
            row: usize,
        ) -> std::rc::Rc<std::cell::RefCell<super::article::Article>> {
            let empty =
                || std::rc::Rc::new(std::cell::RefCell::new(super::article::Article::default()));
            let dict = store()
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .scope(self.scope_index.clamp(0, 2) as usize);
            let (Some(dict), Some(hit)) = (dict, self.rows.get(row)) else {
                return empty();
            };
            let view = dict.view();
            let blob = dict.blob();
            let Some(entry) = decode(view, blob, hit.idx as usize) else {
                return empty();
            };
            super::build::article_rc(view, &entry, &self.query, self.mode())
        }

        /// Incremental romaji→kana display for the search field.
        #[qslot]
        fn convert_display(&self, raw: String) -> String {
            dict::kana::convert::display(&raw)
        }

        #[qslot]
        fn has_pending(&self, raw: String) -> bool {
            dict::kana::convert::has_pending_tail(&raw)
        }

        /// Cursor-anchored keystroke step (KanaInput parity): converts
        /// only the run at the cursor, swallows non-convertible keys
        /// while a mora is pending, leaves the rest native.
        #[qslot]
        fn ime_key(
            &self,
            text: String,
            cursor: usize,
            key: String,
        ) -> std::rc::Rc<std::cell::RefCell<super::ime_result::ImeResult>> {
            super::build::ime_key_rc(&text, cursor, &key)
        }

        /// Selection replacement entry: drop-then-type at the drop
        /// point (Backspace deletes natively in QML, so the field
        /// only calls this for convertible keys).
        #[qslot]
        fn ime_replace(
            &self,
            text: String,
            start: usize,
            end: usize,
            cursor: usize,
            key: String,
        ) -> std::rc::Rc<std::cell::RefCell<super::ime_result::ImeResult>> {
            super::build::ime_replace_rc(&text, start, end, cursor, &key)
        }

        /// Modal gate probe for the cursor at rest (clicks, Enter,
        /// debounced search): true while the run there is pending.
        #[qslot]
        fn ime_pending_at(&self, text: String, cursor: usize) -> bool {
            super::build::pending_at(&text, cursor)
        }
    }
}
