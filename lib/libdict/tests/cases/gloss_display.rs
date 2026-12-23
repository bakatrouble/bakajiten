use dict::ffi::records::{
    DictEntry, DictKanjiElement, DictReadingElement, DictSense, MatchRange, TagKind,
};
use dict::gloss::display::*;
use dict::gloss::field::Field;
use dict::gloss::misc::Misc;
use dict::gloss::name_type::NameType;
use dict::gloss::pos::Pos;
use dict::gloss::search::SearchType;

fn tag_index(table: &str, entity: &str) -> u8 {
    let lookup: fn(u8) -> Option<&'static str> = match table {
        "pos" => |i| Pos::from_index(i).map(|t| t.entity()),
        "misc" => |i| Misc::from_index(i).map(|t| t.entity()),
        "field" => |i| Field::from_index(i).map(|t| t.entity()),
        _ => |i| NameType::from_index(i).map(|t| t.entity()),
    };
    (0..=255)
        .find(|&i| lookup(i) == Some(entity))
        .expect("known tag entity")
}

fn sense(
    pos: Vec<u8>,
    field: Vec<u8>,
    misc: Vec<u8>,
    glosses: Vec<&str>,
    info: Vec<&str>,
) -> DictSense {
    DictSense {
        pos,
        field,
        misc,
        glosses: glosses.into_iter().map(str::to_string).collect(),
        xref: vec![],
        ant: vec![],
        stagk: vec![],
        stagr: vec![],
        info: info.into_iter().map(str::to_string).collect(),
        sources: vec![],
    }
}

fn entry(senses: Vec<DictSense>) -> DictEntry {
    DictEntry {
        heading: "食べる".to_string(),
        reading: "たべる".to_string(),
        senses,
        kanji: vec![DictKanjiElement {
            keb: "食べる".to_string(),
            info: vec![],
            priorities: vec!["ichi1".to_string()],
        }],
        readings: vec![DictReadingElement {
            reb: "たべる".to_string(),
            nokanji: false,
            restricted_to: vec![],
            info: vec![],
            priorities: vec![],
        }],
        is_name: false,
        ent_seq: 1_000_100,
        jlpt: 5,
    }
}

#[test]
fn abbreviate_strips_entities() {
    assert_eq!(abbreviate("&vt;"), "vt");
    assert_eq!(abbreviate("kana"), "kana");
    assert_eq!(abbreviate(""), "");
    assert_eq!(abbreviate("&"), "&");
    assert_eq!(abbreviate("&;"), "");
}

#[test]
fn tags_dedup_and_skip_invalid() {
    let vt = tag_index("pos", "&v1;");
    let tags = collect(&[vt, vt, 255], TagKind::Pos, |i| {
        Pos::from_index(i).map(|t| (t.entity(), t.description()))
    });
    assert_eq!(tags.len(), 1);
    assert_eq!(tags[0].label, "v1");
    assert_eq!(tags[0].kind, TagKind::Pos);
    assert!(!tags[0].tip.is_empty());
}

#[test]
fn uk_becomes_kana_badge() {
    let uk = Misc::Uk as u8;
    let e = entry(vec![sense(vec![], vec![], vec![uk], vec!["to eat"], vec![])]);
    let out = shaped_senses(&e);
    assert_eq!(out.len(), 1);
    assert!(out[0].uk);
    assert_eq!(out[0].misc.len(), 1);
    assert_eq!(out[0].misc[0].label, "kana");
    assert_eq!(out[0].misc[0].tip, Misc::Uk.description());
    assert!(is_kana_entry(&e));
}

#[test]
fn numbering_skips_empty_but_keeps_info_only() {
    let vt = tag_index("pos", "&v1;");
    let e = entry(vec![
        sense(vec![vt], vec![], vec![], vec!["to eat"], vec![]),
        sense(vec![], vec![], vec![], vec![], vec![]),
        sense(vec![], vec![], vec![], vec![], vec!["only a note"]),
    ]);
    let out = shaped_senses(&e);
    assert_eq!(out.iter().map(|s| s.n).collect::<Vec<_>>(), vec![1, 3]);
    assert_eq!(out[0].glosses, vec!["to eat"]);
    assert_eq!(out[1].info, vec!["only a note"]);
}

#[test]
fn names_resolve_name_type_table() {
    let surname = tag_index("name", "&surname;");
    let mut e = entry(vec![sense(vec![surname], vec![], vec![], vec!["Tanaka"], vec![])]);
    e.is_name = true;
    let out = shaped_senses(&e);
    assert_eq!(out[0].pos.len(), 1);
    assert_eq!(out[0].pos[0].label, "surname");
}

#[test]
fn prefer_forms_follow_query() {
    let e = entry(vec![sense(vec![], vec![], vec![], vec!["to eat"], vec![])]);
    assert_eq!(prefer_keb(&e, "", SearchType::Prefix), "食べる");
    assert_eq!(prefer_reb(&e, "", SearchType::Prefix), "たべる");
    assert_eq!(prefer_keb(&e, "べる", SearchType::Middle), "食べる");
}

#[test]
fn prefer_reb_prefers_matched_edge() {
    let mut e = entry(vec![sense(vec![], vec![], vec![], vec!["to eat"], vec![])]);
    // First reading merely contains the query, second *is* it.
    e.readings[0].reb = "そと".to_string();
    e.readings.push(DictReadingElement {
        reb: "と".to_string(),
        nokanji: false,
        restricted_to: vec![],
        info: vec![],
        priorities: vec![],
    });
    e.reading = "そと".to_string();
    // The exact match wins in every mode.
    for edge in [SearchType::Exact, SearchType::Prefix, SearchType::Suffix, SearchType::Middle] {
        assert_eq!(prefer_reb(&e, "と", edge), "と");
    }
    // Then the edge-anchored match: prefix とり over containing にわとり.
    e.readings[0].reb = "にわとり".to_string();
    e.readings[1].reb = "とり".to_string();
    e.reading = "にわとり".to_string();
    assert_eq!(prefer_reb(&e, "と", SearchType::Prefix), "とり");
    assert_eq!(prefer_reb(&e, "と", SearchType::Middle), "にわとり");
    // Suffix anchors at the end instead.
    e.readings[0].reb = "あと".to_string();
    e.readings[1].reb = "とり".to_string();
    e.reading = "あと".to_string();
    assert_eq!(prefer_reb(&e, "と", SearchType::Suffix), "あと");
    // No anchored match: first containing spelling, as before.
    e.readings[0].reb = "にわとり".to_string();
    e.readings[1].reb = "ほかほか".to_string();
    e.reading = "にわとり".to_string();
    assert_eq!(prefer_reb(&e, "と", SearchType::Prefix), "にわとり");
    // Empty query: first reading, unchanged.
    assert_eq!(prefer_reb(&e, "", SearchType::Prefix), "にわとり");
}

#[test]
fn prefer_keb_prefers_matched_edge() {
    let mut e = entry(vec![sense(vec![], vec![], vec![], vec!["to eat"], vec![])]);
    e.kanji.clear();
    for keb in ["日本食", "食物"] {
        e.kanji.push(DictKanjiElement {
            keb: keb.to_string(),
            info: vec![],
            priorities: vec![],
        });
    }
    e.heading = "日本食".to_string();
    // Prefix anchors at the start: 食物 over merely containing 日本食.
    assert_eq!(prefer_keb(&e, "食", SearchType::Prefix), "食物");
    // Exact still wins over anchoring.
    e.kanji.push(DictKanjiElement {
        keb: "食".to_string(),
        info: vec![],
        priorities: vec![],
    });
    assert_eq!(prefer_keb(&e, "食", SearchType::Prefix), "食");
    assert_eq!(prefer_keb(&e, "", SearchType::Prefix), "日本食");
}

#[test]
fn match_range_utf16_offsets() {
    assert_eq!(match_range("to eat", ""), None);
    assert_eq!(match_range("to eat", "sleep"), None);
    assert_eq!(
        match_range("to eat", "eat"),
        Some(MatchRange { start: 3, len: 3 })
    );
    // CJK: UTF-16 code units, not bytes.
    assert_eq!(
        match_range("あいう", "いう"),
        Some(MatchRange { start: 1, len: 2 })
    );
    // Astral plane: one char, two code units.
    assert_eq!(
        match_range("a𠀋b", "𠀋b"),
        Some(MatchRange { start: 1, len: 3 })
    );
}

#[test]
fn query_for_strips_numeric_tail_only() {
    assert_eq!(query_for("たべる・1"), "たべる");
    assert_eq!(query_for("クロス・チェック"), "クロス・チェック");
    assert_eq!(query_for("abc"), "abc");
    assert_eq!(query_for("a・"), "a・");
}

#[test]
fn common_word_needs_news_or_ichi() {
    let e = entry(vec![sense(vec![], vec![], vec![], vec!["to eat"], vec![])]);
    assert!(is_common_word(&e));
    let mut plain = e.clone();
    plain.kanji[0].priorities.clear();
    assert!(!is_common_word(&plain));
    plain.kanji[0].priorities = vec!["nf01".to_string()];
    assert!(!is_common_word(&plain));
}

#[test]
fn kana_entry_requires_first_sense_uk() {
    let uk = Misc::Uk as u8;
    let e = entry(vec![
        sense(vec![], vec![], vec![], vec!["to eat"], vec![]),
        sense(vec![], vec![], vec![uk], vec!["to live on"], vec![]),
    ]);
    assert!(!is_kana_entry(&e));
    assert_eq!(preview_gloss(&e), "to eat");
    assert_eq!(preview_gloss(&entry(vec![])), "");
}
