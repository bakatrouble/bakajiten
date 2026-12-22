use bakajiten_qtbridge::icons::*;

#[test]
fn all_names_tint() {
    for name in [
        "close",
        "dictionary",
        "erase",
        "grid",
        "kana",
        "latin",
        "pen",
        "prefix",
        "redo",
        "suffix",
        "undo",
    ] {
        let url = icon_data_url(name, "#EBEBEB");
        assert!(url.starts_with("data:image/svg+xml;utf8,"), "{name}");
        assert!(url.contains("%23EBEBEB"), "{name} carries ink");
        assert!(!url.contains("currentColor"), "{name} fully tinted");
    }
}

#[test]
fn unknown_is_empty() {
    assert_eq!(icon_data_url("nope", "#fff"), "");
}

#[test]
fn ink_varies_url() {
    assert_ne!(icon_data_url("pen", "#fff"), icon_data_url("pen", "#000"));
}
