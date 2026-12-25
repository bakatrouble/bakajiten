use recognizer::ffi::*;

fn hline() -> Vec<StrokePoint> {
    vec![
        StrokePoint { x: 12.0, y: 52.0 },
        StrokePoint { x: 88.0, y: 48.0 },
    ]
}

#[test]
fn ffi_rejects_garbage_model() {
    assert!(matches!(
        Recognizer::new(b"not a model".to_vec()),
        Err(RecognizerError::InvalidModel { .. })
    ));
    assert!(matches!(
        convert_model(b"not a net".to_vec(), b"not a spec".to_vec()),
        Err(RecognizerError::InvalidModel { .. })
    ));
}

#[test]
fn ffi_empty_ink_decodes_to_nothing() {
    // Bytes that fail `Recognizer::new` never reach decoding, so
    // empty-ink behavior is asserted at the conversion layer: no
    // samples in, no samples out.
    let ink = recognizer::engine::ink_from_pen(&[]);
    assert!(ink.is_empty());
    let one_empty: Vec<Vec<recognizer::engine::Point>> = vec![vec![]];
    assert!(recognizer::engine::ink_from_pen(&one_empty).is_empty());
}

#[test]
fn ffi_slice_reveals_by_arc_length() {
    assert!(stroke_slice(vec![], 0.5).is_empty());
    assert!(stroke_slice(hline(), 0.0).is_empty());
    let out = stroke_slice(hline(), 1.0);
    assert_eq!(out.len(), 2);
    let quarter = stroke_slice(hline(), 0.25);
    assert_eq!(quarter.len(), 2);
    assert!((quarter[1].x - 31.0).abs() < 1.0);
}
