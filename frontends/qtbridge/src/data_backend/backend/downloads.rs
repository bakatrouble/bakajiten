//! Bulk `.bin` download worker + manifest-size totals, split
//! from `data_backend.rs` for the 400-line gate. Same inherent
//! impl as the backend in the parent module; plain methods only
//! (no qslots here).

use qtbridge::{QListModelBase, QmlObject};

use super::super::fetch::fetch_bytes;
use super::super::row::RELEASE_BASE;
use super::DataBackend;
use crate::store::store;

/// Fetch one artifact (`.bin.gz` transport, unpacked on the fly
/// like the Widgets zlib path; atomic tmp+rename). Runs on a
/// worker thread; errors come back as the exact status strings
/// the synchronous path used.
pub(super) fn fetch_and_save(file: &str, dest: &std::path::Path) -> Result<(), String> {
    let url = format!("{RELEASE_BASE}/{file}.gz");
    let bytes = fetch_bytes(&url).map_err(|e| format!("Download failed for {file}: {e}"))?;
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

impl DataBackend {
    /// Download `files` sequentially on a worker thread: rows go
    /// busy up front (progress bars show), each file fills its
    /// bar as it starts/finishes, and one `refresh()` lands at
    /// the end. Shared by Update all and Download required. A
    /// click while flying is ignored.
    pub(super) fn download_files(&mut self, files: Vec<String>) {
        if self.bulk_busy || files.is_empty() {
            return;
        }
        self.bulk_busy = true;
        self.sync_footer_state();
        self.set_info_text(String::from("Downloading…"));
        for row in &mut self.rows {
            if files.contains(&row.file) {
                row.busy = true;
                row.progress = 0;
                self.busy_files.insert(row.file.clone(), 0);
            }
        }
        self.reset();
        let jobs: Vec<(String, std::path::PathBuf)> = files
            .iter()
            .map(|f| (f.clone(), super::super::data_file(f)))
            .collect();
        let total = jobs.len();
        let handle = self.get_thread_handle();
        std::thread::spawn(move || {
            let mut failed = 0;
            let mut succeeded: Vec<String> = Vec::new();
            for (file, dest) in &jobs {
                let started = file.clone();
                handle.invoke_mut(move |backend: &mut DataBackend| {
                    backend.busy_files.insert(started.clone(), 50);
                    if let Some(row) = backend.rows.iter_mut().find(|r| r.file == started) {
                        row.progress = 50;
                    }
                    backend.reset();
                });
                let result = fetch_and_save(file, dest);
                if result.is_err() {
                    failed += 1;
                } else {
                    succeeded.push(file.clone());
                }
                let done = file.clone();
                handle.invoke_mut(move |backend: &mut DataBackend| {
                    if let Some(row) = backend.rows.iter_mut().find(|r| r.file == done) {
                        row.progress = 100;
                    }
                    backend.reset();
                });
            }
            let names: Vec<String> = jobs.iter().map(|(f, _)| f.clone()).collect();
            handle.invoke_mut(move |backend: &mut DataBackend| {
                backend.bulk_busy = false;
                for file in &names {
                    backend.busy_files.remove(file);
                }
                backend.dirty_dicts.extend(succeeded);
                backend.store_reload_attempted = false;
                backend.refresh();
                backend.set_info_text(if failed == 0 {
                    String::from("All downloads finished.")
                } else {
                    format!("{failed} of {total} downloads failed.")
                });
            });
        });
    }

    /// Total gz bytes for the pending-required set (`stale=false`:
    /// missing required rows incl. handwriting zips) or the stale
    /// set (`stale=true`). `None` when the set is empty or any
    /// size is unknown (no manifest seen yet).
    pub(super) fn pending_total(&self, stale: bool) -> Option<u64> {
        let mut total: u64 = 0;
        let mut any = false;
        for row in &self.rows {
            let hit = if stale {
                !row.update_version.is_empty()
            } else {
                !row.present && !row.optional
            };
            if !hit {
                continue;
            }
            any = true;
            if row.file == "handwriting" {
                total += crate::model_fetch::JA_SPECS.iter().map(|s| s.zip_size).sum::<u64>();
            } else {
                total += *self.manifest_sizes.get(&row.file)?;
            }
        }
        any.then_some(total)
    }

    /// Load dictionaries downloaded since the store was first
    /// loaded (e.g. in-app after a first launch with files
    /// missing; the OnceLock store otherwise caches `None` for
    /// the whole session) — on a worker thread: full validation
    /// of every artifact takes seconds and must not block the
    /// UI thread. Completion re-runs refresh so row versions
    /// appear.
    pub(super) fn maybe_reload_store(&mut self) {
        if self.store_reload_attempted {
            return;
        }
        let missing = store()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .any_missing();
        if !missing && self.dirty_dicts.is_empty() {
            return;
        }
        self.store_reload_attempted = true;
        let force = std::mem::take(&mut self.dirty_dicts);
        let handle = self.get_thread_handle();
        std::thread::spawn(move || {
            let loaded = crate::store::load_missing();
            handle.invoke_mut(move |backend: &mut DataBackend| {
                let still_missing = {
                    let mut store = store().lock().unwrap_or_else(|e| e.into_inner());
                    store.assign_loaded(&loaded, &force);
                    store.any_missing()
                };
                // Failed loads stay attempted (no respawn loop);
                // download completions reset the flag.
                backend.store_reload_attempted = still_missing;
                backend.refresh();
            });
        });
    }

}
