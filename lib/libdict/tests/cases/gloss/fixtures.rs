use dict::gloss::file::{DictIndex, GLOSS_JMDICT_MAGIC, gloss_to_bytes};
use dict::gloss::gloss_type::GlossType;
use dict::gloss::pos::Pos;
use dict::gloss::priority::Priority;
use dict::gloss::record::{
    EntryRecord, GlossRecord, IndexRecord, KanjiElementRecord, ReadingElementRecord, SenseDetail,
    SenseRecord,
};
use dict::gloss::search::{normalize_jap, normalize_meaning, to_key};
use dict::gloss::testhelp::ToyBlob;
use dict::gloss::view::{GlossView, gloss_view};

/// Test pool interning (mirrors pack-time first-occurrence order).
pub(super) fn pid(blob: &mut ToyBlob, s: &str) -> u32 {
    blob.intern_key(s)
}

pub(super) fn toy_entry(blob: &mut ToyBlob) -> EntryRecord {
    EntryRecord {
        ent_seq: 1000000,
        jlpt: 0,
        kanji: vec![KanjiElementRecord {
            keb: pid(blob, "日本語"),
            info: vec![],
            priorities: vec![Priority::Ichi1],
        }],
        readings: vec![ReadingElementRecord {
            reb: pid(blob, "にほんご"),
            nokanji: false,
            restricted_to: vec![],
            info: vec![],
            priorities: vec![Priority::Ichi1],
        }],
        senses: vec![SenseRecord {
            glosses: vec![GlossRecord {
                typ: GlossType::Unspecified,
                text: blob.intern_str("Japanese (language)"),
            }],
            detail: SenseDetail::packed_word(Pos::from_strs(["&n;"]).0, vec![], vec![]),
            extras: None,
        }],
    }
}

/// Index for `entries` with `raw_keys` (pack-time shape: real key ids
/// plus entry offsets from postcard frame lengths).
pub(super) fn toy_index(
    mut blob: ToyBlob,
    entries: &[EntryRecord],
    raw_keys: &[Vec<String>],
    reverse: bool,
) -> DictIndex {
    let mut index: Vec<IndexRecord> = raw_keys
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
    let (forward_index, reverse_index) = if reverse {
        (vec![], index)
    } else {
        (index, vec![])
    };
    let (trigrams, trigram_offsets, trigram_postings) = blob.gram_postings(raw_keys, normalize_jap);
    // Meaning grams over the entries' gloss text (pack resolves
    // frame refs through the blob, same as finish()).
    let mut meaning_keys: Vec<Vec<String>> = Vec::with_capacity(entries.len());
    for e in entries {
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
    let mut key_ids = Vec::new();
    let mut key_offsets = Vec::with_capacity(entries.len() + 1);
    for keys in raw_keys {
        key_offsets.push(key_ids.len() as u32);
        for k in keys {
            key_ids.push(pid(&mut blob, k));
        }
    }
    key_offsets.push(key_ids.len() as u32);
    let freqs = entries
        .iter()
        .map(|r| dict::gloss::record::record_freq(&r.kanji, &r.readings))
        .collect();
    let mut entry_offsets = Vec::with_capacity(entries.len() + 1);
    let mut blob_len = 0u32;
    for e in entries {
        entry_offsets.push(blob_len);
        blob_len += postcard::to_allocvec(e).expect("encode").len() as u32;
    }
    entry_offsets.push(blob_len);
    let (pool, str_blob) = blob.finish();
    DictIndex {
        version: "2026-10-10".into(),
        pool,
        str_blob,
        forward_index,
        reverse_index,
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
    }
}

pub(super) fn toy_pieces() -> (DictIndex, Vec<EntryRecord>) {
    let mut blob = ToyBlob::new();
    let entries = vec![toy_entry(&mut blob)];
    let raw = vec![vec![]];
    let index = toy_index(blob, &entries, &raw, false);
    (index, entries)
}

pub(super) fn toy_bytes() -> Vec<u8> {
    let (index, entries) = toy_pieces();
    gloss_to_bytes(&index, &entries, GLOSS_JMDICT_MAGIC)
}

/// Two entries with a real packed-style index, shared by the trait
/// search tests.
pub(super) fn indexed_pieces() -> (DictIndex, Vec<EntryRecord>) {
    let mut blob = ToyBlob::new();
    let entry = |blob: &mut ToyBlob, ent_seq, keb: &str, reb: &str| EntryRecord {
        ent_seq,
        jlpt: 0,
        kanji: vec![KanjiElementRecord {
            keb: pid(blob, keb),
            info: vec![],
            priorities: vec![],
        }],
        readings: vec![ReadingElementRecord {
            reb: pid(blob, reb),
            nokanji: false,
            restricted_to: vec![],
            info: vec![],
            priorities: vec![],
        }],
        senses: vec![],
    };
    let entries = vec![
        entry(&mut blob, 1000000, "日本語", "にほんご"),
        entry(&mut blob, 1000010, "田中", "たなか"),
    ];
    let raw = vec![
        vec!["日本語".to_string(), "にほんご".to_string()],
        vec!["田中".to_string(), "たなか".to_string()],
    ];
    let index = toy_index(blob, &entries, &raw, false);
    (index, entries)
}

/// Zero-copy view over `buf` (caller keeps `buf` alive).
pub(super) fn indexed_view(buf: &mut rkyv::util::AlignedVec<16>) -> GlossView<'_> {
    let (index, entries) = indexed_pieces();
    buf.extend_from_slice(&gloss_to_bytes(&index, &entries, GLOSS_JMDICT_MAGIC));
    gloss_view(buf, GLOSS_JMDICT_MAGIC).unwrap()
}

/// Gloss-bearing pieces for meaning search (the shared trait
/// toys carry keys only).
pub(super) fn meaning_pieces() -> (DictIndex, Vec<EntryRecord>) {
    let mut blob = ToyBlob::new();
    let entry = |blob: &mut ToyBlob, ent_seq, keb: &str, gloss: &str| EntryRecord {
        ent_seq,
        jlpt: 0,
        kanji: vec![KanjiElementRecord {
            keb: pid(blob, keb),
            info: vec![],
            priorities: vec![],
        }],
        readings: vec![],
        senses: vec![SenseRecord {
            glosses: vec![GlossRecord {
                typ: GlossType::Unspecified,
                text: blob.intern_str(gloss),
            }],
            detail: None,
            extras: None,
        }],
    };
    let entries = vec![
        entry(&mut blob, 1, "日本語", "Japanese (language)"),
        entry(&mut blob, 2, "田中", "rice field"),
    ];
    let raw = vec![vec!["日本語".to_string()], vec!["田中".to_string()]];
    let index = toy_index(blob, &entries, &raw, false);
    (index, entries)
}

pub(super) fn meaning_view(buf: &mut rkyv::util::AlignedVec<16>) -> GlossView<'_> {
    let (index, entries) = meaning_pieces();
    buf.extend_from_slice(&gloss_to_bytes(&index, &entries, GLOSS_JMDICT_MAGIC));
    gloss_view(buf, GLOSS_JMDICT_MAGIC).unwrap()
}
