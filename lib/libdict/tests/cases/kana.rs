//! Acceptance traces for batch conversion and incremental display,
//! row-for-row.

use dict::kana::convert::{display, to_kana};
use dict::kana::table::TABLE;

#[test]
fn table_sorted_for_binary_search() {
    assert!(TABLE.windows(2).all(|w| w[0].0 < w[1].0));
}

#[test]
fn batch_acceptance() {
    #[rustfmt::skip]
    let rows = [
        ("a", "あ"), ("shi", "し"), ("chi", "ち"), ("tsu", "つ"),
        ("fu", "ふ"), ("wo", "を"), ("n", "ん"), ("si", "し"),
        ("ti", "ち"), ("tu", "つ"), ("hu", "ふ"), ("zi", "じ"),
        ("sya", "しゃ"), ("sha", "しゃ"), ("sho", "しょ"), ("shu", "しゅ"),
        ("tyu", "ちゅ"), ("zyo", "じょ"),
        ("di", "ぢ"), ("du", "づ"), ("dya", "ぢゃ"),
        ("kya", "きゃ"), ("shu", "しゅ"), ("cho", "ちょ"),
        ("nyu", "にゅ"), ("ja", "じゃ"), ("byo", "びょ"),
        ("konnichiwa", "こんにちは"), ("konbanwa", "こんばんは"),
        ("arigatou", "ありがとう"), ("gakkou", "がっこう"),
        ("shinjuku", "しんじゅく"), ("matcha", "まっちゃ"),
        ("kissaten", "きっさてん"), ("beddo", "べっど"),
        ("emma", "えんま"), ("komatta", "こまった"),
        ("kinen", "きねん"), ("ginen", "ぎねん"),
        ("kin'en", "きんえん"), ("shin", "しん"), ("hon", "ほん"),
        ("n", "ん"), ("nn", "ん"), ("nnn", "んん"),
        ("mm", "ん"), ("anna", "あんな"),
        ("shinya", "しにゃ"), ("shin'ya", "しんや"),
        ("xtsu", "っ"), ("ltu", "っ"), ("xa", "ぁ"),
        ("xyo", "ょ"), ("xwa", "ゎ"), ("fa", "ふぁ"),
        ("vu", "ゔ"), ("thi", "てぃ"), ("dhu", "でゅ"),
        ("wi", "うぃ"), ("ye", "いぇ"),
        ("pa-thi", "ぱーてぃ"), ("食べる", "食べる"),
        ("あ", "あ"), ("漢字", "漢字"),
        ("taberu食べる", "たべる食べる"), ("hello", "へlぉ"),
        ("'", "'"), ("/", "・"), ("n/", "ん・"),
        ("a/b", "あ・b"),
    ];
    for (input, expected) in rows {
        assert_eq!(to_kana(input), expected, "batch {input:?}");
    }
}

#[test]
fn display_acceptance() {
    #[rustfmt::skip]
    let rows = [
        ("s", "s"), ("sh", "sh"), ("shi", "し"),
        ("n", "n"), ("na", "な"), ("nn", "ん"), ("nna", "んな"),
        ("nnn", "んん"), ("mm", "ん"),
        ("t", "t"), ("tc", "tc"), ("tch", "tch"), ("tchi", "っち"),
        ("shin", "しn"), ("shina", "しな"), ("shinya", "しにゃ"),
        ("sha", "しゃ"), ("sho", "しょ"), ("shu", "しゅ"),
        ("shin'a", "しんあ"), ("ka", "か"), ("kat", "かt"),
        ("katta", "かった"), ("katt", "かっt"), ("kat", "かt"),
        ("gakk", "がっk"), ("ko", "こ"), ("kon", "こn"),
        ("konn", "こん"), ("konni", "こんに"),
        ("konnichi", "こんにち"), ("konnichiw", "こんにちw"),
        ("konnichiwa", "こんにちは"), ("tsu", "つ"), ("du", "づ"),
        ("thi", "てぃ"), ("wo", "を"), ("-", "ー"),
        ("qa", "くぁ"), ("qwa", "くぁ"), ("whi", "うぃ"),
        ("dye", "ぢぇ"), ("tse", "つぇ"), ("cyu", "ちゅ"),
        ("gwe", "ぐぇ"), ("rye", "りぇ"), ("lka", "ヶ"),
        ("xn", "xn"), ("yi", "い"), ("twa", "とぁ"),
        ("vyu", "ゔゅ"), ("she", "しぇ"), ("tha", "てゃ"),
        ("dha", "でゃ"), ("mye", "みぇ"), ("pyi", "ぴぃ"),
        ("nye", "にぇ"), ("fwe", "ふぇ"), ("je", "じぇ"),
        ("kye", "きぇ"), ("zye", "じぇ"), ("hye", "ひぇ"),
        ("bye", "びぇ"), ("swu", "すぅ"),
        ("/", "・"), ("a/b", "あ・b"),
        ("xtsu", "っ"), ("n'", "ん"), ("q", "q"),
    ];
    for (raw, expected) in rows {
        assert_eq!(display(raw), expected, "display {raw:?}");
    }
}

#[test]
fn pending_tail_traces() {
    use dict::kana::convert::has_pending_tail;
    // Live tails (§2): single consonants and n wait for more.
    assert!(has_pending_tail("n"));
    assert!(has_pending_tail("shin"));
    assert!(has_pending_tail("sh"));
    assert!(has_pending_tail("t"));
    assert!(has_pending_tail("たn"));
    // Settled buffers convert whole: no tail shows raw — a
    // completed nn/mm pair commits (the second half is overlap
    // for what follows, not pending).
    assert!(!has_pending_tail(""));
    assert!(!has_pending_tail("nn"));
    assert!(!has_pending_tail("mm"));
    assert!(!has_pending_tail("ta"));
    assert!(!has_pending_tail("shi"));
    assert!(!has_pending_tail("/"));
    assert!(!has_pending_tail("n/"));
    // q opens foreign spellings now (matches zkanji pending it).
    assert!(has_pending_tail("q"));
    assert!(!has_pending_tail("たべる"));
    assert!(!has_pending_tail("食べる"));
}
