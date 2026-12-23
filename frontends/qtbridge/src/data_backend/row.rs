//! Row data and size/path helpers for the dictionaries dialog.

use qtbridge::QModelItem;

pub const RELEASE_BASE: &str =
    "https://github.com/bakatrouble/bakajiten-data/releases/latest/download";

#[derive(Clone, Default, QModelItem)]
pub struct DataRow {
    pub file: String,
    pub label: String,
    pub status: String,
    pub progress: i32,
    pub present: bool,
    pub optional: bool,
    pub action: String,
    pub busy: bool,
    pub download_size: String,
}

/// Recognizer model-pack root (`<data>/mlkit-ink`, same as the
/// recognizer backend's model store).
pub fn model_root() -> std::path::PathBuf {
    crate::store::data_dir().join("mlkit-ink")
}

pub fn format_mb(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / 1048576.0)
}

pub fn dir_bytes(root: &std::path::Path) -> u64 {
    let mut total = 0u64;
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if let Ok(meta) = entry.metadata() {
                total += meta.len();
            }
        }
    }
    total
}
