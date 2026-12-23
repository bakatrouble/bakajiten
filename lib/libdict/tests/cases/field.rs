use dict::gloss::field::*;

#[test]
fn table_matches_discriminants_both_ways() {
    assert_eq!(TABLE.len(), 96);
    for (i, entity) in TABLE.iter().enumerate() {
        let v = Field::from_index(i as u8).expect("dense discriminants");
        assert_eq!(v as u8, i as u8);
        assert_eq!(v.entity(), *entity);
        assert_eq!(Field::from_entity(entity), Some(v));
    }
    assert_eq!(Field::from_index(96), None);
}

#[test]
fn fold_decode_roundtrips() {
    let (values, unknown) = Field::from_strs(["&Buddh;", "&Christn;"]);
    assert!(unknown.is_empty());
    let back: Vec<Field> =
        postcard::from_bytes(&postcard::to_allocvec(&values).expect("encode")).expect("decode");
    assert_eq!(back, values);
}

#[test]
fn unknown_tags_report_without_storing() {
    let (bytes, unknown) = Field::from_strs(["&Buddh;", "&future-tag;"]);
    assert_eq!(unknown, vec!["&future-tag;"]);
    assert_eq!(bytes.len(), 1);
}
