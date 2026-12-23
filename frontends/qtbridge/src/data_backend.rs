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

    use super::fetch::{fetch_bytes, fetch_text, parse_manifest};
    use super::row::{DataRow, RELEASE_BASE, model_root};

    mod handwriting;
    use super::status::status_for;
    use crate::store::store;
    #[derive(Default)]
    pub struct DataBackend {
        rows: Vec<DataRow>,
        info_text: String,
        required_missing: bool,
        handwriting_busy: bool,
        download_busy: bool,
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

        // Read-only: true while any required file (incl.
        // handwriting) is missing; the dialog refuses to close
        // then. Updated by refresh().
        qproperty!("requiredMissing", Member = required_missing, Notify = required_missing_changed);

        #[qsignal]
        fn info_text_changed(&mut self);

        #[qsignal]
        fn required_missing_changed(&mut self);

        #[qsignal]
        fn row_progress(&mut self, index: i32, done: u64, total: u64);

        /// Rebuild rows (dialog open / after download/remove).
        /// Manifest download sizes learned by `apply_remote` carry
        /// over, so sized Download/Update actions survive rebuilds.
        #[qslot]
        fn refresh(&mut self) {
            let sizes: std::collections::HashMap<String, String> = self
                .rows
                .iter()
                .map(|r| (r.file.clone(), r.download_size.clone()))
                .collect();
            let mut rows = Vec::new();
            for file in super::REQUIRED_FILES
                .iter()
                .chain(super::OPTIONAL_FILES.iter())
            {
                let (status, present) = status_for(file);
                let size = sizes.get(*file).cloned().unwrap_or_default();
                let sized = |verb: &str| {
                    if size.is_empty() {
                        verb.to_string()
                    } else {
                        format!("{verb} ({size})")
                    }
                };
                let action = if !present {
                    sized("Download")
                } else if status.contains("update") {
                    sized("Update")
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
                    download_size: size,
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
            self.required_missing = missing > 0;
            self.required_missing_changed();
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
                let Some((want, size)) = remote.get(&row.file) else {
                    continue;
                };
                if !size.is_empty() {
                    row.download_size.clone_from(size);
                }
                if row.present && !row.status.contains(want) {
                    row.status = format!("{} · update {} available", row.status, want);
                    if !row.busy {
                        row.action = if size.is_empty() {
                            String::from("Update")
                        } else {
                            format!("Update ({size})")
                        };
                    }
                    stale += 1;
                } else if !row.present && !row.busy && !size.is_empty() {
                    row.action = format!("Download ({size})");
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
        /// non-busy, action `Update`), in row order, on a worker
        /// thread (one at a time): rows are marked busy up front,
        /// each finished file fills its bar, and one `refresh()`
        /// lands at the end with the summary. A click while a
        /// download is flying is ignored.
        #[qslot]
        fn update_all(&mut self) {
            if self.download_busy {
                return;
            }
            let stale: Vec<String> = self
                .rows
                .iter()
                .filter(|row| row.present && !row.busy && row.action.starts_with("Update"))
                .map(|row| row.file.clone())
                .collect();
            if stale.is_empty() {
                self.set_info_text(String::from("Everything is up to date."));
                return;
            }
            self.download_busy = true;
            self.set_info_text(String::from("Downloading updates…"));
            for row in &mut self.rows {
                if stale.contains(&row.file) {
                    row.busy = true;
                    row.status = String::from("Downloading…");
                    row.action = String::from("Downloading…");
                    row.progress = 0;
                }
            }
            self.reset();
            let jobs: Vec<(String, std::path::PathBuf)> = stale
                .iter()
                .map(|f| (f.clone(), super::data_file(f)))
                .collect();
            let total = jobs.len();
            let handle = self.get_thread_handle();
            std::thread::spawn(move || {
                let mut failed = 0;
                for (file, dest) in &jobs {
                    let result = Self::fetch_and_save(file, dest);
                    if result.is_err() {
                        failed += 1;
                    }
                    let done = file.clone();
                    handle.invoke_mut(move |backend: &mut DataBackend| {
                        if let Some(row) = backend.rows.iter_mut().find(|r| r.file == done) {
                            row.progress = 100;
                        }
                        backend.reset();
                    });
                }
                handle.invoke_mut(move |backend: &mut DataBackend| {
                    backend.download_busy = false;
                    backend.refresh();
                    backend.set_info_text(if failed == 0 {
                        String::from("All updates installed.")
                    } else {
                        format!("{failed} of {total} updates failed.")
                    });
                });
            });
        }

        /// Fetch one artifact (`.bin.gz` transport, unpacked on
        /// the fly like the Widgets zlib path; atomic tmp+rename).
        /// Runs on a worker thread; errors come back as the exact
        /// status strings the synchronous path used.
        fn fetch_and_save(file: &str, dest: &std::path::Path) -> Result<(), String> {
            let url = format!("{RELEASE_BASE}/{file}.gz");
            let bytes =
                fetch_bytes(&url).map_err(|e| format!("Download failed for {file}: {e}"))?;
            let mut decoder = flate2::read::GzDecoder::new(bytes.as_slice());
            let mut plain = Vec::new();
            if std::io::Read::read_to_end(&mut decoder, &mut plain).is_err() {
                return Err(format!("Download failed for {file}: bad gzip"));
            }
            if let Some(parent) = dest.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let tmp = dest.with_extension("part");
            if std::fs::write(&tmp, &plain).is_err() || std::fs::rename(tmp, dest).is_err() {
                return Err(format!("Could not save {file}."));
            }
            Ok(())
        }

        /// Download one artifact on a worker thread (recognizer
        /// download pattern): the row goes busy at once, fetch +
        /// gunzip + save happen off the UI thread, and completion
        /// marshals back into `refresh()`. The handwriting pack
        /// rides its own worker path. A second click while flying
        /// is ignored.
        #[qslot]
        fn download(&mut self, file: String, index: i32) {
            if file == "handwriting" {
                self.download_handwriting(index);
                return;
            }
            if self.download_busy {
                return;
            }
            self.download_busy = true;
            let index = index.max(0);
            self.set_info_text(format!("Downloading {file}…"));
            if let Some(row) = self.rows.get_mut(index as usize) {
                row.busy = true;
                row.status = String::from("Downloading…");
                row.action = String::from("Downloading…");
                row.progress = 50;
            }
            self.row_progress(index, 50, 100);
            self.reset();
            let dest = super::data_file(&file);
            let handle = self.get_thread_handle();
            std::thread::spawn(move || {
                let result = Self::fetch_and_save(&file, &dest);
                handle.invoke_mut(move |backend: &mut DataBackend| {
                    backend.download_busy = false;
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
