use dict::gloss::inf::*;

#[test]
fn table_matches_discriminants_both_ways() {
    assert_eq!(TABLE.len(), 11);
    for (i, entity) in TABLE.iter().enumerate() {
        let inf = Inf::from_index(i as u8).expect("dense 0..11");
        assert_eq!(inf.entity(), *entity);
    }
    assert_eq!(Inf::from_index(11), None);
}

#[test]
fn case_pairs_stay_distinct() {
    assert_ne!(Inf::from_entity("&iK;"), Inf::from_entity("&ik;"));
    assert_ne!(Inf::from_entity("&oK;"), Inf::from_entity("&ok;"));
}

#[test]
fn fold_decode_roundtrips() {
    let (values, unknown) = Inf::from_strs(["&ateji;", "&sk;"]);
    assert!(unknown.is_empty());
    let back: Vec<Inf> =
        postcard::from_bytes(&postcard::to_allocvec(&values).expect("encode")).expect("decode");
    assert_eq!(back, vec![Inf::Ateji, Inf::SearchKana]);
}

#[test]
fn unknown_tags_report_without_storing() {
    let (values, unknown) = Inf::from_strs(["&ateji;", "&future-tag;"]);
    assert_eq!(unknown, vec!["&future-tag;"]);
    assert_eq!(values, vec![Inf::Ateji]);
}
