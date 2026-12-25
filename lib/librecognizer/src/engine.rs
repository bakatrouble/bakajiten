//! Native recognizer API: what Rust frontends use directly. The UniFFI
//! boundary in `ffi` wraps these types for the foreign-language frontends.

use std::sync::Arc;

use crate::convert::ConvertError;
use crate::decode::{ClassBoost, beam_search, greedy};
use crate::ink::Ink;
use crate::nn::{BiLstm, NnError};
use crate::vocab::{Vocab, VocabError};

/// One pen point in 0..255 pen coords. Timestamps are not carried:
/// the ink synthesizes 20ms steps.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

/// One recognition hypothesis.
#[derive(Debug, Clone)]
pub struct Candidate {
    pub text: String,
    pub score: f64,
}

/// Failures loading a model or decoding ink.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Pack or bundle bytes fail to decode.
    #[error("invalid model: {message}")]
    InvalidModel { message: String },
    /// Decoding failed.
    #[error("recognition failed: {message}")]
    RecognitionFailed { message: String },
}

impl From<ConvertError> for Error {
    fn from(e: ConvertError) -> Self {
        Self::InvalidModel { message: e.to_string() }
    }
}

impl From<NnError> for Error {
    fn from(e: NnError) -> Self {
        Self::InvalidModel { message: e.to_string() }
    }
}

impl From<VocabError> for Error {
    fn from(e: VocabError) -> Self {
        Self::InvalidModel { message: e.to_string() }
    }
}

/// Whole ink from pen strokes: one inner slice per stroke, timestamps
/// synthesized (20ms steps).
pub fn ink_from_pen(strokes: &[Vec<Point>]) -> Ink {
    Ink::from_raw(strokes.iter().map(|s| s.iter().map(|p| (p.x, p.y, None)).collect()).collect())
}

/// Fractional stroke reveal for players (arc-length + interpolated
/// tip): constant drawing speed regardless of point density.
pub fn stroke_slice(points: &[Point], fraction: f32) -> Vec<Point> {
    let Some(&first) = points.first() else { return Vec::new() };
    if fraction <= 0.0 {
        return Vec::new();
    }
    let segs: Vec<f64> = points.windows(2).map(|w| f64::hypot((w[1].x - w[0].x) as f64, (w[1].y - w[0].y) as f64)).collect();
    let total: f64 = segs.iter().sum();
    if total <= 0.0 {
        return vec![first];
    }
    let mut target = f64::min(fraction as f64, 1.0) * total;
    let mut out = vec![first];
    for (w, &seg) in points.windows(2).zip(&segs) {
        if target > seg {
            target -= seg;
            out.push(w[1]);
        } else {
            let t = if seg > 0.0 { target / seg } else { 0.0 };
            out.push(Point {
                x: (w[0].x as f64 + t * (w[1].x as f64 - w[0].x as f64)) as f32,
                y: (w[0].y as f64 + t * (w[1].y as f64 - w[0].y as f64)) as f32,
            });
            break;
        }
    }
    out
}

/// The converted Japanese bundle (safetensors net with the vocab in its
/// header metadata), plain data: share it across threads behind an `Arc`.
pub struct Recognizer {
    net: BiLstm,
    vocab: Vocab,
    boost: ClassBoost,
}

/// Beam width for interactive recognition: tegaki's GUI passes 8; the
/// beam follows the request, never dropping under it, so a `topK` strip
/// always has candidates to fill.
const INTERACTIVE_BEAM_WIDTH: usize = 8;

impl Recognizer {
    /// Build a recognizer from converted bundle contents.
    pub fn new(safetensors_bytes: &[u8]) -> Result<Arc<Self>, Error> {
        let net = BiLstm::from_bytes(safetensors_bytes)?;
        let (codepoints, classes, spec) = crate::convert::read_vocab(safetensors_bytes)?;
        let vocab = Vocab::new(codepoints)?;
        let classes: Vec<(String, f32)> = classes.into_iter().map(|(c, w)| (c, w as f32)).collect();
        let boost = ClassBoost::build(vocab.codepoints(), &classes, &spec);
        Ok(Arc::new(Self { net, vocab, boost }))
    }

    /// Decode pen strokes (0..255 pen coords): the `nbest` best
    /// hypotheses, best first. Empty ink decodes to no candidates.
    pub fn recognize(&self, strokes: &[Vec<Point>], nbest: u32) -> Vec<Candidate> {
        let ink = ink_from_pen(strokes);
        if ink.is_empty() {
            return Vec::new();
        }
        let (feats, _) = crate::features::extract(&ink, None, &crate::features::FeatureConfig::default());
        if feats.is_empty() {
            return Vec::new();
        }
        let logits = self.net.forward(&feats);
        let width = (nbest.max(1) as usize).max(INTERACTIVE_BEAM_WIDTH);
        let mut hits = beam_search(&logits, width, &self.boost, &self.vocab);
        hits.truncate(nbest.max(1) as usize);
        hits.into_iter().map(|h| Candidate { text: h.text, score: h.score as f64 }).collect()
    }

    /// Best-path decode, ignoring the language model entirely.
    pub fn recognize_greedy(&self, strokes: &[Vec<Point>]) -> Result<Candidate, Error> {
        let empty = || Error::RecognitionFailed { message: String::from("empty ink") };
        let ink = ink_from_pen(strokes);
        if ink.is_empty() {
            return Err(empty());
        }
        let (feats, _) = crate::features::extract(&ink, None, &crate::features::FeatureConfig::default());
        if feats.is_empty() {
            return Err(empty());
        }
        let logits = self.net.forward(&feats);
        let (text, conf) = greedy(&logits, &self.vocab);
        Ok(Candidate { text, score: conf as f64 })
    }
}
