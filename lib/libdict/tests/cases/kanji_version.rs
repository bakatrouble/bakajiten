use dict::kanji::version::*;

#[test]
fn release_tag_parses() {
    assert_eq!(kanjivg_release_date("r20260714"), Some("2026-07-14".to_string()));
    assert_eq!(kanjivg_release_date("  r20260714\n"), Some("2026-07-14".to_string()));
    assert_eq!(kanjivg_release_date("unknown"), None);
    assert_eq!(kanjivg_release_date("20260714"), None);
    assert_eq!(kanjivg_release_date("r20261301"), None);
    assert_eq!(kanjivg_release_date("r20260001"), None);
    assert_eq!(kanjivg_release_date("r20260732"), None);
    assert_eq!(kanjivg_release_date("r2026071"), None);
    assert_eq!(kanjivg_release_date("r2026071x"), None);
}

#[test]
fn version_takes_latest_known() {
    assert_eq!(kanji_version("2026-07-14", "2026-10-10"), "2026-10-10");
    assert_eq!(kanji_version("2026-10-10", "2026-07-14"), "2026-10-10");
    assert_eq!(kanji_version("unknown", "2026-10-10"), "2026-10-10");
    assert_eq!(kanji_version("2026-07-14", "unknown"), "2026-07-14");
    assert_eq!(kanji_version("unknown", "unknown"), "unknown");
    assert_eq!(kanji_version("r20260714", "2026-10-10"), "2026-10-10");
}

#[test]
fn latest_date_skips_garbage() {
    assert_eq!(latest_date(Some("2026-10-20"), Some("2026-09-01")), Some("2026-10-20".to_string()));
    assert_eq!(latest_date(None, Some("2026-09-01")), Some("2026-09-01".to_string()));
    assert_eq!(latest_date(None, None), None);
    assert_eq!(latest_date(Some("garbage"), None), None);
}
