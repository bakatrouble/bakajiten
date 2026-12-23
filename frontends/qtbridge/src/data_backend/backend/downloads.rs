//! Bulk `.bin` download worker + manifest-size totals, split
//! from `data_backend.rs` for the 400-line gate. Same inherent
//! impl as the backend in the parent module; plain methods only
//! (no qslots here).

use qtbridge::{QListModelBase, QmlObject};

use super::super::fetch::fetch_to_file;
use super::super::row::RELEASE_BASE;
use super::DataBackend;
use crate::store::store;

/// Hard ceiling on one unpacked artifact (guards against
/// decompression bombs; the largest real pack is far below).
const MAX_UNPACKED: u64 = 4 * 1024 * 1024 * 1024;

/// What the manifest promises about a `.gz` transport file.
#[derive(Default, Clone)]
pub(super) struct Expected {
    pub gz_size: u64,
    pub sha256: Option<String>,
}

/// Fetch one artifact: stream the `.bin.gz` to disk, verify the
/// manifest size / SHA-256 when known, then stream-gunzip into
/// a `.part` file and rename (atomic). Runs on a worker thread;
/// errors come back as the status strings the UI shows.
pub(super) fn fetch_and_save(
    file: &str,
    dest: &std::path::Path,
    expect: &Expected,
) -> Result<(), String> {
    let fail = |e: String| format!("Download failed for {file}: {e}");
    if let Some(parent) = dest.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let gz_part = dest.with_extension("gz.part");
    let part = dest.with_extension("part");
    let result = download_unpack(file, &gz_part, &part, expect).map_err(fail);
    let _ = std::fs::remove_file(&gz_part);
    if let Err(e) = result {
        let _ = std::fs::remove_file(&part);
        return Err(e);
    }
    std::fs::rename(&part, dest).map_err(|_| format!("Could not save {file}."))
}

fn download_unpack(
    file: &str,
    gz_part: &std::path::Path,
    part: &std::path::Path,
    expect: &Expected,
) -> Result<(), String> {
    let url = format!("{RELEASE_BASE}/{file}.gz");
    let never = std::sync::atomic::AtomicBool::new(false);
    let got = fetch_to_file(&url, gz_part, &[], expect.gz_size, &never, |_, _| {})?;
    if expect.gz_size > 0 && got != expect.gz_size {
        return Err(format!("incomplete (got {got} of {} bytes)", expect.gz_size));
    }
    let input = std::fs::File::open(gz_part).map_err(|e| e.to_string())?;
    let decoder = flate2::read::GzDecoder::new(std::io::BufReader::new(input));
    let mut limited = std::io::Read::take(decoder, MAX_UNPACKED + 1);
    let mut out = std::fs::File::create(part).map_err(|e| e.to_string())?;
    let written = std::io::copy(&mut limited, &mut out).map_err(|_| String::from("bad gzip"))?;
    if written > MAX_UNPACKED {
        return Err(String::from("unpacked size over limit"));
    }
    drop(out);
    // The manifest digest is of the unpacked artifact, not the .gz.
    if let Some(sha) = &expect.sha256 {
        crate::checksum::verify(part, sha)?;
    }
    Ok(())
}

impl DataBackend {
    /// Show `message` in the error dialog and mirror it in the info line.
    pub(super) fn fail(&mut self, message: String) {
        self.set_info_text(message.clone());
        self.download_failed(message);
    }

    /// Manifest promises for `file` (empty when no manifest seen).
    pub(super) fn expectation(&self, file: &str) -> Expected {
        Expected {
            gz_size: self.manifest_sizes.get(file).copied().unwrap_or(0),
            sha256: self.manifest_sums.get(file).cloned(),
        }
    }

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
        let jobs: Vec<(String, std::path::PathBuf, Expected)> = files
            .iter()
            .map(|f| (f.clone(), super::super::data_file(f), self.expectation(f)))
            .collect();
        let total = jobs.len();
        let handle = self.get_thread_handle();
        std::thread::spawn(move || {
            let mut failed = 0;
            let mut errors: Vec<String> = Vec::new();
            let mut succeeded: Vec<String> = Vec::new();
            for (file, dest, expect) in &jobs {
                let started = file.clone();
                handle.invoke_mut(move |backend: &mut DataBackend| {
                    backend.busy_files.insert(started.clone(), 50);
                    if let Some(row) = backend.rows.iter_mut().find(|r| r.file == started) {
                        row.progress = 50;
                    }
                    backend.reset();
                });
                let result = fetch_and_save(file, dest, expect);
                match result {
                    Ok(()) => succeeded.push(file.clone()),
                    Err(e) => {
                        failed += 1;
                        errors.push(e);
                    }
                }
                let done = file.clone();
                handle.invoke_mut(move |backend: &mut DataBackend| {
                    if let Some(row) = backend.rows.iter_mut().find(|r| r.file == done) {
                        row.progress = 100;
                    }
                    backend.reset();
                });
            }
            let names: Vec<String> = jobs.iter().map(|(f, _, _)| f.clone()).collect();
            handle.invoke_mut(move |backend: &mut DataBackend| {
                backend.bulk_busy = false;
                for file in &names {
                    backend.busy_files.remove(file);
                }
                backend.dirty_dicts.extend(succeeded);
                backend.store_reload_attempted = false;
                backend.refresh();
                if !errors.is_empty() {
                    backend.fail(errors.join("\n"));
                }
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
                backend.store_reloaded();
            });
        });
    }

}
