use dict::kanji::display::*;

#[test]
fn display_traces() {        // Spot-checked against the Unicode Kangxi block names.
    assert_eq!(radical_glyph(1), "一");
    assert_eq!(radical_glyph(7), "二");
    assert_eq!(radical_glyph(138), "艮");
    assert_eq!(radical_glyph(139), "色");
    assert_eq!(radical_glyph(157), "足");
    assert_eq!(radical_glyph(184), "食");
    assert_eq!(radical_glyph(214), "龠");
    assert_eq!(radical_glyph(0), "");
    assert_eq!(radical_glyph(215), "");
    // Table length is exactly the 214 radicals.
    assert_eq!(RADICAL_TABLE.chars().count(), 214);
    assert_eq!(jis_hex(24, 62), "0x385e");
    assert_eq!(jis_hex(16, 1), "0x3021");
    assert_eq!(grade_kind(1), GradeKind::Kyouiku);
    assert_eq!(grade_kind(6), GradeKind::Kyouiku);
    assert_eq!(grade_kind(8), GradeKind::Jouyou);
    assert_eq!(grade_kind(9), GradeKind::Jinmeiyou);
    assert_eq!(grade_kind(10), GradeKind::Jinmeiyou);
    assert_eq!(grade_kind(0), GradeKind::Other);
    assert_eq!(grade_kind(7), GradeKind::Other);
}

fn sun_entry() -> dict::ffi::records::KanjiEntry {
    use dict::ffi::records::{JisKuten, KanjiEntry};
    KanjiEntry {
        character: "日".to_string(),
        on: vec!["ニチ".to_string(), "ジツ".to_string()],
        kun: vec!["ひ".to_string(), "か".to_string()],
        meanings: vec!["day".to_string(), "sun".to_string()],
        grade: Some(1),
        jlpt: Some(5),
        freq: Some(1),
        strokes: 4,
        radical: Some(72),
        parts: vec![],
        jis208: Some(JisKuten { ku: 16, ten: 1 }),
        nanori: vec!["あき".to_string()],
        rad_names: vec!["ひ".to_string()],
        chinese: vec!["ri4".to_string()],
        korean: vec!["il".to_string()],
        vietnamese: vec![],
        skip: vec!["4-4-3".to_string()],
        skip_misgrade: false,
        four_corner: vec![],
        deroo: vec![],
        sh_desc: vec![],
        jis208_refs: vec![],
        jis212: vec![],
        jis213: vec![],
        deroo_variant: vec![],
        nelson_c: vec![],
        njecd: vec![],
        oneill: vec![],
        s_h: vec![],
    }
}

fn value_of(rows: &[dict::ffi::records::KanjiDetailRow], key: dict::ffi::records::KanjiDetailKey) -> &str {
    rows.iter().find(|r| r.key == key).map(|r| r.value.as_str()).unwrap_or("<missing>")
}

#[test]
fn details_table_matches_consumers() {
    use dict::ffi::records::KanjiDetailKey as Key;        let rows = kanji_details(&sun_entry());
    assert_eq!(rows.len(), 27);
    // Row order is the desktop dialog order.
    let keys: Vec<Key> = rows.iter().map(|r| r.key).collect();
    assert_eq!(keys.first(), Some(&Key::Meaning));
    assert_eq!(keys[7], Key::Strokes);
    assert_eq!(keys.last(), Some(&Key::ShRefs));
    // Labels stay English; Qt maps the keys to tr() captions.
    assert_eq!(rows[0].label, "Meaning");
    // Values follow the Android/web consensus (documented
    // normalizations over the old Qt dialog strings).
    assert_eq!(value_of(&rows, Key::Meaning), "day; sun");
    assert_eq!(value_of(&rows, Key::On), "ニチ、ジツ");
    assert_eq!(value_of(&rows, Key::Chinese), "rì");
    assert_eq!(value_of(&rows, Key::Grade), "Kyouiku 1");
    assert_eq!(value_of(&rows, Key::Jlpt), "N5");
    assert_eq!(value_of(&rows, Key::Radical), "日 (72)");
    assert_eq!(value_of(&rows, Key::Unicode), "U+65E5");
    assert_eq!(value_of(&rows, Key::Jis0208), "16-1");
    assert_eq!(value_of(&rows, Key::Skip), "4-4-3");
    assert_eq!(value_of(&rows, Key::Vietnamese), "-");
}

#[test]
fn details_miscount_and_absent() {
    let mut e = sun_entry();
    e.skip_misgrade = true;
    e.skip = vec![];
    e.grade = None;
    e.radical = None;
    e.jis208 = None;
    let rows = kanji_details(&e);
    // Empty skip list: no miscount note, plain fallback.
    assert_eq!(value_of(&rows, dict::ffi::records::KanjiDetailKey::Skip), "-");
    assert_eq!(value_of(&rows, dict::ffi::records::KanjiDetailKey::Grade), "-");
    assert_eq!(value_of(&rows, dict::ffi::records::KanjiDetailKey::Radical), "-");
    assert_eq!(value_of(&rows, dict::ffi::records::KanjiDetailKey::Jis0208), "-");
    e.skip = vec!["1-2-3".to_string()];
    let rows = kanji_details(&e);
    assert_eq!(value_of(&rows, dict::ffi::records::KanjiDetailKey::Skip), "1-2-3 (miscount)");
}
