use dict::gloss::name_type::*;

#[test]
fn table_matches_discriminants_both_ways() {
    assert_eq!(TABLE.len(), 25);
    for (i, entity) in TABLE.iter().enumerate() {
        let name_type = NameType::from_index(i as u8).expect("dense 0..25");
        assert_eq!(name_type as u8, i as u8);
        assert_eq!(name_type.entity(), *entity);
        assert_eq!(NameType::from_entity(entity), Some(name_type));
    }
    assert_eq!(NameType::from_index(25), None);
}

#[test]
fn fold_decode_roundtrips() {
    let (values, unknown) = NameType::from_strs(["&surname;", "&person;"]);
    assert!(unknown.is_empty());
    let back: Vec<NameType> =
        postcard::from_bytes(&postcard::to_allocvec(&values).expect("encode")).expect("decode");
    assert_eq!(back, values);
}

#[test]
fn unknown_tags_report_without_storing() {
    let (bytes, unknown) = NameType::from_strs(["&place;", "&future-tag;"]);
    assert_eq!(unknown, vec!["&future-tag;"]);
    assert_eq!(bytes, vec![NameType::Place]);
}
