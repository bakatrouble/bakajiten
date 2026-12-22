//! Per-file readiness status for the dictionaries dialog rows.

use crate::store::{data_file, store};

fn is_present(file: &str) -> bool {
    data_file(file).is_file()
}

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

pub fn status_for(file: &str) -> (String, bool) {
    if !is_present(file) {
        return (String::from("Not downloaded"), false);
    }
    let version = match file {
        "kanji.bin" => kanji_version(),
        _ => gloss_version(file),
    };
    if version.is_empty() {
        (String::from("Ready"), true)
    } else {
        (format!("Ready · {version}"), true)
    }
}
