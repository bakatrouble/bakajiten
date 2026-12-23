use bakajiten_qtbridge::fonts::*;

#[test]
fn catalog_ids_and_families_are_unique() {
    for (i, a) in FONTS.iter().enumerate() {
        for b in &FONTS[i + 1..] {
            assert_ne!(a.id, b.id);
            assert_ne!(a.family, b.family);
        }
    }
}

#[test]
fn catalog_entries_are_pinned_and_checksummed() {
    for f in FONTS {
        assert!(f.url.starts_with("https://raw.githubusercontent.com/google/fonts/"), "{}", f.id);
        let commit = f.url.split('/').nth(5).unwrap();
        assert_eq!(commit.len(), 40, "{} must pin a commit", f.id);
        assert!(commit.bytes().all(|b| b.is_ascii_hexdigit()));
        assert!(!f.url.contains('['), "{} url must be percent-encoded", f.id);
        assert_eq!(f.sha256.len(), 64);
        assert!(f.sha256.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')));
        assert!(f.size > 1_000_000);
        assert!(f.url.ends_with(".ttf"));
    }
}

#[test]
fn find_and_paths() {
    let spec = find("kiwi-maru").unwrap();
    assert_eq!(spec.family, "Kiwi Maru");
    assert!(find("nope").is_none());
    assert_eq!(path_of(spec).file_name().unwrap(), "kiwi-maru.ttf");
    assert!(path_of(spec).starts_with(font_dir()));
    assert!(file_url(spec).starts_with("file:///"));
}

#[test]
fn fallback_lists_are_empty_without_an_installed_selection() {
    assert_eq!(fallback_lists(""), (String::new(), String::new()));
    assert_eq!(fallback_lists("nope"), (String::new(), String::new()));
    // Catalog font that is not installed in the test data dir.
    assert_eq!(fallback_lists("kiwi-maru"), (String::new(), String::new()));
}

#[test]
fn system_selection_feeds_both_fallback_lists() {
    assert_eq!(
        fallback_lists("system:Noto Sans CJK JP"),
        ("Noto Sans CJK JP".to_string(), "Noto Sans CJK JP".to_string())
    );
    assert_eq!(fallback_lists("system:  "), (String::new(), String::new()));
    assert_eq!(fallback_lists(SYSTEM_PREFIX), (String::new(), String::new()));
}

#[test]
fn collapse_faces_keeps_one_entry_per_family() {
    let names = [
        "Noto Sans CJK HK",
        "Noto Sans CJK HK Black",
        "Noto Sans CJK JP",
        "Noto Sans CJK JP Black",
        "Noto Sans CJK JP Semi Light",
        "Noto Sans CJK JP DemiLight",
        "Noto Sans Mono CJK JP",
        "Kosugi Maru",
        "Zen Maru Gothic",
        "Zen Maru Gothic Bold",
        "Source Han Sans Heavy",
    ]
    .map(String::from)
    .to_vec();
    let kept = collapse_faces(names);
    assert_eq!(
        kept,
        [
            "Noto Sans CJK HK",
            "Noto Sans CJK JP",
            "Noto Sans Mono CJK JP",
            "Kosugi Maru",
            "Zen Maru Gothic",
            // No base family listed: a lone "Heavy" face stays.
            "Source Han Sans Heavy",
        ]
    );
}
