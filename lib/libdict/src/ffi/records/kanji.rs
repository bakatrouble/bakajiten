//! Kanji FFI records: strokes (the entry and detail-row records live in
//! `kanji::entry`).

/// One KanjiVG stroke polyline in pen space (0..255), in stroke
/// order — the stroke-order diagram source.
#[derive(Debug, Clone, uniffi::Record)]
pub struct KanjiStroke {
    pub points: Vec<KanjiPoint>,
}

/// One pen-space point.
#[derive(Debug, Clone, uniffi::Record)]
pub struct KanjiPoint {
    pub x: f32,
    pub y: f32,
}

