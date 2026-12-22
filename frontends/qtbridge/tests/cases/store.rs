use bakajiten_qtbridge::store::*;
use std::path::{Path, PathBuf};

#[test]
fn data_dir_override_wins() {
    let _guard = ENV_LOCK.lock().unwrap();
    let key = "BAKAJITEN_DATA_DIR";
    let saved = std::env::var(key).ok();
    // SAFETY: test holds ENV_LOCK, so no concurrent env access.
    unsafe { std::env::set_var(key, "/tmp/opencode-test-data") };
    assert_eq!(data_dir(), PathBuf::from("/tmp/opencode-test-data"));
    match saved {
        Some(v) => unsafe { std::env::set_var(key, v) },
        None => unsafe { std::env::remove_var(key) },
    }
}

#[test]
fn labels_cover_all_files() {
    for f in REQUIRED_FILES.iter().chain(OPTIONAL_FILES.iter()) {
        assert_ne!(display_name(f), "Unknown", "{f}");
    }
    assert_eq!(display_name("nope.bin"), "Unknown");
}

#[test]
fn file_lists() {
    assert_eq!(REQUIRED_FILES.len(), 2);
    assert!(REQUIRED_FILES.contains(&"jmdict.bin"));
    assert!(REQUIRED_FILES.contains(&"kanji.bin"));
    assert_eq!(OPTIONAL_FILES.len(), 2);
}

#[test]
fn empty_dir_misses_everything_required() {
    let store = Store::load(Path::new("/tmp/opencode-no-such-dir-xyz"));
    assert!(store.words.is_none());
    assert!(store.kanji.is_none());
    assert_eq!(store.missing_required().len(), 2);
    assert!(store.scope(0).is_none());
    assert!(store.scope(1).is_none());
    assert!(store.scope(9).is_none());
}
