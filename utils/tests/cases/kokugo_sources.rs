use utils::kokugo_sources::kokugo_source_date;

fn stamp(dir: &std::path::Path, body: &str) -> std::path::PathBuf {
    let path = dir.join(format!("kokugo-sources-{}.json", body.len()));
    std::fs::write(&path, body).unwrap();
    path
}

#[test]
fn kokugo_stamp_takes_latest_date() {
    let dir = std::env::temp_dir();
    let stamped = |kaikki: &str, wnja: &str| {
        let p = stamp(
            &dir,
            &format!(r#"{{"kaikki_extracted":{kaikki},"wnja_updated":{wnja}}}"#),
        );
        kokugo_source_date(Some(&p))
    };
    assert_eq!(
        stamped(r#""2026-10-20""#, r#""2026-09-01""#),
        Some("2026-10-20".to_string())
    );
    assert_eq!(
        stamped(r#""2026-09-01""#, r#""2026-10-20""#),
        Some("2026-10-20".to_string())
    );
    assert_eq!(
        stamped("null", r#""2026-09-01""#),
        Some("2026-09-01".to_string())
    );
    // No stamp, garbage stamp, or no known dates: hash fallback.
    assert_eq!(kokugo_source_date(None), None);
    assert_eq!(kokugo_source_date(Some(&stamp(&dir, "not json"))), None);
    assert_eq!(stamped("null", "null"), None);
    assert_eq!(stamped(r#""garbage""#, "null"), None);
}
