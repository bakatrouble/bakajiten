//! Recognizer model-pack location and off-thread loading
//! (split from `recognizer_backend.rs` for the 400-line gate).

use std::path::PathBuf;
use std::sync::Arc;

pub fn model_root() -> PathBuf {
    crate::store::data_dir().join("mlkit-ink")
}

/// Loaded recognizer for the cached pack, if any. Blocking
/// (16MB parse): call on a worker thread.
pub(super) fn load_cached() -> Option<Arc<recognizer::ffi::Recognizer>> {
    let tag = crate::model_fetch::HANDWRITING_TAG;
    let root = model_root();
    if !crate::model_fetch::is_cached(tag, &root) {
        return None;
    }
    let paths = crate::model_fetch::pack_paths(tag, &root).ok()?;
    let bundle = std::fs::read(&paths.bundle).ok()?;
    recognizer::ffi::Recognizer::new(bundle).ok()
}
