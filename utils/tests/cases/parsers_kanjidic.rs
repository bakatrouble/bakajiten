use utils::parsers::kanjidic::*;

const KANJI: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<kanjidic2>
<character>
<literal>亜</literal>
<codepoint><cp_value cp_type="ucs">4e9c</cp_value><cp_value cp_type="jis208">1-16-01</cp_value></codepoint>
<radical><rad_value rad_type="classical">7</rad_value><rad_value rad_type="nelson_c">2</rad_value></radical>
<misc><grade>8</grade><stroke_count>7</stroke_count><stroke_count>8</stroke_count>
<variant var_type="jis208">亞</variant><freq>1509</freq><rad_name>二</rad_name><jlpt>1</jlpt></misc>
<dic_number><dic_ref dr_type="nelson_c">43</dic_ref>
<dic_ref dr_type="moro" m_vol="1" m_page="0291">1024</dic_ref></dic_number>
<query_code><q_code qc_type="skip" skip_misgrade="true">1-2-5</q_code>
<q_code qc_type="four_corner">1010.6</q_code></query_code>
<reading_meaning><rmgroup>
<reading r_type="ja_on">ア</reading><reading r_type="ja_kun">つ.ぐ</reading>
<meaning>Asia</meaning><meaning m_lang="fr">Asie</meaning>
</rmgroup><nanori>つぎ</nanori></reading_meaning>
</character>
</kanjidic2>"#;

#[test]
fn full_character() {
    let chars = parse_str(KANJI).unwrap();
    assert_eq!(chars.len(), 1);
    let c = &chars[0];
    assert_eq!(c.literal, "亜");
    assert_eq!(c.codepoints.len(), 2);
    assert_eq!(
        (c.codepoints[0].typ.as_str(), c.codepoints[0].value.as_str()),
        ("ucs", "4e9c")
    );
    assert_eq!(
        (c.codepoints[1].typ.as_str(), c.codepoints[1].value.as_str()),
        ("jis208", "1-16-01")
    );
    assert_eq!(c.radicals.len(), 2);
    assert_eq!(c.radicals[0].value, 7);
    assert_eq!(c.grade, Some(8));
    // First stroke count is canonical, rest are miscounts.
    assert_eq!(c.strokes, vec![7, 8]);
    assert_eq!(c.freq, Some(1509));
    assert_eq!(c.jlpt, Some(1));
    assert_eq!(c.variants.len(), 1);
    assert_eq!(c.variants[0].typ, "jis208");
    assert_eq!(c.rad_names, vec!["二"]);
    assert_eq!(c.dic_refs.len(), 2);
    assert_eq!(c.dic_refs[0].typ, "nelson_c");
    assert_eq!(c.dic_refs[0].text, "43");
    assert_eq!(c.dic_refs[0].volume, None);
    assert_eq!(c.dic_refs[1].typ, "moro");
    assert_eq!(c.dic_refs[1].volume, Some(1));
    assert_eq!(c.dic_refs[1].page, Some(291));
    assert_eq!(c.query_codes.len(), 2);
    assert!(c.query_codes[0].misgrade);
    assert_eq!(c.query_codes[0].text, "1-2-5");
    assert!(!c.query_codes[1].misgrade);
    assert_eq!(c.readings.len(), 2);
    assert_eq!(c.readings[0].typ.as_deref(), Some("ja_on"));
    assert_eq!(c.readings[1].text, "つ.ぐ");
    assert_eq!(c.meanings.len(), 2);
    // No m_lang = English.
    assert_eq!(c.meanings[0].lang, None);
    assert_eq!(c.meanings[0].text, "Asia");
    assert_eq!(c.meanings[1].lang.as_deref(), Some("fr"));
    assert_eq!(c.nanori, vec!["つぎ"]);
}

#[test]
fn record_from_character() {
    use dict::kanji::{Point, Stroke};

    let chars = parse_str(KANJI).unwrap();
    let strokes = vec![Stroke::new(vec![Point::new(10.0, 20.0)])];
    let record = to_record(&chars[0], strokes.clone(), &['｜', '一', '口']);
    assert_eq!(record.character, '亜');
    assert_eq!(record.strokes, strokes);
    assert_eq!(record.on, vec!["ア"]);
    assert_eq!(record.kun, vec!["つ.ぐ"]);
    assert_eq!(record.meanings_en, vec!["Asia"]);
    assert_eq!(record.skip.len(), 1);
    assert!(record.skip_misgrade);
    assert_eq!(record.four_corner.len(), 1);
    assert_eq!(record.grade, Some(8));
    // Classical radical only (nelson_c is another scheme).
    assert_eq!(record.radical, Some(7));
    // `jis208` variant here names a character, not kuten: skipped.
    assert!(record.jis208.is_empty());
    // kradfile parts ride along verbatim; own JIS kuten parses.
    assert_eq!(record.parts, vec!['｜', '一', '口']);
    assert_eq!(record.jis208_code, Some([16, 1]));
}

#[test]
fn sparse_character_with_unknown_tags() {
    // Missing optional sections and future tags must not fail.
    let chars = parse_str(
        r#"<kanjidic2><character><literal>一</literal>
        <misc><stroke_count>1</stroke_count></misc>
        <reading_meaning><rmgroup><reading r_type="ja_kun">ひと</reading></rmgroup></reading_meaning>
        <future_section><x>1</x></future_section></character></kanjidic2>"#,
    )
    .unwrap();
    assert_eq!(chars.len(), 1);
    let c = &chars[0];
    assert_eq!(c.literal, "一");
    assert_eq!(c.grade, None);
    assert_eq!(c.strokes, vec![1]);
    assert!(c.meanings.is_empty());
    assert!(c.nanori.is_empty());
}
