//! UniFFI foreign-function interface over the tegaki engine.
//!
//! The C++ bindings generate at Qt-build time from the compiled
//! cdylib, so they can never drift: the generated checksums throw
//! on mismatch.
//!
//! The exported surface is deliberately narrow: convert the
//! download packs once ([`convert_model`]), load the converted
//! bundle into an opaque [`Recognizer`], then decode pen ink.
//! All numerics live in this crate's ported engine (`ink`,
//! `features`, `nn`, `vocab`, `decode`); this module only converts
//! types at the boundary. Panics never cross it — every fallible
//! operation returns [`RecognizerError`].
//!
//! [`Recognizer`] is plain data behind an `Arc` (`Send + Sync` by
//! construction), so foreign callers may share one instance across
//! threads.

use std::sync::Arc;

use crate::convert::{ConvertError, ConvertedModel};
use crate::engine::{self, Point};

/// One pen point in 0..255 pen coords. Timestamps are not carried:
/// conversion synthesizes 20ms steps for the whole ink (the JNI
/// fallback the engine was validated against).
#[derive(Debug, Clone, uniffi::Record)]
pub struct StrokePoint {
    pub x: f32,
    pub y: f32,
}

/// One hypothesis: the decoded text plus its score. Beam scores
/// are costs (lower ranks first); the greedy score is a mean
/// frame confidence (higher is surer). Order is what matters —
/// both lists arrive best first.
#[derive(Debug, Clone, uniffi::Record)]
pub struct Candidate {
    pub text: String,
    pub score: f64,
}

/// Converted runtime bundle: the dequantized net plus the JSON
/// vocab the decoder rebuilds its class table from.
#[derive(Debug, Clone, uniffi::Record)]
pub struct ConvertedBundle {
    pub safetensors: Vec<u8>,
}

impl From<ConvertedModel> for ConvertedBundle {
    fn from(model: ConvertedModel) -> Self {
        Self {
            safetensors: model.safetensors,
        }
    }
}

/// Failures surfaced across the FFI boundary.
///
/// Payloads are named fields (not tuple variants): the TypeScript
/// generator needs field names to emit valid types.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum RecognizerError {
    /// Pack or bundle bytes fail to decode.
    #[error("invalid model: {message}")]
    InvalidModel { message: String },
    /// Decoding failed.
    #[error("recognition failed: {message}")]
    RecognitionFailed { message: String },
}

impl From<ConvertError> for RecognizerError {
    fn from(e: ConvertError) -> Self {
        Self::InvalidModel { message: e.to_string() }
    }
}

/// Convert download packs into the runtime bundle: the `.tflite`
/// net plus the recospec protobuf become one `network.safetensors`.
/// Runs once per pack update; the Qt download path calls it after
/// unzipping, before installing.
#[uniffi::export]
pub fn convert_model(
    tflite_bytes: Vec<u8>,
    recospec_bytes: Vec<u8>,
) -> Result<ConvertedBundle, RecognizerError> {
    crate::convert::convert_model(&tflite_bytes, &recospec_bytes)
        .map(ConvertedBundle::from)
        .map_err(RecognizerError::from)
}

impl From<StrokePoint> for Point {
    fn from(p: StrokePoint) -> Self {
        Self { x: p.x, y: p.y }
    }
}

impl From<Point> for StrokePoint {
    fn from(p: Point) -> Self {
        Self { x: p.x, y: p.y }
    }
}

impl From<engine::Error> for RecognizerError {
    fn from(e: engine::Error) -> Self {
        match e {
            engine::Error::InvalidModel { message } => Self::InvalidModel { message },
            engine::Error::RecognitionFailed { message } => Self::RecognitionFailed { message },
        }
    }
}

fn points(strokes: Vec<Vec<StrokePoint>>) -> Vec<Vec<Point>> {
    strokes.into_iter().map(|s| s.into_iter().map(Point::from).collect()).collect()
}

/// Fractional stroke reveal for players (arc-length + interpolated
/// tip): constant drawing speed regardless of point density.
#[uniffi::export]
pub fn stroke_slice(points: Vec<StrokePoint>, fraction: f32) -> Vec<StrokePoint> {
    let points: Vec<Point> = points.into_iter().map(Point::from).collect();
    engine::stroke_slice(&points, fraction).into_iter().map(StrokePoint::from).collect()
}

/// Opaque recognizer over [`engine::Recognizer`].
#[derive(uniffi::Object)]
pub struct Recognizer(Arc<engine::Recognizer>);

#[uniffi::export]
impl Recognizer {
    /// Build a recognizer from converted bundle contents: the
    /// safetensors net (vocab rides its header metadata). Share
    /// the returned handle across threads and queries.
    #[uniffi::constructor]
    pub fn new(safetensors_bytes: Vec<u8>) -> Result<Arc<Self>, RecognizerError> {
        Ok(Arc::new(Self(engine::Recognizer::new(&safetensors_bytes)?)))
    }

    /// Decode pen strokes: one inner vec per stroke, in 0..255 pen
    /// coords. Returns the `nbest` best hypotheses, best first.
    /// Empty ink decodes to no candidates.
    pub fn recognize(&self, strokes: Vec<Vec<StrokePoint>>, nbest: u32) -> Result<Vec<Candidate>, RecognizerError> {
        let hits = self.0.recognize(&points(strokes), nbest);
        Ok(hits.into_iter().map(|h| Candidate { text: h.text, score: h.score }).collect())
    }

    /// Best-path decode, ignoring the language model entirely.
    pub fn recognize_greedy(&self, strokes: Vec<Vec<StrokePoint>>) -> Result<Candidate, RecognizerError> {
        let h = self.0.recognize_greedy(&points(strokes))?;
        Ok(Candidate { text: h.text, score: h.score })
    }

    /// The engine ships no word-level language model (the compact
    /// FST is a proprietary format): kept so callers can branch on
    /// it, always false.
    pub fn has_language_model(&self) -> bool {
        false
    }
}
