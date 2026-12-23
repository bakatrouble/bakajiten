//! Toolbar icons as a generated icon font (ports `ButtonIcon`).
//!
//! `build_iconfont.rs` compiles `src/icons/*.svg` into
//! `bakajiten-icons.ttf` at build time (webfont-generator);
//! glyphs sit at U+F101.. in sorted filename order. [`icon_char`]
//! maps a kebab-case name to its glyph character; QML renders it
//! as Text in that family, tinted by the text color — the old
//! per-call SVG `currentColor` substitution (and its second
//! `ink` argument) is gone: the slot keeps `ink` for QML
//! call-site compatibility but ignores it.

/// Glyph character for `name` (`kebab-case`, files under
/// `src/icons/`), or an empty string for unknown names. Order
/// must match the generator's sorted order (U+F101-based).
pub fn icon_char(name: &str) -> String {
    let cp: u32 = match name {
        "close" => 0xF101,
        "dictionary" => 0xF102,
        "erase" => 0xF103,
        "grid" => 0xF104,
        "kana" => 0xF105,
        "latin" => 0xF106,
        "pen" => 0xF107,
        "prefix" => 0xF108,
        "redo" => 0xF109,
        "suffix" => 0xF10A,
        "undo" => 0xF10B,
        _ => return String::new(),
    };
    char::from_u32(cp).map_or_else(String::new, |c| c.to_string())
}
