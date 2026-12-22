use dict::gloss::priority::*;

#[test]
fn table_matches_discriminants_both_ways() {
    assert_eq!(TABLE.len(), 56);
    for (i, code) in TABLE.iter().enumerate() {
        let priority = Priority::from_index(i as u8).expect("dense 0..56");
        assert_eq!(priority.entity(), *code);
    }
    assert_eq!(Priority::from_index(56), None);
}

#[test]
fn fold_decode_roundtrips() {
    let (values, unknown) = Priority::from_strs(["news1", "nf01"]);
    assert!(unknown.is_empty());
    let back: Vec<Priority> =
        postcard::from_bytes(&postcard::to_allocvec(&values).expect("encode")).expect("decode");
    assert_eq!(back, vec![Priority::News1, Priority::Nf01]);
}

#[test]
fn unknown_tags_report_without_storing() {
    let (values, unknown) = Priority::from_strs(["news1", "future-code"]);
    assert_eq!(unknown, vec!["future-code"]);
    assert_eq!(values, vec![Priority::News1]);
}
