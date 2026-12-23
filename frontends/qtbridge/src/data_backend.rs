//! Dictionaries dialog backend (QML `DataBackend`).
//!
//! One-to-one port of `DictionaryManagerDialog` + `DataChecker` +
//! `DataDownloader` (`frontends/qt/src/ui/data/` + `core/data/`),
//! built on the native `dict::gloss` / `dict::kanji` readers:
//! Required section (English/Kanji/Japanese handwriting) +
//! Optional section (Names/Kokugo), per-file status with packed
//! versions, remote-manifest check, `.bin.gz` download (unpacked
//! like the Widgets zlib path), remove. Nothing downloads
//! without a click, like the Widgets UI. The handwriting pack
//! rides the recognizer's model store (`model_fetch`): a second
//! downloader for the same row semantics, no Remove offered.

use crate::store::{OPTIONAL_FILES, REQUIRED_FILES, data_dir, data_file, display_name};

pub mod fetch;
mod row;
mod status;

pub use row::DataRow;

use qtbridge::qobject;

#[qobject(Base = QListModel)]
pub mod backend {
    use qtbridge::QmlObject;
    use qtbridge::{QListModel, QListModelBase};

    use super::fetch::{fetch_text, parse_manifest};
    use super::row::{DataRow, RELEASE_BASE, model_root};

    mod downloads;
    mod handwriting;
    use super::status::file_state;
    #[derive(Default)]
    pub struct DataBackend {
        rows: Vec<DataRow>,
        info_text: String,
        required_missing: bool,
        handwriting_busy: bool,
        bulk_busy: bool,
        busy_files: std::collections::HashMap<String, i32>,
        has_updates: bool,
        downloads_busy: bool,
        required_total: u64,
        required_total_known: bool,
        update_total: u64,
        update_total_known: bool,
        manifest_sizes: std::collections::HashMap<String, u64>,
        manifest_sums: std::collections::HashMap<String, String>,
        remote_versions: std::collections::HashMap<String, String>,
        store_reload_attempted: bool,
        dirty_dicts: Vec<String>,
    }

    impl QListModel for DataBackend {
        type Item = DataRow;

        fn len(&self) -> usize {
            self.rows.len()
        }

        fn get(&self, index: usize) -> Option<&DataRow> {
            self.rows.get(index)
        }

        fn push_unnotified(&mut self, value: DataRow) {
            self.rows.push(value);
        }

        fn remove_unnotified(&mut self, index: usize) -> DataRow {
            self.rows.remove(index)
        }

        fn reset_unnotified(&mut self) {}
    }

    impl DataBackend {
        qproperty!(
            "infoText",
            Member = info_text,
            Write = set_info_text,
            Notify = info_text_changed
        );

        fn set_info_text(&mut self, v: String) {
            self.info_text = v;
            self.info_text_changed();
        }

        // Read-only footer state (C++ bulk-button parity), kept
        // in sync by sync_footer_state(): requiredMissing gates
        // closing; hasUpdates/downloadsBusy drive visibility and
        // enabled state; the totals are raw gz bytes (known only
        // when every pending/stale size came from the manifest).
        // QML composes the button texts from these values.
        qproperty!("requiredMissing", Member = required_missing, Notify = required_missing_changed);
        qproperty!("hasUpdates", Member = has_updates, Notify = has_updates_changed);
        qproperty!("downloadsBusy", Member = downloads_busy, Notify = downloads_busy_changed);
        qproperty!("requiredTotalBytes", Member = required_total, Notify = required_total_bytes_changed);
        qproperty!("requiredTotalKnown", Member = required_total_known, Notify = required_total_known_changed);
        qproperty!("updateTotalBytes", Member = update_total, Notify = update_total_bytes_changed);
        qproperty!("updateTotalKnown", Member = update_total_known, Notify = update_total_known_changed);

        fn sync_footer_state(&mut self) {
            self.has_updates = self.rows.iter().any(|r| !r.update_version.is_empty());
            self.downloads_busy = !self.busy_files.is_empty() || self.handwriting_busy;
            let required = self.pending_total(false);
            self.required_total_known = required.is_some();
            self.required_total = required.unwrap_or(0);
            let update = self.pending_total(true);
            self.update_total_known = update.is_some();
            self.update_total = update.unwrap_or(0);
            self.has_updates_changed();
            self.downloads_busy_changed();
            self.required_total_bytes_changed();
            self.required_total_known_changed();
            self.update_total_bytes_changed();
            self.update_total_known_changed();
        }

        #[qsignal]
        fn info_text_changed(&mut self);

        #[qsignal]
        fn required_missing_changed(&mut self);

        #[qsignal]
        fn has_updates_changed(&mut self);

        #[qsignal]
        fn downloads_busy_changed(&mut self);

        #[qsignal]
        fn required_total_bytes_changed(&mut self);

        #[qsignal]
        fn required_total_known_changed(&mut self);

        #[qsignal]
        fn update_total_bytes_changed(&mut self);

        #[qsignal]
        fn update_total_known_changed(&mut self);

        #[qsignal]
        fn row_progress(&mut self, index: i32, done: u64, total: u64);

        /// Rebuild rows (dialog open / after download/remove).
        /// Manifest sizes and stale markers learned by
        /// `apply_remote` carry over (recomputed against the
        /// freshly read local versions).
        #[qslot]
        fn refresh(&mut self) {
            let sizes: std::collections::HashMap<String, u64> = self
                .rows
                .iter()
                .map(|r| (r.file.clone(), r.size))
                .collect();
            let mut rows = Vec::new();
            for file in super::REQUIRED_FILES
                .iter()
                .chain(super::OPTIONAL_FILES.iter())
            {
                let (present, version, local_size) = file_state(file);
                let update_version = if present {
                    self.remote_versions
                        .get(*file)
                        .filter(|want| !want.is_empty() && !version.contains(want.as_str()))
                        .cloned()
                        .unwrap_or_default()
                } else {
                    String::new()
                };
                rows.push(DataRow {
                    file: file.to_string(),
                    label: super::display_name(file).to_string(),
                    version,
                    update_version,
                    size: sizes.get(*file).copied().unwrap_or(0),
                    local_size,
                    progress: if present { 100 } else { 0 },
                    present,
                    optional: super::OPTIONAL_FILES.contains(file),
                    busy: false,
                });
                if *file == "kanji.bin" {
                    rows.push(self.handwriting_row());
                }
            }
            // In-flight downloads keep their busy bars across
            // rebuilds (parallel singles / bulk transfers).
            for row in &mut rows {
                if let Some(progress) = self.busy_files.get(&row.file) {
                    row.busy = true;
                    row.progress = *progress;
                }
            }
            self.rows = rows;
            self.reset();
            let missing = self
                .rows
                .iter()
                .filter(|r| !r.present && !r.optional)
                .count();
            self.required_missing = missing > 0;
            self.required_missing_changed();
            self.sync_footer_state();
            self.set_info_text(if missing == 0 {
                String::from("All required dictionaries are ready.")
            } else {
                format!(
                    "{missing} required file{} missing.",
                    if missing == 1 { "" } else { "s" }
                )
            });
            self.maybe_reload_store();
        }

        /// Check the remote manifest for updates without freezing
        /// the UI: the fetch runs on a worker thread and the result
        /// marshals back onto the Qt thread (host_monitor pattern).
        #[qslot]
        fn check_remote(&mut self) {
            self.set_info_text("Checking for updates…".to_string());
            let handle = self.get_thread_handle();
            std::thread::spawn(move || {
                let manifest = fetch_text(&format!("{RELEASE_BASE}/manifest.json"));
                handle.invoke_mut(move |backend: &mut DataBackend| {
                    backend.apply_remote(manifest);
                });
            });
        }

        fn apply_remote(&mut self, manifest: Result<String, String>) {
            let text = match manifest {
                Ok(text) => text,
                Err(e) => {
                    self.set_info_text(format!("Check failed: {e}"));
                    return;
                }
            };
            let Some(remote) = parse_manifest(&text) else {
                self.set_info_text(String::from("Check failed: bad manifest"));
                return;
            };
            if remote.is_empty() {
                self.set_info_text(String::from("Check failed: bad manifest"));
                return;
            }
            let mut stale = 0;
            for row in &mut self.rows {
                let Some(entry) = remote.get(&row.file) else {
                    continue;
                };
                let want = &entry.version;
                entry.record(&row.file, &mut self.manifest_sizes, &mut self.manifest_sums);
                row.size = if entry.gz > 0 { entry.gz } else { row.size };
                if !want.is_empty() {
                    self.remote_versions.insert(row.file.clone(), want.clone());
                }
                row.update_version = if row.present
                    && !want.is_empty()
                    && !row.version.contains(want.as_str())
                {
                    want.clone()
                } else {
                    String::new()
                };
                if !row.update_version.is_empty() {
                    stale += 1;
                }
            }
            self.sync_footer_state();
            self.reset();
            self.set_info_text(if stale == 0 {
                String::from("Everything is up to date.")
            } else {
                format!(
                    "{stale} update{} available.",
                    if stale == 1 { "" } else { "s" }
                )
            });
        }

        /// Update all (C++ parity): download every stale row.
        #[qslot]
        fn update_all(&mut self) {
            let stale: Vec<String> = self
                .rows
                .iter()
                .filter(|row| row.present && !row.busy && !row.update_version.is_empty())
                .map(|row| row.file.clone())
                .collect();
            if stale.is_empty() {
                self.set_info_text(String::from("Everything is up to date."));
                return;
            }
            self.download_files(stale);
        }

        /// Download required (C++ parity): every missing required
        /// artifact, handwriting pack included (its own worker).
        #[qslot]
        fn download_required(&mut self) {
            let pending: Vec<String> = self
                .rows
                .iter()
                .filter(|r| !r.present && !r.optional && r.file != "handwriting")
                .map(|r| r.file.clone())
                .collect();
            let handwriting = self
                .rows
                .iter()
                .position(|r| r.file == "handwriting" && !r.present)
                .map(|i| i as i32);
            if !pending.is_empty() {
                self.download_files(pending);
            }
            if let Some(index) = handwriting {
                self.download_handwriting(index);
            }
        }

        /// Download one artifact on a worker thread (parallel).
        #[qslot]
        fn download(&mut self, file: String, index: i32) {
            if file == "handwriting" {
                self.download_handwriting(index);
                return;
            }
            if self.busy_files.contains_key(&file) {
                return;
            }
            self.busy_files.insert(file.clone(), 50);
            self.sync_footer_state();
            let index = index.max(0);
            self.set_info_text(format!("Downloading {file}…"));
            if let Some(row) = self.rows.get_mut(index as usize) {
                row.busy = true;
                row.progress = 50;
            }
            self.row_progress(index, 50, 100);
            self.reset();
            let (dest, expect) = (super::data_file(&file), self.expectation(&file));
            let handle = self.get_thread_handle();
            std::thread::spawn(move || {
                let result = downloads::fetch_and_save(&file, &dest, &expect);
                handle.invoke_mut(move |backend: &mut DataBackend| {
                    backend.busy_files.remove(&file);
                    if result.is_ok() { backend.dirty_dicts.push(file.clone()); }
                    backend.store_reload_attempted = false;
                    backend.refresh();
                    backend.set_info_text(match result {
                        Ok(()) => format!("{file} ready."),
                        Err(e) => e,
                    });
                });
            });
        }

        /// Remove a downloaded artifact (the handwriting pack
        /// removes its whole model root, like Clear all).
        #[qslot]
        fn remove_file(&mut self, file: String) {
            if file == "handwriting" {
                let _ = std::fs::remove_dir_all(model_root());
            } else {
                let _ = std::fs::remove_file(super::data_file(&file));
            }
            self.refresh();
            self.set_info_text(format!("{file} removed."));
        }

        /// Required files still missing (startup gate: open the
        /// dialog when non-empty, like the Widgets main window;
        /// the handwriting pack is required too). File-presence
        /// based, not store-load based: the store caches `None`
        /// from a first launch before downloads, which made the
        /// gate fire even with every file on disk.
        #[qslot]
        fn missing_required(&self) -> Vec<String> {
            let mut missing: Vec<String> = super::REQUIRED_FILES
                .iter()
                .filter(|f| !super::data_file(f).is_file())
                .map(|f| f.to_string())
                .collect();
            if !crate::model_fetch::is_cached(crate::model_fetch::HANDWRITING_TAG, &model_root()) {
                missing.push(String::from("handwriting"));
            }
            missing
        }

        /// Data directory path (revealed by the dialog).
        #[qslot]
        fn data_dir_path(&self) -> String {
            super::data_dir().to_string_lossy().into_owned()
        }
    }
}
