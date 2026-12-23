//! Words-tab table backend (QML `WordsBackend`).
//!
//! Word entries containing one kanji (kanji dialog Words tab),
//! served as a `QTableModel` of record indices. Rows shape lazily
//! through `ShapeBackend` like the main table, so the Words tab
//! reuses the shared results table one-to-one.

use qtbridge::qobject;

use qtbridge::QModelItem;

/// One word row: the record index; the shared table shapes it.
/// Carries the same roles as `ResultRow` (empty chain here) so the
/// shared `ResultsTable` delegate bindings resolve identically.
#[derive(Clone, Default, QModelItem)]
pub struct WordRow {
    pub idx: i32,
    pub deinflected: bool,
    pub inflection: String,
    pub matched: String,
}

#[qobject(Base = QTableModel)]
pub mod backend {
    use super::WordRow;
    use crate::search::{decode, meaning_of, search_middle};
    use crate::store::store;
    use qtbridge::{QTableModel, QTableModelBase};

    #[derive(Default)]
    pub struct WordsBackend {
        rows: Vec<WordRow>,
        scope_index: i32,
    }

    impl QTableModel for WordsBackend {
        type Item = super::WordRow;

        fn row_count(&self) -> usize {
            self.rows.len()
        }

        fn column_count(&self) -> usize {
            3
        }

        fn get(&self, index: (usize, usize)) -> Option<&WordRow> {
            (index.1 < 3).then(|| self.rows.get(index.0)).flatten()
        }

        fn push_row_unnotified(&mut self, values: &[WordRow]) {
            self.rows.extend(values.iter().cloned());
        }

        fn remove_row_unnotified(&mut self, index: usize) -> Vec<WordRow> {
            if index < self.rows.len() {
                vec![self.rows.remove(index)]
            } else {
                Vec::new()
            }
        }

        fn reset_unnotified(&mut self) {}
    }

    impl WordsBackend {
        /// Reload rows for one kanji (`cap` relevance-ranked hits).
        #[qslot]
        fn load(&mut self, ch: String, cap: u32, scope: i32) {
            let dict = store()
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .scope(scope.clamp(0, 2) as usize);
            let Some(dict) = dict else {
                self.rows.clear();
                self.reset();
                return;
            };
            let mut chars = ch.chars();
            let (Some(first), None) = (chars.next(), chars.next()) else {
                self.rows.clear();
                self.reset();
                return;
            };
            let view = dict.view();
            let blob = dict.blob();
            let rows: Vec<WordRow> = search_middle(view, blob, first, cap as usize)
                .into_iter()
                .map(|idx| WordRow {
                    idx: idx as i32,
                    deinflected: false,
                    inflection: String::new(),
                    matched: String::new(),
                })
                .collect();
            self.rows = rows;
            self.scope_index = scope.clamp(0, 2);
            self.reset();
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
            let pref = crate::settings::Settings::load().reading;
            match col {
                1 => crate::search::display_reading(
                    &crate::search::prefer_reb(view, &entry, "", crate::search::SearchMode::Exact),
                    &pref,
                ),
                2 => meaning_of(view, &entry),
                _ => crate::search::heading_of(view, &entry).to_string(),
            }
        }
    }
}
