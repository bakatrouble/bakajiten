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

mod fetch;
mod row;
mod status;

pub use row::DataRow;

use qtbridge::qobject;

#[qobject(Base = QListModel)]
pub mod backend {
    use qtbridge::QmlObject;
    use qtbridge::{QListModel, QListModelBase};

    use super::fetch::{fetch_bytes, fetch_text};
    use super::row::{DataRow, RELEASE_BASE, dir_bytes, format_mb, model_root};
    use super::status::status_for;
    use crate::store::store;
    #[derive(Default)]
    pub struct DataBackend {
        rows: Vec<DataRow>,
        info_text: String,
        handwriting_busy: bool,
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

        #[qsignal]
        fn info_text_changed(&mut self);

        #[qsignal]
        fn row_progress(&mut self, index: i32, done: u64, total: u64);

        /// Handwriting pack row (renderHandwritingRow parity):
        /// flying / cached (Downloaded (size)) / missing (two-line
        /// status + sized Download action), no Remove.
        fn handwriting_row(&self) -> DataRow {
            let root = model_root();
            let present = crate::model_fetch::is_cached(crate::model_fetch::HANDWRITING_TAG, &root);
            let (status, action) = if self.handwriting_busy {
                (
                    String::from("Downloading handwriting model…"),
                    String::from("Downloading…"),
                )
            } else if present {
                (
                    format!("Downloaded ({})", format_mb(dir_bytes(&root))),
                    String::from("Up to date"),
                )
            } else {
                let size = format_mb(
                    crate::model_fetch::JA_SPECS
                        .iter()
                        .map(|s| s.zip_size)
                        .sum(),
                );
                (
                    format!("Not downloaded\nJapanese model · {size} download"),
                    format!("Download ({size})"),
                )
            };
            DataRow {
                file: String::from("handwriting"),
                label: String::from("Japanese handwriting"),
                status,
                progress: if present { 100 } else { 0 },
                present,
                optional: false,
                action,
                busy: self.handwriting_busy,
            }
        }

        /// Rebuild rows (dialog open / after download/remove).
        #[qslot]
        fn refresh(&mut self) {
            let mut rows = Vec::new();
            for file in super::REQUIRED_FILES
                .iter()
                .chain(super::OPTIONAL_FILES.iter())
            {
                let (status, present) = status_for(file);
                let action = if !present {
                    String::from("Download")
                } else if status.contains("update") {
                    String::from("Update")
                } else {
                    String::from("Up to date")
                };
                rows.push(DataRow {
                    file: file.to_string(),
                    label: super::display_name(file).to_string(),
                    status,
                    progress: if present { 100 } else { 0 },
                    present,
                    optional: super::OPTIONAL_FILES.contains(file),
                    action,
                    busy: false,
                });
                if *file == "kanji.bin" {
                    rows.push(self.handwriting_row());
                }
            }
            self.rows = rows;
            self.reset();
            let missing = self
                .rows
                .iter()
                .filter(|r| !r.present && !r.optional)
                .count();
            self.set_info_text(if missing == 0 {
                String::from("All required dictionaries are ready.")
            } else {
                format!(
                    "{missing} required file{} missing.",
                    if missing == 1 { "" } else { "s" }
                )
            });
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
            let files = serde_json::from_str::<serde_json::Value>(&text)
                .ok()
                .and_then(|v| v.get("files").cloned());
            let Some(files) = files else {
                self.set_info_text(String::from("Check failed: bad manifest"));
                return;
            };
            let remote: std::collections::HashMap<String, String> = files
                .as_object()
                .map(|map| {
                    map.iter()
                        .map(|(k, v)| {
                            (
                                k.clone(),
                                v.get("version")
                                    .and_then(|x| x.as_str())
                                    .unwrap_or_default()
                                    .to_string(),
                            )
                        })
                        .collect()
                })
                .unwrap_or_default();
            if remote.is_empty() {
                self.set_info_text(String::from("Check failed: bad manifest"));
                return;
            }
            let mut stale = 0;
            for row in &mut self.rows {
                let Some(want) = remote.get(&row.file) else {
                    continue;
                };
                if row.present && !row.status.contains(want) {
                    row.status = format!("{} · update {} available", row.status, want);
                    if !row.busy {
                        row.action = String::from("Update");
                    }
                    stale += 1;
                }
            }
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

        /// Download every row `apply_remote` marked stale (present,
        /// non-busy, action `Update`), in row order. Indices stay
        /// valid across each download's `refresh()` (row order is
        /// fixed); a row still showing `Update` afterwards failed
        /// (the failure paths return before `refresh()`).
        #[qslot]
        fn update_all(&mut self) {
            let stale: Vec<(String, i32)> = self
                .rows
                .iter()
                .enumerate()
                .filter(|(_, row)| row.present && !row.busy && row.action == "Update")
                .map(|(i, row)| (row.file.clone(), i as i32))
                .collect();
            if stale.is_empty() {
                self.set_info_text(String::from("Everything is up to date."));
                return;
            }
            let total = stale.len();
            let mut failed = 0;
            for (file, index) in &stale {
                self.download(file.clone(), *index);
                if matches!(self.rows.get(*index as usize), Some(row) if row.action == "Update") {
                    failed += 1;
                }
            }
            self.set_info_text(if failed == 0 {
                String::from("All updates installed.")
            } else {
                format!("{failed} of {total} updates failed.")
            });
        }

        /// Download the handwriting pack set on a worker thread
        /// (recognizer download pattern): catalog zips via
        /// dl.google.com, sha1-verified, converted once; progress
        /// rides the row. A second click while flying is ignored.
        fn download_handwriting(&mut self, index: i32) {
            if self.handwriting_busy {
                return;
            }
            self.handwriting_busy = true;
            self.set_info_text("Downloading Japanese handwriting…".to_string());
            if let Some(row) = self.rows.get_mut(index.max(0) as usize) {
                row.busy = true;
                row.status = String::from("Downloading handwriting model…");
                row.action = String::from("Downloading…");
                row.progress = 0;
            }
            self.reset();
            let handle = self.get_thread_handle();
            let root = model_root();
            let row_index = index.max(0) as usize;
            std::thread::spawn(move || {
                let total_all: u64 = crate::model_fetch::JA_SPECS
                    .iter()
                    .map(|s| s.zip_size)
                    .sum();
                let result = crate::model_fetch::ensure_pack(
                    crate::model_fetch::HANDWRITING_TAG,
                    &root,
                    |p| {
                        let done: u64 = crate::model_fetch::JA_SPECS
                            .iter()
                            .take(p.file_index.saturating_sub(1))
                            .map(|s| s.zip_size)
                            .sum::<u64>()
                            + p.received;
                        let pct = (done * 100 / total_all.max(1)) as i32;
                        handle.invoke_mut(move |backend: &mut DataBackend| {
                            if let Some(row) = backend.rows.get_mut(row_index) {
                                row.progress = pct;
                            }
                            backend.reset();
                        });
                    },
                );
                handle.invoke_mut(move |backend: &mut DataBackend| {
                    backend.handwriting_busy = false;
                    match result {
                        Ok(_) => {
                            backend.refresh();
                            backend.set_info_text(String::from("Handwriting model ready."));
                        }
                        Err(e) => {
                            backend.refresh();
                            backend.set_info_text(format!("Download failed: {e}"));
                        }
                    }
                });
            });
        }

        /// Download one artifact (`.bin.gz` transport, unpacked on
        /// the fly like the Widgets zlib path; atomic tmp+rename).
        /// The handwriting pack rides its own worker path.
        #[qslot]
        fn download(&mut self, file: String, index: i32) {
            if file == "handwriting" {
                self.download_handwriting(index);
                return;
            }
            let url = format!("{RELEASE_BASE}/{file}.gz");
            self.set_info_text(format!("Downloading {file}…"));
            self.row_progress(index, 0, 100);
            let bytes = match fetch_bytes(&url) {
                Ok(bytes) => bytes,
                Err(e) => {
                    self.set_info_text(format!("Download failed for {file}: {e}"));
                    return;
                }
            };
            let mut decoder = flate2::read::GzDecoder::new(bytes.as_slice());
            let mut plain = Vec::new();
            if std::io::Read::read_to_end(&mut decoder, &mut plain).is_err() {
                self.set_info_text(format!("Download failed for {file}: bad gzip"));
                return;
            }
            let dest = super::data_file(&file);
            if let Some(parent) = dest.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let tmp = dest.with_extension("part");
            if std::fs::write(&tmp, &plain).is_err() || std::fs::rename(&tmp, &dest).is_err() {
                self.set_info_text(format!("Could not save {file}."));
                return;
            }
            self.row_progress(index, 100, 100);
            self.refresh();
            self.set_info_text(format!("{file} ready."));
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
        /// the handwriting pack is required too).
        #[qslot]
        fn missing_required(&self) -> Vec<String> {
            let mut missing: Vec<String> = store()
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .missing_required()
                .into_iter()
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
