use bakajiten_qtbridge::data_backend::fetch::parse_manifest;

#[test]
fn manifest_carries_size_and_optional_sha256() {
    let sha = "A".repeat(64);
    let text = format!(
        r#"{{"files": {{"a.bin": {{"version": "1", "gz": 7, "sha256": "{sha}"}}, "b.bin": {{"version": "2"}}}}}}"#
    );
    let files = parse_manifest(&text).unwrap();
    assert_eq!(files["a.bin"].gz, 7);
    assert_eq!(files["a.bin"].sha256, Some("a".repeat(64)));
    assert_eq!(files["b.bin"].sha256, None);
    assert!(parse_manifest("not json").is_none());
}
