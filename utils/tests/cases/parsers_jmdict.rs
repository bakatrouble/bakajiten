use utils::parsers::jmdict::*;

const WORD: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<JMdict>
<entry>
<ent_seq>1000000</ent_seq>
<k_ele><keb>日本語</keb><ke_pri>ichi1</ke_pri></k_ele>
<r_ele><reb>にほんご</reb><re_pri>ichi1</re_pri></r_ele>
<sense><pos>&n;</pos><gloss>Japanese (language)</gloss><gloss xml:lang="deu">Japanisch</gloss></sense>
</entry>
</JMdict>"#;

#[test]
fn word_entry_with_priorities_and_lang_gloss() {
    let entries = parse_str(WORD).unwrap();
    assert_eq!(entries.len(), 1);
    let e = &entries[0];
    assert_eq!(e.ent_seq, 1000000);
    assert_eq!(e.kanji.len(), 1);
    assert_eq!(e.kanji[0].keb, "日本語");
    assert_eq!(e.kanji[0].priorities, vec!["ichi1"]);
    assert_eq!(e.readings.len(), 1);
    assert_eq!(e.readings[0].reb, "にほんご");
    assert!(!e.readings[0].nokanji);
    assert_eq!(e.senses.len(), 1);
    // Entity refs survive literally (expansion is conversion's job).
    assert_eq!(e.senses[0].pos, vec!["&n;"]);
    assert_eq!(e.senses[0].glosses.len(), 2);
    assert_eq!(e.senses[0].glosses[0].lang, None);
    assert_eq!(e.senses[0].glosses[0].text, "Japanese (language)");
    assert_eq!(e.senses[0].glosses[1].lang.as_deref(), Some("deu"));
    assert!(e.translations.is_empty());
}

const KANA_ONLY: &str = r#"<JMdict><entry>
<ent_seq>1000010</ent_seq>
<r_ele><reb>あ</reb><re_nokanji/><re_restr>亜</re_restr><re_inf>&sk;</re_inf></r_ele>
<sense><stagk>亜</stagk><stagr>あ</stagr><pos>&n;</pos><xref>亜・1</xref><ant>非</ant>
<field>&comp;</field><misc>&uk;</misc><s_inf>usually kana</s_inf>
<lsource xml:lang="dut">bron</lsource><lsource xml:lang="por"/>
<gloss g_type="lit">second</gloss></sense>
</entry></JMdict>"#;

#[test]
fn kana_entry_with_restrictions_and_lsource() {
    let entries = parse_str(KANA_ONLY).unwrap();
    assert_eq!(entries.len(), 1);
    let e = &entries[0];
    assert!(e.kanji.is_empty());
    assert!(e.readings[0].nokanji);
    assert_eq!(e.readings[0].restricted_to, vec!["亜"]);
    assert_eq!(e.readings[0].info, vec!["&sk;"]);
    let s = &e.senses[0];
    assert_eq!(s.stagk, vec!["亜"]);
    assert_eq!(s.stagr, vec!["あ"]);
    assert_eq!(s.xref, vec!["亜・1"]);
    assert_eq!(s.ant, vec!["非"]);
    assert_eq!(s.field, vec!["&comp;"]);
    assert_eq!(s.misc, vec!["&uk;"]);
    assert_eq!(s.info, vec!["usually kana"]);
    // lsource with text and empty lsource (lang only).
    assert_eq!(s.sources.len(), 2);
    assert_eq!(s.sources[0].lang.as_deref(), Some("dut"));
    assert_eq!(s.sources[0].text, "bron");
    assert_eq!(s.sources[1].lang.as_deref(), Some("por"));
    assert_eq!(s.sources[1].text, "");
    assert_eq!(s.glosses[0].typ.as_deref(), Some("lit"));
    assert_eq!(s.glosses[0].text, "second");
}

const NAME: &str = r#"<JMnedict><entry>
<ent_seq>5000000</ent_seq>
<k_ele><keb>田中</keb></k_ele>
<r_ele><reb>たなか</reb></r_ele>
<trans><name_type>&surname;</name_type><trans_det>Tanaka</trans_det><trans_det xml:lang="fre">Tanaka (nom)</trans_det></trans>
</entry></JMnedict>"#;

#[test]
fn name_entry_with_translations() {
    let entries = parse_str(NAME).unwrap();
    assert_eq!(entries.len(), 1);
    let e = &entries[0];
    assert_eq!(e.ent_seq, 5000000);
    assert!(e.senses.is_empty());
    assert_eq!(e.translations.len(), 1);
    assert_eq!(e.translations[0].name_types, vec!["&surname;"]);
    assert_eq!(e.translations[0].details.len(), 2);
    assert_eq!(e.translations[0].details[0].text, "Tanaka");
    assert_eq!(e.translations[0].details[0].lang, None);
    assert_eq!(e.translations[0].details[1].lang.as_deref(), Some("fre"));
}

#[test]
fn header_version_comes_out_of_the_parse() {
    let xml = "<!-- JMdict created: 2026-10-10 --><JMdict><entry><ent_seq>1</ent_seq>\
        <r_ele><reb>あ</reb></r_ele></entry></JMdict>";
    let version = parse_reader(xml.as_bytes(), |_| {}).unwrap();
    assert_eq!(version.as_deref(), Some("2026-10-10"));
}

#[test]
fn missing_header_version_is_none() {
    let version = parse_reader(WORD.as_bytes(), |_| {}).unwrap();
    assert_eq!(version, None);
}

#[test]
fn multiple_entries_and_unknown_tags() {
    // Unknown/future tags are skipped, never fatal.
    let entries = parse_str(
        r#"<JMdict><entry><ent_seq>1</ent_seq><r_ele><reb>あ</reb></r_ele>
        <sense><pos>&n;</pos><gloss>a</gloss></sense><future_tag><nested>x</nested></future_tag></entry>
        <entry><ent_seq>2</ent_seq><r_ele><reb>い</reb></r_ele></entry></JMdict>"#,
    )
    .unwrap();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].ent_seq, 1);
    assert_eq!(entries[1].readings[0].reb, "い");
    assert!(entries[1].senses.is_empty());
}
