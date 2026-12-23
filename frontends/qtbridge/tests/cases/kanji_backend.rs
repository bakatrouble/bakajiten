use bakajiten_qtbridge::kanji_backend::backend::single_char;

#[test]
fn single_char_gate() {
    assert_eq!(single_char("食"), Some('食'));
    assert_eq!(single_char(""), None);
    assert_eq!(single_char("食べる"), None);
    assert_eq!(single_char("a"), Some('a'));
}

#[test]
fn is_kanji_filters_non_kanji() {
    let backend = bakajiten_qtbridge::kanji_backend::backend::KanjiBackend::default();
    assert!(backend.is_kanji("食".to_string()));
    assert!(backend.is_kanji("漢".to_string()));
    // Kana, latin and digits never open a card — even though
    // the bank ships kana records.
    assert!(!backend.is_kanji("べ".to_string()));
    assert!(!backend.is_kanji("た".to_string()));
    assert!(!backend.is_kanji("F".to_string()));
    assert!(!backend.is_kanji("1".to_string()));
    assert!(!backend.is_kanji(String::new()));
    assert!(!backend.is_kanji("食べる".to_string()));
}
