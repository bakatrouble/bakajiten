//! More exported-API tests (continued from the parent module).
use super::fixtures::*;
use dict::ffi::objects::*;
use dict::ffi::records::*;
use dict::gloss::priority::Priority;
use dict::gloss::record::{EntryRecord, KanjiElementRecord, ReadingElementRecord};
use dict::gloss::testhelp::ToyBlob;
use dict::gloss::{GLOSS_JMDICT_MAGIC, GLOSS_JMNEDICT_MAGIC};

#[test]
fn ffi_search_middle_finds_substrings() {
    let words = toy_words();
    // Mid-key span (neither prefix nor suffix of any key).
    let hits = words.search("ほんご".into(), SearchMode::Middle, 10);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].heading, "日本語");
    // Full-key query matches through the same tier in each file.
    let hits = words.search("たなか".into(), SearchMode::Middle, 10);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].heading, "田中");
    let hits = toy_names().search("たなか".into(), SearchMode::Middle, 10);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].heading, "田中");
    // Absent trigrams find nothing.
    assert!(
        words
            .search("ほんX".into(), SearchMode::Middle, 10)
            .is_empty()
    );
}

#[test]
fn ffi_search_meaning_finds_gloss_substrings() {
    let words = toy_words();
    // Mid-gloss span, case-insensitive.
    let hits = words.search_meaning_indices("apanes".into(), 0xFFFFFFFF);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].idx, 0);
    assert!(hits[0].chain.is_empty());
    let hits = words.search_meaning_indices("JAPANESE".into(), 0xFFFFFFFF);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].idx, 0);
    // The names file carries its own gloss ("Tanaka" surname).
    let names = toy_names();
    let hits = names.search_meaning_indices("tanaka".into(), 0xFFFFFFFF);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].idx, 0);
    // ... absent from the words file; empty query finds nothing.
    assert!(
        words
            .search_meaning_indices("tanaka".into(), 0xFFFFFFFF)
            .is_empty()
    );
    let hits = words.search_meaning_indices("rice".into(), 0xFFFFFFFF);
    assert_eq!(hits.len(), 1);
    assert!(words.search_meaning_indices("".into(), 10).is_empty());
    assert!(words.search_meaning_indices("zzz".into(), 10).is_empty());
}

#[test]
fn ffi_rejects_garbage_artifacts() {
    assert!(matches!(
        Dictionary::new(b"not a dictionary".to_vec()),
        Err(DictError::InvalidArtifact { .. })
    ));
    let empty_words = empty_artifact(GLOSS_JMDICT_MAGIC);
    let empty_names = empty_artifact(GLOSS_JMNEDICT_MAGIC);
    // Empty-but-valid artifacts construct fine (header only, no
    // validation): searches just come back empty.
    let empty = Dictionary::new(empty_words).unwrap();
    assert_eq!(empty.count(), 0);
    assert!(
        empty
            .search("日本".into(), SearchMode::Prefix, 10)
            .is_empty()
    );
    let empty = Dictionary::new(empty_names).unwrap();
    assert_eq!(empty.count(), 0);
    assert!(matches!(
        KanjiDictionary::new(b"not kanji".to_vec()),
        Err(DictError::InvalidArtifact { .. })
    ));
    assert!(matches!(
        Dictionary::from_path("/no/such/file.bin".into()),
        Err(DictError::InvalidArtifact { .. })
    ));
}

#[test]
fn ffi_from_path_searches_mapped_files() {
    let words = toy_words_path();
    let d = Dictionary::from_path(words).unwrap();
    assert_eq!(d.count(), 2);
    let hits = d.search("日本".into(), SearchMode::Prefix, 10);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].heading, "日本語");
}

#[test]
fn ffi_kanji_lookup_finds_metadata() {
    let k = KanjiDictionary::new(toy_kanji()).unwrap();
    assert_eq!(k.kanji_count(), 2);
    let hit = k.lookup("日".into()).unwrap();
    assert_eq!(hit.character, "日");
    assert_eq!(hit.on, vec!["ニチ", "ジツ"]);
    assert_eq!(hit.kun, vec!["ひ"]);
    assert_eq!(hit.meanings, vec!["day", "sun"]);
    assert_eq!(hit.grade, Some(1));
    assert_eq!(hit.jlpt, None);
    assert_eq!(hit.strokes, 1);
    assert_eq!(hit.parts, vec!["口", "一"]);
    let jis = hit.jis208.expect("toy has jis208");
    assert_eq!((jis.ku, jis.ten), (16, 1));
    assert_eq!(hit.nanori, vec!["あき"]);
    assert_eq!(hit.rad_names, vec!["ひ"]);
    assert_eq!(hit.chinese, vec!["ri4"]);
    assert_eq!(hit.korean, vec!["il"]);
    assert_eq!(hit.vietnamese, vec!["nhật"]);
    assert_eq!(hit.skip, vec!["4-4-3"]);
    assert!(!hit.skip_misgrade);
    assert_eq!(hit.four_corner, vec!["6010.0"]);
    assert_eq!(hit.deroo, vec!["1444"]);
    assert_eq!(hit.sh_desc, vec!["3k11.2"]);
    assert_eq!(hit.jis208_refs, vec!["1-48-19"]);
    assert!(hit.jis212.is_empty());
    assert!(hit.jis213.is_empty());
    assert!(hit.deroo_variant.is_empty());
    assert_eq!(hit.nelson_c, vec!["123"]);
    assert_eq!(hit.njecd, vec!["456"]);
    assert_eq!(hit.oneill, vec!["2078A"]);
    assert!(hit.s_h.is_empty());
    // Bare record resolves with empty metadata.
    let bare = k.lookup("一".into()).unwrap();
    assert!(bare.meanings.is_empty());
    assert!(bare.parts.is_empty());
    assert!(bare.jis208.is_none());
    // Missing, empty, and multi-char inputs all miss.
    assert!(k.lookup("本".into()).is_none());
    assert!(k.lookup("".into()).is_none());
    assert!(k.lookup("日本".into()).is_none());
}

#[test]
fn ffi_entry_at_serves_rows_on_demand() {
    let d = toy_words();
    let idx = d.search_indices("日本".into(), SearchMode::Prefix, 10);
    assert_eq!(idx.len(), 1);
    let e = d.entry_at(idx[0].idx).unwrap();
    assert_eq!(e.heading, "日本語");
    assert_eq!(e.reading, "にほんご");
    assert!(!e.is_name);
    let n = toy_names().entry_at(0).unwrap();
    assert!(n.is_name);
    assert_eq!(n.heading, "田中");
    assert!(d.entry_at(9999).is_none());
}

#[test]
fn ffi_search_deinflects_conjugated_forms() {
    let d = verb_dict();
    // (conjugated query, dictionary-form record index, reason).
    let cases = [
        ("たべた", 0, "past"),
        ("たべない", 0, "neg."),
        ("のんだ", 1, "past"),
        ("のんで", 1, "conjunctive"),
        ("たかかった", 2, "past"),
    ];
    for (query, idx, reason) in cases {
        let hits = d.search_indices(query.into(), SearchMode::Prefix, 10);
        assert_eq!(hits.len(), 1, "{query} finds one hit");
        assert_eq!(hits[0].idx, idx, "{query} finds record {idx}");
        assert_eq!(hits[0].chain, vec![reason.to_string()], "{query} chain");
        // The hit materializes through the normal row path.
        let entry = d.entry_at(hits[0].idx).unwrap();
        assert_eq!(entry.heading, ["食べる", "飲む", "高い"][idx as usize]);
    }
    // Class filter: the noun 食べる shares the たべる reading but
    // carries no verb class, so the conjugated query rejects it.
    let hits = d.search_indices("たべた".into(), SearchMode::Prefix, 10);
    assert!(hits.iter().all(|h| h.idx == 0));
    // Direct hits carry no chain and win over deinflected ones: the
    // dictionary-form query matches both verb and noun directly.
    let hits = d.search_indices("たべる".into(), SearchMode::Prefix, 10);
    assert_eq!(hits.len(), 2);
    assert!(hits.iter().all(|h| h.chain.is_empty()));
    // Unknown conjugations stay empty (no over-generation); the
    // passthrough exposes the unverified candidates instead.
    assert!(
        d.search_indices("xyz".into(), SearchMode::Prefix, 10)
            .is_empty()
    );
    let candidates = d.deinflect("たべた".into());
    assert!(
        candidates
            .iter()
            .any(|c| c.surface == "たべる" && c.chain == vec!["past".to_string()])
    );
}

#[test]
fn ffi_search_tiers_exact_deinflected_partial() {
    // たべる (v1 verb), たべた (noun), たべたて (noun): query たべた
    // hits all three tiers — exact, deinflected past, edge-partial.
    let mut blob = ToyBlob::new();
    let records = vec![
        word(&mut blob, 1, "たべる", "たべる", "&v1;", "to eat"),
        word(&mut blob, 2, "たべた", "たべた", "&n;", "ate (noun)"),
        word(&mut blob, 3, "たべたて", "たべたて", "&n;", "freshly eaten"),
    ];
    let raw = vec![
        vec!["たべる".into(), "たべる".into()],
        vec!["たべた".into(), "たべた".into()],
        vec!["たべたて".into(), "たべたて".into()],
    ];
    let dict = Dictionary::new(assemble(blob, records, raw, GLOSS_JMDICT_MAGIC)).unwrap();
    let hits = dict.search_indices("たべた".into(), SearchMode::Prefix, 10);
    assert_eq!(hits.len(), 3);
    assert_eq!(hits[0].idx, 1);
    assert!(hits[0].chain.is_empty());
    assert!(hits[0].matched.is_empty());
    assert_eq!(hits[1].idx, 0);
    assert_eq!(hits[1].chain, vec!["past".to_string()]);
    assert_eq!(hits[1].matched, "たべる");
    assert_eq!(hits[2].idx, 2);
    assert!(hits[2].chain.is_empty());
    assert!(hits[2].matched.is_empty());
}

#[test]
fn ffi_search_merged_bucket_orders_by_frequency() {
    // Same tier shape as above, but the verb carries frequency
    // (ichi1 on both forms): the single bucket orders by frequency,
    // so the deinflected verb leads the exact noun.
    let mut blob = ToyBlob::new();
    let prio = Priority::from_strs(["ichi1"]).0;
    let verb = EntryRecord {
        ent_seq: 1,
        jlpt: 0,
        kanji: vec![KanjiElementRecord {
            keb: pid(&mut blob, "たべる"),
            info: vec![],
            priorities: prio.clone(),
        }],
        readings: vec![ReadingElementRecord {
            reb: pid(&mut blob, "たべる"),
            nokanji: false,
            restricted_to: vec![],
            info: vec![],
            priorities: prio.clone(),
        }],
        senses: vec![sense(&mut blob, "&v1;", "to eat")],
    };
    let records = vec![
        verb,
        word(&mut blob, 2, "たべた", "たべた", "&n;", "ate (noun)"),
        word(&mut blob, 3, "たべたて", "たべたて", "&n;", "freshly eaten"),
    ];
    let raw = vec![
        vec!["たべる".into(), "たべる".into()],
        vec!["たべた".into(), "たべた".into()],
        vec!["たべたて".into(), "たべたて".into()],
    ];
    let dict = Dictionary::new(assemble(blob, records, raw, GLOSS_JMDICT_MAGIC)).unwrap();
    let hits = dict.search_indices("たべた".into(), SearchMode::Prefix, 10);
    assert_eq!(hits.len(), 3);
    assert_eq!(hits[0].idx, 0);
    assert_eq!(hits[0].chain, vec!["past".to_string()]);
    assert_eq!(hits[0].matched, "たべる");
    assert_eq!(hits[1].idx, 1);
    assert!(hits[1].chain.is_empty());
    assert_eq!(hits[2].idx, 2);
    assert!(hits[2].chain.is_empty());
}

#[test]
fn ffi_kanji_strokes_serve_polylines() {
    let k = KanjiDictionary::new(toy_kanji()).unwrap();
    let strokes = k.strokes("日".into());
    assert_eq!(strokes.len(), 1);
    assert_eq!(strokes[0].points.len(), 2);
    assert_eq!(
        (strokes[0].points[0].x, strokes[0].points[0].y),
        (10.0, 50.0)
    );
    // Bare and missing characters have no geometry.
    assert!(k.strokes("一".into()).is_empty());
    assert!(k.strokes("本".into()).is_empty());
    assert!(k.strokes("".into()).is_empty());
}

#[test]
fn ffi_kanji_containing_lists_part_users() {
    let k = KanjiDictionary::new(toy_kanji()).unwrap();
    assert_eq!(k.containing("口".into()), vec!["日"]);
    assert_eq!(k.containing("一".into()), vec!["日"]);
    // Bare record has no parts; multi-char and empty miss.
    assert!(k.containing("日".into()).is_empty());
    assert!(k.containing("日本".into()).is_empty());
    assert!(k.containing("".into()).is_empty());
}

#[test]
fn ffi_search_middle_scans_words() {
    let d = toy_words();
    let hits = d.search_middle("日".into(), 10);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].heading, "日本語");
    assert_eq!(d.search_middle("田".into(), 10)[0].heading, "田中");
    // Shared char across records, capped.
    assert_eq!(d.search_middle("本".into(), 10)[0].heading, "日本語");
    assert!(d.search_middle("本".into(), 0).is_empty());
    // Kana readings count (all keys, unlike the old keb scan);
    // empty and multi-char inputs still miss (kanji scope).
    assert_eq!(d.search_middle("な".into(), 10)[0].heading, "田中");
    assert_eq!(
        toy_names().search_middle("な".into(), 10)[0].heading,
        "田中"
    );
    assert!(d.search_middle("".into(), 10).is_empty());
    assert!(d.search_middle("日本".into(), 10).is_empty());
}
