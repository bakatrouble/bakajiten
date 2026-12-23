use bakajiten_qtbridge::ime::*;

fn typed(keys: &str) -> (String, usize) {
    let mut text = String::new();
    let mut cursor = 0;
    for k in keys.chars().map(|c| c.to_string()) {
        let r = type_key(&text, cursor, &k);
        assert!(r.handled, "key {k:?} not handled");
        text = r.text;
        cursor = r.cursor;
    }
    (text, cursor)
}

#[test]
fn end_typing_converts() {
    assert_eq!(typed("ta").0, "た");
    assert_eq!(typed("n").0, "n");
    assert_eq!(typed("na").0, "な");
    assert_eq!(typed("nn").0, "ん");
    // Incremental typing has no overlap lookahead: the pair
    // settles eagerly (batch display("nna") still reads んな).
    assert_eq!(typed("nna").0, "んあ");
    assert_eq!(typed("qa").0, "くぁ");
    assert_eq!(typed("whi").0, "うぃ");
    assert_eq!(typed("tchi").0, "っち");
    assert_eq!(typed("konnichiwa").0, "こんいちわ");
}

#[test]
fn midline_n_stays_raw_until_vowel() {
    let (t, c) = typed("aa");
    assert_eq!((t.as_str(), c), ("ああ", 2));
    let r = type_key("ああ", 1, "n");
    assert_eq!((r.text.as_str(), r.cursor), ("あnあ", 2));
    assert!(r.handled);
    let r = type_key("あnあ", 2, "a");
    assert_eq!((r.text.as_str(), r.cursor), ("あなあ", 2));
}

#[test]
fn slash_settles_pending_run() {
    assert_eq!(typed("n/").0, "ん・");
    assert_eq!(typed("a/a").0, "あ・あ");
}

#[test]
fn apostrophe_is_never_convertible() {
    // Qt parity: `'` extends runs but typing it never lands —
    // swallowed while pending, native once settled.
    let r = type_key("n", 1, "'");
    assert!(r.handled);
    assert_eq!(r.text, "n");
    let r = type_key("し", 1, "'");
    assert!(!r.handled);
}

#[test]
fn modal_gate_swallows_non_conversion_while_pending() {
    for key in [" ", "ArrowLeft", "", "あ"] {
        let r = type_key("s", 1, key);
        assert!(r.handled, "key {key:?} should swallow");
        assert_eq!(r.text, "s");
        assert_eq!(r.cursor, 1);
    }
    let r = type_key("さ", 1, " ");
    assert!(!r.handled);
    let r = type_key("た", 1, "Backspace");
    assert!(!r.handled);
}

#[test]
fn uppercase_enters_lowercase() {
    assert_eq!(typed("A").0, "あ");
    assert_eq!(typed("SHI").0, "し");
}

#[test]
fn backspace_always_native() {
    for key in ["Backspace", "\u{8}", "\u{7f}"] {
        let r = type_key("た", 1, key);
        assert!(!r.handled, "key {key:?} should fall through");
    }
}

#[test]
fn cursor_clamps() {
    let r = type_key("た", 99, "n");
    assert_eq!((r.text.as_str(), r.cursor), ("たn", 2));
}

#[test]
fn pending_probe() {
    assert!(pending_at(&u16s("s"), 1));
    assert!(pending_at(&u16s("たn"), 2));
    assert!(!pending_at(&u16s("た"), 1));
    assert!(!pending_at(&u16s(""), 0));
    assert!(!pending_at(&u16s("s"), 0));
}

#[test]
fn selection_replace_converts_in_place() {
    let r = replace_selection("たべる", 0, 3, 3, "a");
    assert!(r.handled);
    assert_eq!((r.text.as_str(), r.cursor), ("あ", 1));
    let r = replace_selection("たべる", 1, 2, 2, "k");
    assert!(r.handled);
    assert_eq!((r.text.as_str(), r.cursor), ("たkる", 2));
    let r = replace_selection("たべる", 1, 2, 2, "か");
    assert!(!r.handled);
}

#[test]
fn selection_replace_holds_modal_gate() {
    let r = replace_selection("s", 0, 1, 1, "a");
    assert!(r.handled);
    assert_eq!(r.text, "s");
    assert_eq!(r.cursor, 1);
}
