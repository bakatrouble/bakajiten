//! Icons + row shaping (toolbar art, delegate HTML).

use bakajiten_qtbridge::icons::icon_char;
use bakajiten_qtbridge::search::{decode, heading_of, match_span, shaped_senses};
use bakajiten_qtbridge::store::data_dir;
use dict::gloss::{GLOSS_JMDICT_MAGIC, gloss_view};

#[test]
fn every_toolbar_icon_has_a_glyph() {
    for name in [
        "close",
        "dictionary",
        "erase",
        "grid",
        "kana",
        "latin",
        "pen",
        "prefix",
        "redo",
        "suffix",
        "undo",
    ] {
        let ch = icon_char(name);
        assert_eq!(ch.chars().count(), 1, "{name}: single glyph char");
        assert!(('\u{F101}'..='\u{F10B}').contains(&ch.chars().next().unwrap()), "{name}");
    }
    assert_eq!(icon_char("bogus"), "");
}

#[test]
fn match_span_is_utf16() {
    assert_eq!(match_span("食べる", "食"), Some((0, 1)));
    assert_eq!(match_span("たべる", ""), None);
    assert_eq!(match_span("たべる", "zz"), None);
    // ASCII fast path.
    assert_eq!(match_span("abc", "b"), Some((1, 1)));
}

#[test]
fn senses_drop_empty_foreign_glosses() {
    let dir = data_dir();
    let path = dir.join("jmdict.bin");
    if !path.is_file() {
        eprintln!("skipped: no packed data");
        return;
    }
    let bytes = std::fs::read(&path).unwrap();
    let held = gloss_view(&bytes, GLOSS_JMDICT_MAGIC).unwrap();
    let (view, blob) = (held.index, held.blob);
    let hits = bakajiten_qtbridge::search::search_japanese(
        view,
        blob,
        "たべる",
        bakajiten_qtbridge::search::SearchMode::Exact,
        3,
    );
    assert!(!hits.is_empty());
    for h in hits {
        let entry = decode(view, blob, h.idx).unwrap();
        let senses = shaped_senses(view, &entry);
        assert!(!senses.is_empty());
        for (i, s) in senses.iter().enumerate() {
            assert_eq!(s.n, i as u32 + 1, "1-based numbering");
            assert!(!s.glosses.is_empty() || !s.info.is_empty());
        }
        assert!(!heading_of(view, &entry).is_empty());
    }
}
