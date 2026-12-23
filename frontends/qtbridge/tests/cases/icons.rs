use bakajiten_qtbridge::icons::*;

#[test]
fn all_names_have_glyphs() {
    // Sorted order must match build_iconfont.rs (U+F101-based).
    for (name, cp) in [
        ("close", '\u{F101}'),
        ("dictionary", '\u{F102}'),
        ("erase", '\u{F103}'),
        ("grid", '\u{F104}'),
        ("kana", '\u{F105}'),
        ("latin", '\u{F106}'),
        ("pen", '\u{F107}'),
        ("prefix", '\u{F108}'),
        ("redo", '\u{F109}'),
        ("suffix", '\u{F10A}'),
        ("undo", '\u{F10B}'),
    ] {
        assert_eq!(icon_char(name), cp.to_string(), "{name}");
    }
}

#[test]
fn unknown_is_empty() {
    assert_eq!(icon_char("nope"), "");
}
