//! Handwriting pack row + download, split from `data_backend.rs`
//! for the 400-line gate. Same inherent impl as the backend in
//! the parent module; plain methods only (no qslots here).

use qtbridge::{QListModelBase, QmlObject};

use super::super::row::{DataRow, dir_bytes, format_mb, model_root};
use super::DataBackend;

impl DataBackend {
    /// Handwriting pack row (renderHandwritingRow parity):
    /// flying / cached (Downloaded (size)) / missing (two-line
    /// status + sized Download action), no Remove.
    pub(super) fn handwriting_row(&self) -> DataRow {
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

    /// Download the handwriting pack set on a worker thread
    /// (recognizer download pattern): catalog zips via
    /// dl.google.com, sha1-verified, converted once; progress
    /// rides the row. A second click while flying is ignored.
    pub(super) fn download_handwriting(&mut self, index: i32) {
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
}
