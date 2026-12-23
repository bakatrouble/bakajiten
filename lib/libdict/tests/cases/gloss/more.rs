use dict::gloss::file::{GLOSS_JMDICT_MAGIC, gloss_to_bytes};
use dict::gloss::name_type::NameType;
use dict::gloss::pos::Pos;
use dict::gloss::record::{EntryRecord, KanjiElementRecord};
use dict::gloss::search::{ArchivedDictionaryFile, SearchType, normalize_jap};
use dict::gloss::testhelp::ToyBlob;
use dict::gloss::view::gloss_view;

use super::fixtures::*;

/// Worked acceptance chains: each query
/// must produce the dictionary form with the documented reason
/// chain (engine-level — no dictionary verification here).
#[test]
fn deinflect_walks_doc_chains() {
    use dict::gloss::deinflect::deinflect;
    // (query, dictionary form, reason chain).
    let chains = [
        ("たべた", "たべる", vec!["past"]),
        ("のんで", "のむ", vec!["conjunctive"]),
        ("きって", "きる", vec!["conjunctive"]),
        ("いって", "いく", vec!["conjunctive"]),
        ("たべない", "たべる", vec!["neg."]),
        ("かわない", "かう", vec!["neg."]),
        ("たべよう", "たべる", vec!["volitional / tentative"]),
        ("かこう", "かく", vec!["volitional / tentative"]),
        ("たべられる", "たべる", vec!["potential / passive"]),
        ("たべさせる", "たべる", vec!["causative"]),
        (
            "たべさせられた",
            "たべる",
            vec!["past", "potential / passive", "causative"],
        ),
        ("かかされる", "かかる", vec!["passive", "causative"]),
        ("かかす", "かかる", vec!["causative"]),
        ("きて", "くる", vec!["conjunctive"]),
        ("して", "する", vec!["conjunctive"]),
        (
            "きてください",
            "くる",
            vec!["ください strip", "conjunctive"],
        ),
        ("たべてる", "たべる", vec!["continuous", "conjunctive"]),
        (
            "たべちゃう",
            "たべる",
            vec!["finished / bothersome", "conjunctive"],
        ),
        (
            "いっとく",
            "いく",
            vec!["do in advance / keep ~ing", "conjunctive"],
        ),
        ("しています", "する", vec!["polite progressive suru"]),
        (
            "かかせていただきます",
            "かかる",
            vec!["humble", "conjunctive", "command", "causative"],
        ),
        ("たかかった", "たかい", vec!["past"]),
        ("たかくて", "たかい", vec!["conjunctive"]),
        ("たかければ", "たかい", vec!["-ba conditional"]),
        ("たべなければ", "たべる", vec!["-ba conditional", "neg."]),
        (
            "いかなきゃ",
            "いく",
            vec!["must / neg. -ba cond.", "-ba conditional", "neg."],
        ),
        (
            "いかなければならない",
            "いく",
            vec!["obligation", "-ba conditional", "neg."],
        ),
    ];
    for (query, surface, chain) in chains {
        let hit = deinflect(query).into_iter().find(|c| c.surface == surface);
        assert!(hit.is_some(), "{query} reaches {surface}");
        assert_eq!(hit.expect("found").chain, chain, "{query} chain");
    }
}

/// Same-surface derivations union their claims: たべられる reaches
/// たべる as godan-5r and as ichidan, and the class filter needs
/// the ichidan claim to keep the 食べる hit.
#[test]
fn deinflect_unions_same_surface_claims() {
    use dict::gloss::deinflect::{InflClass, deinflect};
    let hit = deinflect("たべられる")
        .into_iter()
        .find(|c| c.surface == "たべる")
        .expect("candidate");
    assert!(hit.classes.contains(InflClass::V1));
    assert!(hit.classes.contains(InflClass::V5r));
}

/// No bare-す peel: てす once reached てる/て/くる through the old
/// generic す→る inversion plus the bare て→くる hop, showing
/// 来る・繰る・照る・抉る as deinflected hits for a non-form. The
/// peel now needs an a-row stem (かかす→かかる) and the bare
/// て/た→くる hops are gone (くる's own forms are きて/きた).
#[test]
fn deinflect_rejects_bare_su_peel() {
    use dict::gloss::deinflect::deinflect;
    let surfaces: Vec<String> = deinflect("てす").into_iter().map(|c| c.surface).collect();
    assert!(!surfaces.contains(&"てる".to_string()), "てす reached てる: {surfaces:?}");
    assert!(!surfaces.contains(&"て".to_string()), "てす reached て: {surfaces:?}");
    assert!(!surfaces.contains(&"くる".to_string()), "てす reached くる: {surfaces:?}");
}

/// Every tag variant carries a non-empty tooltip description
/// (transcribed from the variant docs; the exhaustive matches in
/// `description()` fail to compile on drift).
#[test]
fn tag_descriptions_cover_all_tables() {
    use dict::gloss::field::Field;
    use dict::gloss::misc::Misc;
    for i in 0..=u8::MAX {
        if let Some(tag) = Pos::from_index(i) {
            assert!(!tag.description().is_empty(), "pos {i}");
        }
        if let Some(tag) = Misc::from_index(i) {
            assert!(!tag.description().is_empty(), "misc {i}");
        }
        if let Some(tag) = Field::from_index(i) {
            assert!(!tag.description().is_empty(), "field {i}");
        }
        if let Some(tag) = NameType::from_index(i) {
            assert!(!tag.description().is_empty(), "name {i}");
        }
    }
    // Spot checks (doc-transcription fidelity).
    assert_eq!(Pos::from_strs(["&v1;"]).0[0].description(), "Ichidan verb");
    assert_eq!(
        Misc::from_strs(["&uk;"]).0[0].description(),
        "word usually written using kana alone"
    );
    assert_eq!(Field::from_strs(["&comp;"]).0[0].description(), "computing");
    assert_eq!(
        NameType::from_strs(["&surname;"]).0[0].description(),
        "family or surname"
    );
}

#[test]
fn middle_search_finds_substrings() {
    let mut buf = rkyv::util::AlignedVec::<16>::new();
    let view = indexed_view(&mut buf);
    // Mid-key spans (trigram path): kanji form and reading alike.
    assert_eq!(view.index.search(SearchType::Middle, "本語", 10), vec![0]);
    assert_eq!(view.index.search(SearchType::Middle, "ほんご", 10), vec![0]);
    assert_eq!(view.index.search(SearchType::Middle, "日本語", 10), vec![0]);
    assert_eq!(view.index.search(SearchType::Middle, "たなか", 10), vec![1]);
}

#[test]
fn middle_search_rejects_missing_trigrams() {
    let mut buf = rkyv::util::AlignedVec::<16>::new();
    let view = indexed_view(&mut buf);
    // Every trigram must post: one absent trigram empties the hit.
    assert!(
        view.index
            .search(SearchType::Middle, "にほんごX", 10)
            .is_empty()
    );
    assert!(
        view.index
            .search(SearchType::Middle, "本語X", 10)
            .is_empty()
    );
}

#[test]
fn middle_search_verifies_shared_trigrams() {
    // All query trigrams post in record 0, but the query itself is
    // absent (order differs): intersection filters, verification
    // rejects — shared trigrams never imply containment.
    let mut blob = ToyBlob::new();
    let entry = |blob: &mut ToyBlob, keb: &str| EntryRecord {
        ent_seq: 1,
        jlpt: 0,
        kanji: vec![KanjiElementRecord {
            keb: pid(blob, keb),
            info: vec![],
            priorities: vec![],
        }],
        readings: vec![],
        senses: vec![],
    };
    let entries = vec![entry(&mut blob, "あいあい"), entry(&mut blob, "おはよう")];
    let raw = vec![vec!["あいあい".to_string()], vec!["おはよう".to_string()]];
    let index = toy_index(blob, &entries, &raw, false);
    let mut buf = rkyv::util::AlignedVec::<16>::new();
    buf.extend_from_slice(&gloss_to_bytes(&index, &entries, GLOSS_JMDICT_MAGIC));
    let view = gloss_view(&buf, GLOSS_JMDICT_MAGIC).unwrap();
    assert_eq!(view.index.search(SearchType::Middle, "あいあ", 10), vec![0]);
    assert!(
        view.index
            .search(SearchType::Middle, "いあいあ", 10)
            .is_empty()
    );
}

#[test]
fn middle_search_scans_short_queries() {
    let mut buf = rkyv::util::AlignedVec::<16>::new();
    let view = indexed_view(&mut buf);
    // Sub-trigram queries carry no trigrams: bounded scan instead.
    assert_eq!(view.index.search(SearchType::Middle, "本", 10), vec![0]);
    assert_eq!(view.index.search(SearchType::Middle, "たな", 10), vec![1]);
    assert_eq!(view.index.search(SearchType::Middle, "本", 1), vec![0]);
    assert!(view.index.search(SearchType::Middle, "zz", 10).is_empty());
}

#[test]
fn trigram_postings_shape_holds() {
    // Unique sorted grams, n+1 offsets, ascending postings.
    let mut blob = ToyBlob::new();
    let (grams, offsets, postings) = blob.gram_postings(
        &[vec!["あいうえお".to_string(), "あい".to_string()]],
        normalize_jap,
    );
    assert_eq!(offsets.len(), grams.len() + 1);
    assert_eq!(*offsets.last().unwrap() as usize, postings.len());
    for w in offsets.windows(2) {
        let (s, e) = (w[0] as usize, w[1] as usize);
        assert!(postings[s..e].windows(2).all(|p| p[0] <= p[1]));
    }
    let (_, bytes) = blob.finish();
    let contents: Vec<&str> = grams
        .iter()
        .map(|g| {
            let (o, l) = (g.offset as usize, g.len as usize);
            std::str::from_utf8(&bytes[o..o + l]).expect("whole grams")
        })
        .collect();
    let mut sorted = contents.clone();
    sorted.sort_unstable();
    assert_eq!(contents, sorted);
    // Short keys contribute nothing.
    let mut blob = ToyBlob::new();
    let (grams, _, _) = blob.gram_postings(&[vec!["あい".to_string()]], normalize_jap);
    assert!(grams.is_empty());
}

#[test]
fn meaning_search_finds_gloss_substrings() {
    let mut buf = rkyv::util::AlignedVec::<16>::new();
    let view = meaning_view(&mut buf);
    // Mid-gloss spans (meaning trigram path), case-insensitive.
    assert_eq!(view.index.search_meaning(view.blob, "apanes", 10), vec![0]);
    assert_eq!(
        view.index.search_meaning(view.blob, "JAPANESE", 10),
        vec![0]
    );
    assert_eq!(
        view.index.search_meaning(view.blob, "rice field", 10),
        vec![1]
    );
}

#[test]
fn meaning_search_rejects_and_falls_back() {
    let mut buf = rkyv::util::AlignedVec::<16>::new();
    let view = meaning_view(&mut buf);
    assert!(view.index.search_meaning(view.blob, "zzz", 10).is_empty());
    // Sub-trigram queries scan instead.
    assert_eq!(view.index.search_meaning(view.blob, "fi", 10), vec![1]);
}
