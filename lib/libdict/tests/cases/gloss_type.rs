use dict::gloss::gloss_type::*;

#[test]
fn table_matches_discriminants_both_ways() {
    assert_eq!(TABLE.len(), 4);
    for (i, code) in TABLE.iter().enumerate() {
        let typ = GlossType::from_index(i as u8 + 1).expect("dense 1..=4");
        assert_eq!(typ.entity(), *code);
    }
    assert_eq!(GlossType::from_index(5), None);
    assert_eq!(GlossType::Unspecified.entity(), "");
}

#[test]
fn codes_roundtrip_through_archive() {
    for code in TABLE {
        let typ = GlossType::from_entity(code).expect("known code");
        let back: GlossType =
            postcard::from_bytes(&postcard::to_allocvec(&typ).expect("encode"))
                .expect("decode");
        assert_eq!(back, typ);
    }
    assert_eq!(GlossType::from_entity("future-code"), None);
}
