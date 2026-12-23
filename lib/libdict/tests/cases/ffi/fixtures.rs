//! Fixture builders for the FFI boundary tests.
use dict::ffi::objects::Dictionary;
use dict::gloss::gloss_type::GlossType;
use dict::gloss::name_type::NameType;
use dict::gloss::pos::Pos;
use dict::gloss::record::{
    EntryRecord, GlossRecord, IndexRecord, KanjiElementRecord, ReadingElementRecord, SenseDetail,
    SenseRecord, record_freq,
};
use dict::gloss::search::to_key;
use dict::gloss::search::{normalize_jap, normalize_meaning};
use dict::gloss::testhelp::ToyBlob;
use dict::gloss::{DictIndex, GLOSS_JMDICT_MAGIC, GLOSS_JMNEDICT_MAGIC};
use dict::kanji::codes::{Deroo, FourCorner, Kuten, Nelson, Njecd, Oneill, ShDesc, Skip};
use dict::kanji::record::{Point, Stroke};
use dict::kanji::{KanjiFile, KanjiRecord, kanji_to_bytes};
use std::sync::Arc;

/// Test pool interning (mirrors pack-time first-occurrence order).
pub(crate) fn pid(blob: &mut ToyBlob, s: &str) -> u32 {
    blob.intern_key(s)
}

pub(crate) fn ke(blob: &mut ToyBlob, keb: &str) -> KanjiElementRecord {
    KanjiElementRecord {
        keb: pid(blob, keb),
        info: vec![],
        priorities: vec![],
    }
}

pub(crate) fn re(blob: &mut ToyBlob, reb: &str) -> ReadingElementRecord {
    ReadingElementRecord {
        reb: pid(blob, reb),
        nokanji: false,
        restricted_to: vec![],
        info: vec![],
        priorities: vec![],
    }
}

pub(crate) fn sense(blob: &mut ToyBlob, pos: &str, gloss: &str) -> SenseRecord {
    SenseRecord {
        glosses: vec![GlossRecord {
            typ: GlossType::Unspecified,
            text: blob.intern_str(gloss),
        }],
        detail: SenseDetail::packed_word(Pos::from_strs([pos]).0, vec![], vec![]),
        extras: None,
    }
}

pub(crate) fn name_sense(blob: &mut ToyBlob, gloss: &str) -> SenseRecord {
    SenseRecord {
        glosses: vec![GlossRecord {
            typ: GlossType::Unspecified,
            text: blob.intern_str(gloss),
        }],
        detail: SenseDetail::packed_name(NameType::from_strs(["&surname;"]).0),
        extras: None,
    }
}

/// Index rows from raw key strings (pack-time `build_index` input).
pub(crate) fn index_rows(raw: &[Vec<String>], reverse: bool) -> Vec<IndexRecord> {
    let mut index: Vec<IndexRecord> = raw
        .iter()
        .enumerate()
        .flat_map(|(i, keys)| {
            keys.iter().map(move |k| IndexRecord {
                key: if reverse {
                    to_key(&normalize_jap(&k.chars().rev().collect::<String>()))
                } else {
                    to_key(&normalize_jap(k))
                },
                record_idx: i as u32,
            })
        })
        .collect();
    index.sort_by_key(|e| e.key);
    index
}

/// Split artifact from toy entries plus raw keys (pack-time shape:
/// real indexes, flat key ids, entry offsets from frame lengths).
pub(crate) fn assemble(
    mut blob: ToyBlob,
    records: Vec<EntryRecord>,
    raw: Vec<Vec<String>>,
    magic: &[u8; 4],
) -> Vec<u8> {
    let mut key_ids = Vec::new();
    let mut key_offsets = Vec::with_capacity(records.len() + 1);
    for keys in &raw {
        key_offsets.push(key_ids.len() as u32);
        for k in keys {
            key_ids.push(pid(&mut blob, k));
        }
    }
    key_offsets.push(key_ids.len() as u32);
    let freqs = records
        .iter()
        .map(|r| record_freq(&r.kanji, &r.readings))
        .collect();
    let mut entry_offsets = Vec::with_capacity(records.len() + 1);
    let mut blob_len = 0u32;
    for e in &records {
        entry_offsets.push(blob_len);
        blob_len += postcard::to_allocvec(e).expect("encode").len() as u32;
    }
    entry_offsets.push(blob_len);
    let (trigrams, trigram_offsets, trigram_postings) = blob.gram_postings(&raw, normalize_jap);
    let mut meaning_keys: Vec<Vec<String>> = Vec::with_capacity(records.len());
    for e in &records {
        let mut texts = Vec::new();
        for sense in &e.senses {
            for g in &sense.glosses {
                texts.push(blob.slice(g.text).to_string());
            }
        }
        meaning_keys.push(texts);
    }
    let (meaning_trigrams, meaning_offsets, meaning_postings) =
        blob.gram_postings(&meaning_keys, normalize_meaning);
    let (pool, str_blob) = blob.finish();
    let index = DictIndex {
        version: "t".into(),
        pool,
        str_blob,
        forward_index: index_rows(&raw, false),
        reverse_index: index_rows(&raw, true),
        trigrams,
        trigram_offsets,
        trigram_postings,
        meaning_trigrams,
        meaning_offsets,
        meaning_postings,
        key_ids,
        key_offsets,
        freqs,
        entry_offsets,
    };
    dict::gloss::gloss_to_bytes(&index, &records, magic)
}

pub(crate) fn word(
    blob: &mut ToyBlob,
    ent_seq: u32,
    keb: &str,
    reb: &str,
    pos: &str,
    gloss: &str,
) -> EntryRecord {
    EntryRecord {
        ent_seq,
        jlpt: 0,
        kanji: vec![ke(&mut *blob, keb)],
        readings: vec![re(&mut *blob, reb)],
        senses: vec![sense(&mut *blob, pos, gloss)],
    }
}

pub(crate) fn indexed_words() -> Vec<u8> {
    let mut blob = ToyBlob::new();
    let records = vec![
        word(
            &mut blob,
            1000000,
            "日本語",
            "にほんご",
            "&n;",
            "Japanese (language)",
        ),
        word(&mut blob, 1000010, "田中", "たなか", "&n;", "rice field"),
    ];
    let raw = vec![
        vec!["日本語".into(), "にほんご".into()],
        vec!["田中".into(), "たなか".into()],
    ];
    assemble(blob, records, raw, GLOSS_JMDICT_MAGIC)
}

pub(crate) fn indexed_names() -> Vec<u8> {
    let mut blob = ToyBlob::new();
    let records = vec![EntryRecord {
        ent_seq: 5000000,
        jlpt: 0,
        kanji: vec![ke(&mut blob, "田中")],
        readings: vec![re(&mut blob, "たなか")],
        senses: vec![name_sense(&mut blob, "Tanaka")],
    }];
    let raw = vec![vec!["田中".into(), "たなか".into()]];
    assemble(blob, records, raw, GLOSS_JMNEDICT_MAGIC)
}

/// Valid-but-empty artifact (header only, no rows).
pub(crate) fn empty_artifact(magic: &[u8; 4]) -> Vec<u8> {
    dict::gloss::gloss_to_bytes(
        &DictIndex {
            version: "t".into(),
            pool: vec![],
            str_blob: vec![],
            forward_index: vec![],
            reverse_index: vec![],
            meaning_trigrams: vec![],
            meaning_offsets: vec![0],
            meaning_postings: vec![],
            trigrams: vec![],
            trigram_offsets: vec![0],
            trigram_postings: vec![],
            key_ids: vec![],
            key_offsets: vec![0],
            freqs: vec![],
            entry_offsets: vec![0],
        },
        &[],
        magic,
    )
}

pub(crate) fn toy_words() -> Arc<Dictionary> {
    Dictionary::new(indexed_words()).unwrap()
}

pub(crate) fn toy_names() -> Arc<Dictionary> {
    Dictionary::new(indexed_names()).unwrap()
}

/// Same toy words via a temp file (the Qt path-constructor flow).
/// Fresh path per call: parallel tests must never share one file.
pub(crate) fn toy_words_path() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let n = NEXT.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir();
    let words = dir.join(format!("ffi-test-words-{n}.bin"));
    std::fs::write(&words, indexed_words()).unwrap();
    words.to_str().unwrap().into()
}

pub(crate) fn toy_kanji() -> Vec<u8> {
    let mut rich = KanjiRecord::bare(
        '日',
        vec![Stroke::new(vec![
            Point::new(10.0, 50.0),
            Point::new(90.0, 50.0),
        ])],
    );
    rich.on = vec!["ニチ".into(), "ジツ".into()];
    rich.kun = vec!["ひ".into()];
    rich.meanings_en = vec!["day".into(), "sun".into()];
    rich.grade = Some(1);
    rich.parts = vec!['口', '一'];
    rich.jis208_code = Some([16, 1]);
    rich.nanori = vec!["あき".into()];
    rich.rad_names = vec!["ひ".into()];
    rich.chinese = vec!["ri4".into()];
    rich.korean = vec!["il".into()];
    rich.vietnamese = vec!["nhật".into()];
    rich.skip = vec![Skip {
        pattern: 4,
        first: 4,
        second: 3,
    }];
    rich.four_corner = vec![FourCorner {
        top_left: 6,
        top_right: 0,
        bottom_left: 1,
        bottom_right: 0,
        extra: 0,
    }];
    rich.deroo = vec![Deroo(1444)];
    rich.sh_desc = vec![ShDesc {
        radical_strokes: 3,
        radical: 'k',
        other_strokes: 11,
        index: 2,
    }];
    rich.jis208 = vec![Kuten {
        plane: 1,
        ku: 48,
        ten: 19,
    }];
    rich.nelson_c = vec![Nelson(123)];
    rich.njecd = vec![Njecd(456)];
    rich.oneill = vec![Oneill {
        num: 2078,
        suffix: Some('A'),
    }];
    let file = KanjiFile {
        kanjivg_version: "t".into(),
        kanjidic2_version: "t".into(),
        records: vec![rich, KanjiRecord::bare('一', vec![])],
    };
    kanji_to_bytes(&file)
}

/// Toy verb/adjective dictionary for deinflection tests: ichidan
/// 食べる, godan 飲む, i-adjective 高い, plus a class-less noun
/// sharing the たべる reading (the class filter must reject it for
/// conjugated queries).
pub(crate) fn indexed_verbs() -> Vec<u8> {
    let mut blob = ToyBlob::new();
    let records = vec![
        word(&mut blob, 2000000, "食べる", "たべる", "&v1;", "to eat"),
        word(&mut blob, 2000010, "飲む", "のむ", "&v5m;", "to drink"),
        word(&mut blob, 2000020, "高い", "たかい", "&adj-i;", "high"),
        word(
            &mut blob,
            2000030,
            "食べる",
            "たべる",
            "&n;",
            "eating (noun)",
        ),
    ];
    let raw = vec![
        vec!["食べる".into(), "たべる".into()],
        vec!["飲む".into(), "のむ".into()],
        vec!["高い".into(), "たかい".into()],
        vec!["食べる".into(), "たべる".into()],
    ];
    assemble(blob, records, raw, GLOSS_JMDICT_MAGIC)
}

pub(crate) fn verb_dict() -> Arc<Dictionary> {
    Dictionary::new(indexed_verbs()).unwrap()
}
