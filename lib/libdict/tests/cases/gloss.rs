use dict::gloss::file::{GLOSS_JMDICT_MAGIC, GLOSS_JMNEDICT_MAGIC, gloss_to_bytes};
use dict::gloss::name_type::NameType;
use dict::gloss::priority::Priority;
use dict::gloss::record::{EntryRecord, KanjiElementRecord, SenseDetail, SenseExtras, record_freq};
use dict::gloss::search::{ArchivedDictionaryFile, SearchType, to_key};
use dict::gloss::testhelp::ToyBlob;
use dict::gloss::view::{decode_entry, gloss_from_bytes, gloss_header, gloss_view};

mod fixtures;
mod more;

use fixtures::*;

#[test]
fn gloss_roundtrip_is_exact() {
    let (index, entries) = toy_pieces();
    let (back_index, back_entries) = gloss_from_bytes(
        &gloss_to_bytes(&index, &entries, GLOSS_JMDICT_MAGIC),
        GLOSS_JMDICT_MAGIC,
    )
    .unwrap();
    assert_eq!(back_index, index);
    assert_eq!(back_entries, entries);
}

#[test]
fn gloss_rejects_garbage() {
    assert!(gloss_from_bytes(b"", GLOSS_JMDICT_MAGIC).is_err());
    assert!(gloss_from_bytes(b"GLD1", GLOSS_JMDICT_MAGIC).is_err());
    let full = toy_bytes();
    for len in 0..full.len() {
        assert!(
            gloss_from_bytes(&full[..len], GLOSS_JMDICT_MAGIC).is_err(),
            "len={len}"
        );
    }
    let mut long = full.clone();
    long.extend_from_slice(b"junk");
    assert!(
        gloss_from_bytes(&long, GLOSS_JMDICT_MAGIC)
            .unwrap_err()
            .contains("trailing")
    );
}

#[test]
fn gloss_rejects_sibling_magic() {
    // The point of the split: a JMdict artifact must not decode as
    // JMnedict input and vice versa.
    let words = toy_bytes();
    assert!(gloss_header(&words, GLOSS_JMNEDICT_MAGIC).is_err());
    assert!(
        gloss_from_bytes(&words, GLOSS_JMNEDICT_MAGIC)
            .unwrap_err()
            .contains("magic")
    );
    let mut aligned = rkyv::util::AlignedVec::<16>::new();
    aligned.extend_from_slice(&words);
    assert!(gloss_view(&aligned, GLOSS_JMNEDICT_MAGIC).is_err());
}

#[test]
fn gloss_view_reads_index_without_decoding() {
    let mut aligned = rkyv::util::AlignedVec::<16>::new();
    aligned.extend_from_slice(&toy_bytes());
    let view = gloss_view(&aligned, GLOSS_JMDICT_MAGIC).unwrap();
    assert_eq!(view.index.version, "2026-10-10");
    assert_eq!(view.index.len(), 1);
    assert_eq!(view.index.pool_str(0), "日本語");
    let frame = view.index.entry_frame(view.blob, 0).expect("frame");
    let entry = decode_entry(frame).unwrap();
    assert_eq!(entry.ent_seq, 1000000);
    assert_eq!(view.index.pool_str(entry.kanji[0].keb), "日本語");
    assert_eq!(view.index.pool_str(entry.readings[0].reb), "にほんご");
    assert_eq!(entry.senses[0].tag_entities(), vec!["&n;"]);
    assert_eq!(
        view.index.str_text(&entry.senses[0].glosses[0].text),
        "Japanese (language)"
    );
}

#[test]
fn gloss_view_from_mmap() {
    let path = std::env::temp_dir().join("gloss-view-test.bin");
    std::fs::write(&path, toy_bytes()).unwrap();
    let file = std::fs::File::open(&path).unwrap();
    // SAFETY: the file is not mutated while mapped.
    let map = unsafe { memmap2::Mmap::map(&file).unwrap() };
    let view = gloss_view(&map, GLOSS_JMDICT_MAGIC).unwrap();
    assert_eq!(view.index.len(), 1);
    let frame = view.index.entry_frame(view.blob, 0).expect("frame");
    assert_eq!(decode_entry(frame).unwrap().ent_seq, 1000000);
    drop(map);
    std::fs::remove_file(&path).ok();
}

#[test]
fn entry_frame_rejects_out_of_range() {
    let mut aligned = rkyv::util::AlignedVec::<16>::new();
    aligned.extend_from_slice(&toy_bytes());
    let view = gloss_view(&aligned, GLOSS_JMDICT_MAGIC).unwrap();
    assert!(view.index.entry_frame(view.blob, 1).is_none());
    assert!(decode_entry(b"\xff\xff").is_err());
}

#[test]
fn gloss_header_checks_without_decoding() {
    let bytes = toy_bytes();
    assert!(gloss_header(&bytes, GLOSS_JMDICT_MAGIC).is_ok());
    assert!(gloss_header(&bytes[..bytes.len() - 1], GLOSS_JMDICT_MAGIC).is_err());
    let mut bad = bytes.clone();
    bad[0] = b'X';
    assert!(
        gloss_header(&bad, GLOSS_JMDICT_MAGIC)
            .unwrap_err()
            .contains("magic")
    );
    assert!(gloss_header(b"", GLOSS_JMDICT_MAGIC).is_err());
}

#[test]
fn trait_search_finds_long_query() {
    let mut buf = rkyv::util::AlignedVec::<16>::new();
    let view = indexed_view(&mut buf);
    assert_eq!(
        view.index.search(SearchType::Prefix, "にほんご", 10),
        vec![0]
    );
}

#[test]
fn trait_search_finds_short_prefix() {
    let mut buf = rkyv::util::AlignedVec::<16>::new();
    let view = indexed_view(&mut buf);
    assert_eq!(view.index.search(SearchType::Prefix, "日本", 10), vec![0]);
}

#[test]
fn trait_search_finds_short_exact_key() {
    let mut buf = rkyv::util::AlignedVec::<16>::new();
    let view = indexed_view(&mut buf);
    assert_eq!(view.index.search(SearchType::Prefix, "田中", 10), vec![1]);
}

#[test]
fn trait_search_finds_short_kana_prefix() {
    let mut buf = rkyv::util::AlignedVec::<16>::new();
    let view = indexed_view(&mut buf);
    assert_eq!(view.index.search(SearchType::Prefix, "たな", 10), vec![1]);
}

#[test]
fn freq_points_follow_zkanji_table() {
    use dict::gloss::record::{KanjiElementRecord, ReadingElementRecord};
    let ke = |pri| KanjiElementRecord {
        keb: 0,
        info: vec![],
        priorities: pri,
    };
    let re = |pri| ReadingElementRecord {
        reb: 0,
        nokanji: false,
        restricted_to: vec![],
        info: vec![],
        priorities: pri,
    };
    // ichi1: 2000 kanji-side, 2000 reading-side (readings halve
    // news/spec only).
    assert_eq!(
        record_freq(&[ke(vec![Priority::Ichi1])], &[re(vec![Priority::Ichi1])]),
        4000
    );
    // news1 kanji 1000 + news2 reading 250.
    assert_eq!(
        record_freq(&[ke(vec![Priority::News1])], &[re(vec![Priority::News2])]),
        1250
    );
    // nf25: (50-25)*25 either side.
    assert_eq!(record_freq(&[ke(vec![Priority::Nf25])], &[]), 625);
    // gai and empty: no points.
    assert_eq!(record_freq(&[ke(vec![Priority::Gai1])], &[]), 0);
    assert_eq!(record_freq(&[], &[]), 0);
}

#[test]
fn relevance_ranks_higher_frequency_first() {
    // Identical shapes (same lengths, no kanji): only the stored
    // frequency differs, so it alone decides the order.
    let mut blob = ToyBlob::new();
    let entry = |blob: &mut ToyBlob, ent_seq, keb: &str, pri| EntryRecord {
        ent_seq,
        jlpt: 0,
        kanji: vec![KanjiElementRecord {
            keb: pid(blob, keb),
            info: vec![],
            priorities: pri,
        }],
        readings: vec![],
        senses: vec![],
    };
    let entries = vec![
        entry(&mut blob, 1, "あき", vec![]),
        entry(&mut blob, 2, "あか", vec![Priority::Ichi1]),
    ];
    let raw = vec![vec!["あき".to_string()], vec!["あか".to_string()]];
    let index = toy_index(blob, &entries, &raw, false);
    let bytes = gloss_to_bytes(&index, &entries, GLOSS_JMDICT_MAGIC);
    let mut aligned = rkyv::util::AlignedVec::<16>::new();
    aligned.extend_from_slice(&bytes);
    let view = gloss_view(&aligned, GLOSS_JMDICT_MAGIC).unwrap();
    let mut hits = view.index.search(SearchType::Prefix, "あ", usize::MAX);
    assert_eq!(hits.len(), 2);
    dict::gloss::rank::sort_hits(view.index, view.blob, &mut hits);
    assert_eq!(hits, vec![1, 0]);
}

#[test]
fn relevance_prefers_shorter_kana_at_equal_scores() {
    // Same (zero) frequency: single kana outranks five kana.
    let mut blob = ToyBlob::new();
    let entry = |blob: &mut ToyBlob, ent_seq, keb: &str| EntryRecord {
        ent_seq,
        jlpt: 0,
        kanji: vec![KanjiElementRecord {
            keb: pid(blob, keb),
            info: vec![],
            priorities: vec![],
        }],
        readings: vec![],
        senses: vec![],
    };
    let entries = vec![entry(&mut blob, 1, "あいうえお"), entry(&mut blob, 2, "あ")];
    let raw = vec![vec!["あいうえお".to_string()], vec!["あ".to_string()]];
    let index = toy_index(blob, &entries, &raw, false);
    let bytes = gloss_to_bytes(&index, &entries, GLOSS_JMDICT_MAGIC);
    let mut aligned = rkyv::util::AlignedVec::<16>::new();
    aligned.extend_from_slice(&bytes);
    let view = gloss_view(&aligned, GLOSS_JMDICT_MAGIC).unwrap();
    let mut hits = view.index.search(SearchType::Prefix, "あ", usize::MAX);
    assert_eq!(hits.len(), 2);
    dict::gloss::rank::sort_hits(view.index, view.blob, &mut hits);
    assert_eq!(hits, vec![1, 0]);
}

#[test]
fn archived_index_stays_compact() {
    // Pins for the size work: byte index keys (no 8-alignment
    // padding) and a pointer-only index header. If rkyv's layout
    // changes, this fails first — re-audit before updating.
    use dict::gloss::record::IndexRecord;
    use rkyv::Archived;
    assert_eq!(std::mem::size_of::<Archived<IndexRecord>>(), 12);
    // 88 + 4 archived-Vec headers (blob + 3 meaning tables):
    // re-audit before updating.
    assert_eq!(std::mem::size_of::<dict::gloss::file::ArchivedDictIndex>(), 120);
}

#[test]
fn postcard_entry_is_compact() {
    // The whole point of the split: one entry must encode far below
    // its old 80-byte-sense rkyv shape. Re-audit if this moves.
    let mut blob = ToyBlob::new();
    let frame = postcard::to_allocvec(&toy_entry(&mut blob)).expect("encode");
    assert!(frame.len() < 120, "frame is {} bytes", frame.len());
}

#[test]
fn extras_pack_none_when_empty() {
    assert!(SenseExtras::packed(vec![], vec![], vec![], vec![], vec![], vec![]).is_none());
    let mut blob = ToyBlob::new();
    let xref = blob.intern_str("田中");
    let extras = SenseExtras::packed(vec![], vec![], vec![xref], vec![], vec![], vec![])
        .expect("non-empty xref packs Some");
    assert_eq!(extras.xref, vec![xref]);
}

#[test]
fn detail_packs_none_when_untagged() {
    assert!(SenseDetail::packed_word(vec![], vec![], vec![]).is_none());
    assert!(SenseDetail::packed_name(vec![]).is_none());
    assert!(SenseDetail::packed_name(NameType::from_strs(["&surname;"]).0).is_some());
}

#[test]
fn xref_reads_through_none_and_some() {
    let mut blob = ToyBlob::new();
    let mut entry = toy_entry(&mut blob);
    let xref_ref = blob.intern_str("田中");
    entry.senses[0].extras =
        SenseExtras::packed(vec![], vec![], vec![xref_ref], vec![], vec![], vec![]);
    let entries = vec![entry];
    let raw = vec![vec![]];
    let index = toy_index(blob, &entries, &raw, false);
    let bytes = gloss_to_bytes(&index, &entries, GLOSS_JMDICT_MAGIC);
    let (_, back) = gloss_from_bytes(&bytes, GLOSS_JMDICT_MAGIC).unwrap();
    assert_eq!(back[0].senses[0].xref(), &[xref_ref]);
    assert!(toy_pieces().1[0].senses[0].xref().is_empty());
}

#[test]
fn byte_keys_order_like_be_prefixes() {
    // Shorter keys sort before their extensions (zero padding), and
    // same-prefix keys cluster — the range scan relies on both.
    assert!(to_key("日本") < to_key("日本語"));
    assert_eq!(to_key("日本語")[..6], to_key("日本")[..6]);
}
