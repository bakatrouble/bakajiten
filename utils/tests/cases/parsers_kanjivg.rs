use utils::parsers::kanjivg::*;

const SINGLE: &str = r#"<?xml version="1.0"?>
<svg xmlns="http://www.w3.org/2000/svg" width="109" height="109" viewBox="0 0 109 109">
<g id="kvg:04e00">
<path id="kvg:04e00-s1" d="M54.5,10 C60,30 65,50 63,99"/>
<path id="kvg:04e00-s2" d="M10,54.5 L99,54.5"/>
</g>
</svg>"#;

#[test]
fn parses_single_glyph() {
    let entries = parse_kanjivg_xml(SINGLE).unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].character, Some('一'));
    assert_eq!(entries[0].strokes.len(), 2);
}

#[test]
fn parses_path_commands() {
    let s = parse_path_d("M10,10 L20,20 l5,0 H30 V40 z").unwrap();
    assert!(s.len() >= 4);
    let c = parse_path_d("M54.5,10 C60,30 65,50 63,99").unwrap();
    assert!(c.len() > 5);
    let q = parse_path_d("M0,0 Q10,10 20,0").unwrap();
    assert!(q.len() > 2);
}

#[test]
fn id_to_char_mapping() {
    assert_eq!(id_to_char("04e00"), Some('一'));
    assert_eq!(id_to_char("00001"), None);
}

#[test]
fn parses_real_file_layout_with_wrappers_and_element() {
    // Mirrors actual KanjiVG per-glyph files: StrokePaths_/StrokeNumbers_
    // wrappers, nested -gN component groups, and the authoritative
    // kvg:element label (incl. old decimal-serial ids).
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 109 109">
<g id="kvg:StrokePaths_04e01">
<g id="kvg:04e01" kvg:element="丁">
<g id="kvg:04e01-g1" kvg:element="一">
<path id="kvg:04e01-s1" d="M14,24 L90,20"/>
</g>
<g id="kvg:04e01-g2" kvg:element="亅">
<path id="kvg:04e01-s2" d="M55,23 L55,88"/>
</g>
</g>
</g>
<g id="kvg:StrokeNumbers_04e01"><text>1</text></g>
</svg>"#;
    let entries = parse_kanjivg_xml(xml).unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].id, "04e01");
    assert_eq!(entries[0].character, Some('丁'));
    assert_eq!(entries[0].strokes.len(), 2);
}

#[test]
fn parses_old_serial_id_via_element() {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 109 109">
<g id="kvg:StrokePaths_00021">
<g id="kvg:00021" kvg:element="!">
<path id="kvg:00021-s1" d="M54.5,15 L54.5,76"/>
<path id="kvg:00021-s2" d="M54.5,88 c-0.83,0 -1.5,0.67 -1.5,1.5"/>
</g>
</g>
</svg>"#;
    let entries = parse_kanjivg_xml(xml).unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].character, Some('!'));
    assert_eq!(entries[0].strokes.len(), 2);
}

#[test]
fn parses_compact_relative_curves() {
    // Real KanjiVG curve style: relative c with compact negatives.
    let s = parse_path_d("M54.5,15.79c0,6.07-0.29,55.49-0.29,60.55").unwrap();
    assert!(s.len() > 5);
    let last = s.0.last().unwrap();
    assert!((last.x - 54.21).abs() < 0.5, "x={}", last.x);
    assert!((last.y - 76.34).abs() < 0.5, "y={}", last.y);
}
