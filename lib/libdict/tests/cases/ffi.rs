//! Exported-API tests over toy artifacts (mirrors `ffi` precedent:
//! exercise the boundary, not the internals).
mod fixtures;
mod more;

use dict::ffi::objects::*;
use dict::ffi::records::*;
use dict::gloss::GLOSS_JMDICT_MAGIC;
use dict::gloss::field::Field;
use dict::gloss::gloss_type::GlossType;
use dict::gloss::inf::Inf;
use dict::gloss::misc::Misc;
use dict::gloss::name_type::NameType;
use dict::gloss::pos::Pos;
use dict::gloss::priority::Priority;
use dict::gloss::record::{
    EntryRecord, GlossRecord, KanjiElementRecord, LangSourceRecord, ReadingElementRecord,
    SenseDetail, SenseExtras, SenseRecord,
};
use dict::gloss::testhelp::ToyBlob;
use fixtures::*;

#[test]
fn ffi_search_dedupes_split_key_hits() {
    // Record 0 matches through two keys with record 1's key ordered
    // between them: key order yields [0, 1, 0], and only the
    // post-sort dedup collapses it to one row per record.
    let mut blob = ToyBlob::new();
    let records = vec![
        word(&mut blob, 1, "あa00000", "あz00000", "&n;", "first"),
        word(&mut blob, 2, "あm00000", "あm00000", "&n;", "second"),
    ];
    let raw = vec![
        vec!["あa00000".into(), "あz00000".into()],
        vec!["あm00000".into(), "あm00000".into()],
    ];
    let dict = Dictionary::new(assemble(blob, records, raw, GLOSS_JMDICT_MAGIC)).unwrap();
    let hits = dict.search_indices("あ".into(), SearchMode::Prefix, 0xFFFFFFFF);
    // Relevance order (not file order): equal scores tie-break on
    // the kana (あm… < あz…), so record 1 leads.
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].idx, 1);
    assert_eq!(hits[1].idx, 0);
}

#[test]
fn ffi_gloss_version_reads_packed_stamp() {
    assert_eq!(gloss_version(toy_words_path()).unwrap(), "t");
}

#[test]
fn ffi_gloss_version_rejects_missing_file() {
    assert!(gloss_version("/nonexistent/bakajiten-version-test.bin".into()).is_err());
}

#[test]
fn ffi_kanji_versions_read_packed_stamps() {
    let path = std::env::temp_dir().join("ffi-test-kanji-versions.bin");
    std::fs::write(&path, toy_kanji()).unwrap();
    let v = kanji_versions(path.to_str().unwrap().into()).unwrap();
    assert_eq!(v.kanjidic2, "t");
    assert_eq!(v.kanjivg, "t");
}

#[test]
fn ffi_kanji_version_reports_latest_date() {
    use dict::kanji::KanjiFile;
    let stamp = |kanjivg: &str, kanjidic2: &str| {
        let path = std::env::temp_dir().join(format!(
            "ffi-test-kanji-version-{kanjivg}-{kanjidic2}.bin",
            kanjivg = kanjivg.replace('/', "_"),
            kanjidic2 = kanjidic2.replace('/', "_"),
        ));
        let file = KanjiFile {
            kanjivg_version: kanjivg.into(),
            kanjidic2_version: kanjidic2.into(),
            records: vec![],
        };
        std::fs::write(&path, dict::kanji::kanji_to_bytes(&file)).unwrap();
        kanji_version(path.to_str().unwrap().into()).unwrap()
    };
    assert_eq!(stamp("2026-07-14", "2026-10-10"), "2026-10-10");
    assert_eq!(stamp("2026-10-10", "2026-07-14"), "2026-10-10");
    assert_eq!(stamp("unknown", "2026-10-10"), "2026-10-10");
    assert_eq!(stamp("unknown", "unknown"), "unknown");
}

#[test]
fn ffi_search_finds_prefix_hits_with_content() {
    let d = toy_words();
    assert_eq!(d.count(), 2);
    let hits = d.search("日本".into(), SearchMode::Prefix, 10);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].heading, "日本語");
    assert_eq!(hits[0].reading, "にほんご");
    assert!(!hits[0].is_name);
    assert_eq!(hits[0].ent_seq, 1000000);
    assert_eq!(hits[0].senses.len(), 1);
    assert_eq!(hits[0].senses[0].pos, vec![Pos::N as u8]);
    assert_eq!(hits[0].senses[0].glosses, vec!["Japanese (language)"]);
}

#[test]
fn ffi_labels_resolve_indices() {
    assert_eq!(pos_label(Pos::N as u8), "&n;");
    assert_eq!(name_type_label(NameType::Surname as u8), "&surname;");
    assert_eq!(field_label(Field::Buddh as u8), "&Buddh;");
    assert_eq!(misc_label(Misc::Abbr as u8), "&abbr;");
    assert_eq!(pos_label(83), "");
    assert_eq!(name_type_label(25), "");
    assert_eq!(field_label(96), "");
    assert_eq!(misc_label(52), "");
}

#[test]
fn ffi_descriptions_resolve_indices() {
    assert_eq!(pos_description(Pos::V1 as u8), "Ichidan verb");
    assert_eq!(
        name_type_description(NameType::Surname as u8),
        "family or surname"
    );
    assert_eq!(field_description(Field::Comp as u8), "computing");
    assert_eq!(
        misc_description(Misc::Uk as u8),
        "word usually written using kana alone"
    );
    assert_eq!(pos_description(83), "");
    assert_eq!(name_type_description(25), "");
    assert_eq!(field_description(96), "");
    assert_eq!(misc_description(52), "");
}

#[test]
fn ffi_sense_carries_field_and_misc() {
    // Words-side tags ride the boundary as indices; names carry
    // none (empty, never garbage).
    let mut blob = ToyBlob::new();
    let word = SenseRecord {
        glosses: vec![GlossRecord {
            typ: GlossType::Unspecified,
            text: blob.intern_str("temple"),
        }],
        detail: SenseDetail::packed_word(
            Pos::from_strs(["&n;"]).0,
            Field::from_strs(["&Buddh;"]).0,
            Misc::from_strs(["&arch;"]).0,
        ),
        extras: None,
    };
    assert_eq!(word.field_indices(), vec![Field::Buddh as u8]);
    let name = SenseRecord {
        glosses: vec![GlossRecord {
            typ: GlossType::Unspecified,
            text: blob.intern_str("Tanaka"),
        }],
        detail: SenseDetail::packed_name(NameType::from_strs(["&surname;"]).0),
        extras: None,
    };
    assert!(name.field_indices().is_empty());
    assert!(name.misc_indices().is_empty());
}

#[test]
fn ffi_entry_carries_elements_and_extras() {
    let mut blob = ToyBlob::new();
    let keb = blob.intern_key("日本語");
    let reb = blob.intern_key("にほんご");
    let text = |b: &mut ToyBlob, s: &str| b.intern_str(s);
    let entry = EntryRecord {
        ent_seq: 1,
        jlpt: 5,
        kanji: vec![KanjiElementRecord {
            keb,
            info: Inf::from_strs(["&ateji;"]).0,
            priorities: Priority::from_strs(["news1"]).0,
        }],
        readings: vec![ReadingElementRecord {
            reb,
            nokanji: false,
            restricted_to: vec![text(&mut blob, "日本語")],
            info: vec![],
            priorities: vec![],
        }],
        senses: vec![SenseRecord {
            glosses: vec![GlossRecord {
                typ: GlossType::Unspecified,
                text: text(&mut blob, "Japanese"),
            }],
            detail: SenseDetail::packed_word(Pos::from_strs(["&n;"]).0, vec![], vec![]),
            extras: SenseExtras::packed(
                vec![text(&mut blob, "日本語")],
                vec![],
                vec![text(&mut blob, "日本")],
                vec![text(&mut blob, "外国語")],
                vec![text(&mut blob, "note")],
                vec![LangSourceRecord {
                    lang: Some(text(&mut blob, "eng")),
                    text: text(&mut blob, "source"),
                }],
            ),
        }],
    };
    let (pool, str_blob) = blob.finish();
    let pool_bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&pool).expect("encode");
    let archived = rkyv::access::<
        rkyv::Archived<Vec<dict::gloss::record::StrRef>>,
        rkyv::rancor::Error,
    >(&pool_bytes)
    .expect("view");
    let got = DictEntry::from_native(&entry, archived, &str_blob, false);
    assert_eq!(got.heading, "日本語");
    assert_eq!(got.jlpt, 5);
    assert_eq!(got.kanji.len(), 1);
    assert_eq!(got.kanji[0].keb, "日本語");
    assert_eq!(got.kanji[0].info, vec![Inf::Ateji as u8]);
    assert_eq!(got.kanji[0].priorities, vec!["news1"]);
    assert_eq!(got.readings[0].restricted_to, vec!["日本語"]);
    assert!(!got.readings[0].nokanji);
    let sense = &got.senses[0];
    assert_eq!(sense.xref, vec!["日本"]);
    assert_eq!(sense.ant, vec!["外国語"]);
    assert_eq!(sense.stagk, vec!["日本語"]);
    assert!(sense.stagr.is_empty());
    assert_eq!(sense.info, vec!["note"]);
    assert_eq!(sense.sources.len(), 1);
    assert_eq!(sense.sources[0].lang, Some("eng".into()));
    assert_eq!(sense.sources[0].text, "source");
    assert_eq!(inf_label(Inf::Ateji as u8), "&ateji;");
    assert_eq!(inf_label(11), "");
}

#[test]
fn ffi_search_suffix_and_toggles() {
    let words = toy_words();
    let hits = words.search("語".into(), SearchMode::Suffix, 10);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].heading, "日本語");
    // Prefix query is not a suffix hit.
    assert!(
        words
            .search("日本".into(), SearchMode::Suffix, 10)
            .is_empty()
    );
    // The names file carries the surname separately.
    let names = toy_names();
    let hits = names.search("田中".into(), SearchMode::Prefix, 10);
    assert_eq!(hits.len(), 1);
    assert!(hits[0].is_name);
    // ... while the words file holds the rice-field word.
    let hits = words.search("田中".into(), SearchMode::Prefix, 10);
    assert_eq!(hits.len(), 1);
    assert!(!hits[0].is_name);
    // Cap truncates within the file.
    let hits = words.search("田".into(), SearchMode::Prefix, 1);
    assert_eq!(hits.len(), 1);
    assert!(!hits[0].is_name);
    // Empty query and zero cap return empty without scanning.
    assert!(words.search("".into(), SearchMode::Prefix, 10).is_empty());
    assert!(
        words
            .search("日本".into(), SearchMode::Prefix, 0)
            .is_empty()
    );
}

#[test]
fn ffi_search_exact_matches_forms_only() {
    let d = toy_words();
    // Exact key: the record, no partials around it.
    let hits = d.search("日本語".into(), SearchMode::Exact, 10);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].heading, "日本語");
    // Prefix of a key is not an exact hit.
    assert!(d.search("日本".into(), SearchMode::Exact, 10).is_empty());
    // Conjugated forms stay out (no deinflection bucket).
    let verbs = verb_dict();
    assert!(
        verbs
            .search("たべた".into(), SearchMode::Exact, 10)
            .is_empty()
    );
    // ... while the dictionary form itself still hits (verb and
    // noun share the key — exact is per key, not per record).
    let hits = verbs.search("たべる".into(), SearchMode::Exact, 10);
    assert_eq!(hits.len(), 2);
    assert!(hits.iter().all(|h| h.heading == "食べる"));
}
