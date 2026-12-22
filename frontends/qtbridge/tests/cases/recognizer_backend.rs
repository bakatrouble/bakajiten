use bakajiten_qtbridge::recognizer_backend::backend::RecognizerBackend;

#[test]
fn decode_empty_and_bad() {
    assert!(RecognizerBackend::decode_strokes(&serde_json::json!([])).is_empty());
    assert!(RecognizerBackend::decode_strokes(&serde_json::json!("nope")).is_empty());
    let v = RecognizerBackend::decode_strokes(&serde_json::json!([[[1.0, 2.0], [3.0, 4.0]]]));
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].len(), 2);
}

#[test]
fn model_root_is_namespaced() {
    assert!(bakajiten_qtbridge::recognizer_backend::model_root().ends_with("mlkit-ink"));
}

#[test]
fn empty_model_dir_loads_nothing() {
    let dir = std::env::temp_dir().join(format!("bj-nomodel-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    assert!(!bakajiten_qtbridge::model_fetch::is_cached("ja", &dir));
    assert!(bakajiten_qtbridge::model_fetch::pack_paths("ja", &dir).is_ok());
    std::fs::remove_dir_all(&dir).ok();
}
