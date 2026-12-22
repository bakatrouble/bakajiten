use utils::jlpt::JlptIndex;

fn index_from(csv: &str) -> JlptIndex {
    let path = std::env::temp_dir().join("jlpt-convert-test.csv");
    std::fs::write(&path, csv).unwrap();
    let index = JlptIndex::load(&path).unwrap();
    std::fs::remove_file(&path).ok();
    index
}

#[test]
fn jlpt_matches_pairs_kana_and_keb() {
    let index = index_from("level,keb,reb\n5,食べる,たべる\n4,,あの\n5,日,\n4,日,\n");
    // Exact pair.
    assert_eq!(index.level(&["食べる".into()], &["たべる".into()]), 5);
    // Kana form matches by reading.
    assert_eq!(index.level(&[], &["あの".into()]), 4);
    // Keb-only fallback, easiest level wins on conflict.
    assert_eq!(index.level(&["日".into()], &["にち".into()]), 4);
    // Complete miss.
    assert_eq!(index.level(&["日本語".into()], &["にほんご".into()]), 0);
}

#[test]
fn jlpt_rejects_bad_levels() {
    let path = std::env::temp_dir().join("jlpt-convert-bad.csv");
    std::fs::write(&path, "level,keb,reb\n9,食べる,たべる\n").unwrap();
    assert!(JlptIndex::load(&path).is_err());
    std::fs::remove_file(&path).ok();
    assert!(JlptIndex::load(std::path::Path::new("/no/such/file.csv")).is_err());
}
