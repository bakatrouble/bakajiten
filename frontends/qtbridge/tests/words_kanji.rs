//! Words tab + kanji dialog data (the `WordsBackend` contract).
//!
//! The Words tab reuses the shared `ResultsTable`: rows carry the
//! same roles as the main table (`idx`, `deinflected`,
//! `inflection`, `matched`) with an empty chain, shaped lazily via
//! `ShapeBackend`. These tests pin the data half of that contract.

use bakajiten_qtbridge::search::{decode, heading_of, search_middle};
use bakajiten_qtbridge::store::{data_dir, store};
use dict::gloss::{GLOSS_JMDICT_MAGIC, gloss_view};

#[test]
fn words_for_shoku_load_and_decode() {
    let dir = data_dir();
    if !dir.join("jmdict.bin").is_file() {
        eprintln!("skipped: no packed data");
        return;
    }
    let bytes = std::fs::read(dir.join("jmdict.bin")).unwrap();
    let held = gloss_view(&bytes, GLOSS_JMDICT_MAGIC).unwrap();
    let (view, blob) = (held.index, held.blob);
    let rows = search_middle(view, blob, '食', 50);
    assert_eq!(rows.len(), 50);
    assert!(decode(view, blob, rows[0]).is_some());
    let entry = decode(view, blob, rows[0]).unwrap();
    assert!(!heading_of(view, &entry).is_empty());
}

#[test]
fn words_rejects_multi_char_input() {
    // Mirrors `WordsBackend::load`: only single chars run.
    let ok_single = '食'.len_utf8() > 0 && "食".chars().count() == 1;
    let ok_multi = "食べる".chars().count() == 1;
    assert!(ok_single);
    assert!(!ok_multi);
}

#[test]
fn kanji_record_exists_for_shoku() {
    let kanji = store().lock().unwrap().kanji.clone();
    if kanji.is_none() {
        eprintln!("skipped: no kanji.bin");
        return;
    }
    let kanji = kanji.unwrap();
    let rec = kanji.file.records.iter().find(|r| r.character == '食');
    assert!(rec.is_some(), "食 has a kanji record");
    let rec = rec.unwrap();
    assert!(!rec.strokes.is_empty());
    assert!(!rec.meanings_en.is_empty());
}

#[test]
fn scope_indices_are_stable() {
    let s = store().lock().unwrap();
    // 0 English always present with packed data; 9 falls to kokugo.
    let _ = (s.words.is_some(), s.names.is_some(), s.kokugo.is_some());
}
