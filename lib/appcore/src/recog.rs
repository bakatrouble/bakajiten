//! Handwriting recognition plumbing without toolkit types: cached
//! model loading and ranking pixel-space strokes into candidates.

use std::sync::Arc;

use recognizer::engine::{Point, Recognizer};

pub use crate::data_fetch::model_root;
use crate::model_fetch::{HANDWRITING_TAG, is_cached, pack_paths};

/// True when the Japanese pack is installed.
pub fn model_ready() -> bool {
    is_cached(HANDWRITING_TAG, &model_root())
}

/// Loaded recognizer for the cached pack, if any. Blocking (16 MB
/// parse): call on a worker thread.
pub fn load_cached() -> Option<Arc<Recognizer>> {
    let root = model_root();
    if !is_cached(HANDWRITING_TAG, &root) {
        return None;
    }
    let paths = pack_paths(HANDWRITING_TAG, &root).ok()?;
    let bundle = std::fs::read(&paths.bundle).ok()?;
    Recognizer::new(&bundle).ok()
}

/// Rank strokes drawn in a `w` x `h` pixel canvas. Candidate texts and
/// the match time in ms; no candidates for an empty/degenerate ink.
pub fn rank(r: &Recognizer, strokes: &[Vec<[f32; 2]>], w: f32, h: f32) -> Result<(Vec<String>, f64), String> {
    if !(w > 0.0 && h > 0.0 && w.is_finite() && h.is_finite()) || strokes.iter().all(|s| s.is_empty()) {
        return Ok((Vec::new(), 0.0));
    }
    let ink: Vec<Vec<Point>> = strokes
        .iter()
        .map(|s| {
            s.iter()
                .filter(|[x, y]| x.is_finite() && y.is_finite())
                .map(|[x, y]| Point { x: x / w * 255.0, y: y / h * 255.0 })
                .collect()
        })
        .collect();
    let started = std::time::Instant::now();
    let hits = r.recognize(&ink, 20);
    Ok((hits.into_iter().map(|h| h.text).collect(), started.elapsed().as_secs_f64() * 1000.0))
}
