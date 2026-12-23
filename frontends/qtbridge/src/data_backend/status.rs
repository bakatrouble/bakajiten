//! Per-file on-disk state for the dictionaries dialog rows:
//! presence, packed version, installed size. Display strings
//! are composed in QML from these values.

use crate::store::{data_file, store};

fn gloss_version(file: &str) -> String {
    let store = store().lock().unwrap_or_else(|e| e.into_inner());
    let dict = match file {
        "jmdict.bin" => store.words.clone(),
        "jmnedict.bin" => store.names.clone(),
        "kokugo.bin" => store.kokugo.clone(),
        _ => None,
    };
    drop(store);
    dict.map(|d| d.view().version.to_string())
        .unwrap_or_default()
}

fn kanji_version() -> String {
    let store = store().lock().unwrap_or_else(|e| e.into_inner());
    let kanji = store.kanji.clone();
    drop(store);
    let Some(kanji) = kanji else {
        return String::new();
    };
    dict::kanji::version::kanji_version(&kanji.file.kanjivg_version, &kanji.file.kanjidic2_version)
}

/// `(present, packed version, installed bytes)` for `file`.
pub fn file_state(file: &str) -> (bool, String, u64) {
    let path = data_file(file);
    if !path.is_file() {
        return (false, String::new(), 0);
    }
    let version = match file {
        "kanji.bin" => kanji_version(),
        _ => gloss_version(file),
    };
    let local_size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
    (true, version, local_size)
}
