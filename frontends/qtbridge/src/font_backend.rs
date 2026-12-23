//! Font picker backend (QML `FontBackend`): the downloadable
//! fonts of `fonts.rs` as a list model, with per-row download
//! progress, remove, and the persisted selection. Selecting a
//! font applies immediately (no Apply step); QML registers every
//! installed file with a `FontLoader`, so non-selected fonts
//! still serve as glyph fallbacks (e.g. Hangul).

use qtbridge::{QModelItem, qobject};

#[derive(Clone, Default, QModelItem)]
pub struct FontRow {
    pub id: String,
    pub label: String,
    pub note: String,
    pub license: String,
    pub family: String,
    /// `file://` URL when installed, else empty.
    pub url: String,
    pub size: u64,
    pub progress: i32,
    pub installed: bool,
    pub busy: bool,
    pub selected: bool,
}

#[qobject(Base = QListModel)]
pub mod backend {
    use qtbridge::{QListModel, QListModelBase, QmlObject};

    use super::FontRow;
    use crate::fonts::{self, FONTS};
    use crate::settings::Settings;

    #[derive(Default)]
    pub struct FontBackend {
        rows: Vec<FontRow>,
        selected_family: String,
        system_family: String,
        latin_family: String,
        info_text: String,
    }

    impl QListModel for FontBackend {
        type Item = FontRow;

        fn len(&self) -> usize {
            self.rows.len()
        }

        fn get(&self, index: usize) -> Option<&FontRow> {
            self.rows.get(index)
        }

        fn push_unnotified(&mut self, value: FontRow) {
            self.rows.push(value);
        }

        fn remove_unnotified(&mut self, index: usize) -> FontRow {
            self.rows.remove(index)
        }

        fn reset_unnotified(&mut self) {}
    }

    impl FontBackend {
        qproperty!(
            "selectedFamily",
            Member = selected_family,
            Notify = selected_family_changed
        );
        // Family picked from the system fonts ("" = none).
        qproperty!("systemFamily", Member = system_family, Notify = system_family_changed);
        // Primary (Latin) UI family ("" = built-in default).
        qproperty!("latinFamily", Member = latin_family, Notify = latin_family_changed);
        qproperty!("infoText", Member = info_text, Notify = info_text_changed);

        #[qsignal]
        fn selected_family_changed(&mut self);

        #[qsignal]
        fn system_family_changed(&mut self);

        #[qsignal]
        fn latin_family_changed(&mut self);

        #[qsignal]
        fn info_text_changed(&mut self);

        fn set_info(&mut self, text: String) {
            self.info_text = text;
            self.info_text_changed();
        }

        /// Rebuild rows from the catalog, disk and stored
        /// selection; in-flight downloads keep their bars.
        #[qslot]
        fn refresh(&mut self) {
            let chosen = Settings::load().font;
            let system = chosen
                .strip_prefix(fonts::SYSTEM_PREFIX)
                .map(|f| f.trim().to_string())
                .unwrap_or_default();
            let old: Vec<(String, i32)> = self
                .rows
                .iter()
                .filter(|r| r.busy)
                .map(|r| (r.id.clone(), r.progress))
                .collect();
            self.rows = FONTS
                .iter()
                .map(|f| {
                    let installed = fonts::is_installed(f);
                    let busy = old.iter().find(|(id, _)| id == f.id);
                    FontRow {
                        id: f.id.to_string(),
                        label: f.label.to_string(),
                        note: f.note.to_string(),
                        license: f.license.to_string(),
                        family: f.family.to_string(),
                        url: if installed { fonts::file_url(f) } else { String::new() },
                        size: f.size,
                        progress: busy.map_or(if installed { 100 } else { 0 }, |b| b.1),
                        installed,
                        busy: busy.is_some(),
                        selected: installed && chosen == f.id && system.is_empty(),
                    }
                })
                .collect();
            self.reset();
            let family = if system.is_empty() {
                self.rows
                    .iter()
                    .find(|r| r.selected)
                    .map(|r| r.family.clone())
                    .unwrap_or_default()
            } else {
                system.clone()
            };
            let effective = if system.is_empty() {
                self.rows
                    .iter()
                    .find(|r| r.selected)
                    .map(|r| r.id.clone())
                    .unwrap_or_default()
            } else {
                chosen.clone()
            };
            fonts::apply_fallbacks(&effective);
            if system != self.system_family {
                self.system_family = system;
                self.system_family_changed();
            }
            let latin = Settings::load().latin_font;
            if latin != self.latin_family {
                self.latin_family = latin;
                self.latin_family_changed();
            }
            if family != self.selected_family {
                self.selected_family = family;
                self.selected_family_changed();
            }
        }

        /// Re-install the script fallbacks (QML calls this once a
        /// `FontLoader` registered its file: Qt resolves fallback
        /// families lazily, so late registration needs a re-apply).
        #[qslot]
        fn reapply_fallbacks(&mut self) {
            let chosen = Settings::load().font;
            let effective = if chosen.starts_with(fonts::SYSTEM_PREFIX) {
                chosen
            } else {
                self.rows
                    .iter()
                    .find(|r| r.selected)
                    .map_or(String::new(), |r| r.id.clone())
            };
            fonts::apply_fallbacks(&effective);
        }

        /// Persist and apply a selection ("" = system fonts).
        #[qslot]
        fn select(&mut self, id: String) {
            if !id.is_empty() && fonts::find(&id).is_none_or(|f| !fonts::is_installed(f)) {
                return;
            }
            let mut stored = Settings::load();
            stored.font = id;
            stored.save();
            self.refresh();
        }

        /// System families that cover Japanese, for the picker.
        #[qslot]
        fn japanese_families(&self) -> Vec<String> {
            fonts::japanese_families()
        }

        /// Every installed family, for the primary-font picker.
        #[qslot]
        fn all_families(&self) -> Vec<String> {
            fonts::all_families()
        }

        /// Persist the primary (Latin) UI family ("" = default).
        #[qslot]
        fn select_latin(&mut self, family: String) {
            let mut stored = Settings::load();
            stored.latin_font = family.trim().to_string();
            stored.save();
            self.refresh();
        }

        /// Pick an installed system family ("" = none).
        #[qslot]
        fn select_system(&mut self, family: String) {
            let family = family.trim();
            let mut stored = Settings::load();
            stored.font = if family.is_empty() {
                String::new()
            } else {
                format!("{}{family}", fonts::SYSTEM_PREFIX)
            };
            stored.save();
            self.refresh();
        }

        #[qslot]
        fn download(&mut self, id: String) {
            let Some(spec) = fonts::find(&id) else {
                return;
            };
            if self.rows.iter().any(|r| r.busy && r.id == id) {
                return;
            }
            self.set_row(&id, |r| {
                r.busy = true;
                r.progress = 0;
            });
            self.set_info(format!("Downloading {}…", spec.label));
            let handle = self.get_thread_handle();
            let progress = self.get_thread_handle();
            std::thread::spawn(move || {
                let mut last = -1;
                let result = fonts::download(spec, move |got, total| {
                    let pct = (got.saturating_mul(100) / total.max(1)).min(100) as i32;
                    if pct == last {
                        return;
                    }
                    last = pct;
                    progress.invoke_mut(move |b: &mut FontBackend| {
                        b.set_row(spec.id, |r| r.progress = pct);
                    });
                });
                handle.invoke_mut(move |b: &mut FontBackend| {
                    b.set_row(spec.id, |r| r.busy = false);
                    match result {
                        Ok(()) => {
                            // First font installed becomes the choice.
                            if Settings::load().font.is_empty() {
                                let mut stored = Settings::load();
                                stored.font = spec.id.to_string();
                                stored.save();
                            }
                            b.set_info(format!("{} installed.", spec.label));
                        }
                        Err(e) => b.set_info(format!("Download failed: {e}")),
                    }
                    b.refresh();
                });
            });
        }

        #[qslot]
        fn remove(&mut self, id: String) {
            let Some(spec) = fonts::find(&id) else {
                return;
            };
            let _ = std::fs::remove_file(fonts::path_of(spec));
            let mut stored = Settings::load();
            if stored.font == id {
                stored.font.clear();
                stored.save();
            }
            self.refresh();
        }

        /// Update one row in place and notify the view.
        fn set_row(&mut self, id: &str, edit: impl FnOnce(&mut FontRow)) {
            if let Some(row) = self.rows.iter_mut().find(|r| r.id == id) {
                edit(row);
                self.reset();
            }
        }
    }
}
