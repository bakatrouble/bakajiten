use dict::gloss::pos::*;

#[test]
fn table_matches_discriminants_both_ways() {
    assert_eq!(TABLE.len(), 83);
    for (i, entity) in TABLE.iter().enumerate() {
        let pos = Pos::from_index(i as u8).expect("dense 0..83");
        assert_eq!(pos as u8, i as u8);
        assert_eq!(pos.entity(), *entity);
        assert_eq!(Pos::from_entity(entity), Some(pos));
    }
    assert_eq!(Pos::from_index(83), None);
}

#[test]
fn fold_decode_roundtrips() {
    let (values, unknown) = Pos::from_strs(["&n;", "&v5r;"]);
    assert!(unknown.is_empty());
    let back: Vec<Pos> =
        postcard::from_bytes(&postcard::to_allocvec(&values).expect("encode")).expect("decode");
    assert_eq!(back, values);
}

#[test]
fn unknown_tags_report_without_storing() {
    let (bytes, unknown) = Pos::from_strs(["&n;", "&future-tag;"]);
    assert_eq!(unknown, vec!["&future-tag;"]);
    assert_eq!(bytes, vec![Pos::N]);
}
