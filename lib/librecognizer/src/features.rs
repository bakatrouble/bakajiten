//! Ink preprocessing + Bézier-curve feature encoding.
//!
//! Faithful port of the production pipeline as recovered by independent
//! reverse-engineering (validated 74/74 against the real SDK — notably,
//! the 2019 paper's feature order is WRONG; see below).
//!
//! Pipeline per stroke: thin (near-duplicate collapse) -> time rescale
//! (`t *= spatial_len/duration`, no origin shift) -> recursive split ->
//! merge -> refit -> 10-dim encode. Preprocessing: global `t -= t0`,
//! hallucinate all-20ms timestamps only on x/t length mismatch, ink-bbox
//! size normalization, 2-point pen-up bridges fitted as real strokes.
//!
//! Feature layout (native `CoeffsToFeaturesAnglesRatios`):
//! `(pen_down, dx, dy, a1, d1, a2, d2, dt, start_leg, end_leg)` with
//! pen_down = 1.0 for real strokes / 0.0 for pen-up bridges, signed angles,
//! and Bézier time legs (`dt = T3−T0`, `start = T1−T0`, `end = T2−T3`).

use crate::ink::Ink;

mod curve;
mod segment;

use curve::{bbox_diag, eval_poly, fit_curve};
use segment::{control_points, encode_curve, merge_segments, split_points};

/// Curve-fit acceptance parameters (mirror `CurveSettings`, = recospec values).
#[derive(Debug, Clone)]
pub struct FeatureConfig {
    /// Corner-neighbour radius / stroke bbox diagonal.
    pub tol1: f64, // feature_params.1 = 0.05
    /// Max spatial residual / bbox diagonal.
    pub tol2: f64, // feature_params.2 = 0.02
    /// RMS spatial residual / bbox diagonal.
    pub tol3: f64, // feature_params.3 = 0.01
    /// Control-polygon / endpoint-distance ratio limit.
    pub max_arc_ratio: f64, // feature_params.4 = 3.0
    /// Minimum adjacent control-leg cosine.
    pub split_cos_threshold: f64, // feature_params.5 = -0.8
    /// Newton/fit iterations per curve.
    pub fit_iters: usize,
}

impl Default for FeatureConfig {
    fn default() -> Self {
        Self {
            tol1: 0.05,
            tol2: 0.02,
            tol3: 0.01,
            max_arc_ratio: 3.0,
            split_cos_threshold: -0.8,
            fit_iters: 8,
        }
    }
}

type Pt = [f64; 3]; // (x, y, t)

/// One stroke with a pen flag. Bridges (pen_up) are fitted like real strokes.
#[derive(Clone)]
struct Stroke {
    pts: Vec<Pt>,
    pen_up: bool,
}

/// Max-cardinality minimum-spacing chain (thinning). Keeps a max-size subset
/// where consecutive kept points exceed `e` in BOTH cumulative length and
/// Euclidean distance. `e` scales with the whole-stroke bbox diagonal.
fn thin_points(pts: &[Pt]) -> Vec<Pt> {
    let n = pts.len();
    if n < 2 {
        return pts.to_vec();
    }
    let mut dist = vec![0.0; n];
    for i in 1..n {
        dist[i] = dist[i - 1]
            + ((pts[i][0] - pts[i - 1][0]).powi(2) + (pts[i][1] - pts[i - 1][1]).powi(2)).sqrt();
    }
    let e = bbox_diag(pts) * 0.0003452669770922512;
    let e2 = e * e;
    let mut length = vec![1usize; n];
    let mut pred: Vec<usize> = (0..n).collect();
    let mut prefixmax = vec![1usize; n];
    let mut best = 0usize;
    for i in 1..n {
        pred[i] = i;
        let mut j = i;
        loop {
            if j == 0 {
                break;
            }
            j -= 1;
            if length[i] > prefixmax[j] + 1 {
                break;
            }
            let candidate = length[j] + 1;
            if candidate >= length[i]
                && dist[i] - dist[j] > e
                && {
                    let dx = pts[i][0] - pts[j][0];
                    let dy = pts[i][1] - pts[j][1];
                    dx * dx + dy * dy > e2
                }
            {
                length[i] = candidate;
                pred[i] = j;
                if length[i] >= length[best] {
                    best = i;
                }
            }
        }
        prefixmax[i] = length[best];
    }
    let mut idx = Vec::with_capacity(length[best]);
    let mut cur = best;
    for _ in 0..length[best] {
        idx.push(cur);
        cur = pred[cur];
    }
    idx.reverse();
    idx.into_iter().map(|i| pts[i]).collect()
}

/// Per-stroke fitter time rescale (after thinning): `t *= L/duration` with L
/// = spatial length over retained points. No origin subtraction; nonpositive
/// duration zeroes the time column.
fn rescale_time(pts: &mut [Pt]) {
    if pts.is_empty() {
        return;
    }
    let duration = pts[pts.len() - 1][2] - pts[0][2];
    if duration.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
        for p in pts.iter_mut() {
            p[2] = 0.0;
        }
        return;
    }
    let mut len = 0.0;
    for w in pts.windows(2) {
        len += ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt();
    }
    let k = len / duration;
    for p in pts.iter_mut() {
        p[2] *= k;
    }
}

/// Acceptance gates: max/RMS *spatial* residual vs whole-stroke bbox
/// diagonal, plus (N>=4) the control-polygon gate. Returns
/// (residual_fail, bend_fail).
fn fit_failures(
    pts: &[Pt],
    omega: &[[f64; 3]; 4],
    s: &[f64],
    cfg: &FeatureConfig,
    diag: f64,
) -> (bool, bool) {
    let mut max_e = 0.0f64;
    let mut sum = 0.0f64;
    for (p, &si) in pts.iter().zip(s) {
        let dx = eval_poly(&[omega[0][0], omega[1][0], omega[2][0], omega[3][0]], si) - p[0];
        let dy = eval_poly(&[omega[0][1], omega[1][1], omega[2][1], omega[3][1]], si) - p[1];
        let e = dx * dx + dy * dy;
        max_e = max_e.max(e);
        sum += e;
    }
    let max_err = max_e.sqrt();
    let rms_err = (sum / pts.len().max(1) as f64).sqrt();
    let wrong = max_err > cfg.tol2 * diag || rms_err > cfg.tol3 * diag;
    if pts.len() < 4 {
        return (wrong, false);
    }
    let cp = control_points(omega);
    let (p0, p1, p2, p3) = (cp[0], cp[1], cp[2], cp[3]);
    let (vx, vy) = (p1[0] - p0[0], p1[1] - p0[1]);
    let (mx, my) = (p2[0] - p1[0], p2[1] - p1[1]);
    let (wx, wy) = (p2[0] - p3[0], p2[1] - p3[1]);
    let (lv, lm, lw) = (
        (vx * vx + vy * vy).sqrt(),
        (mx * mx + my * my).sqrt(),
        (wx * wx + wy * wy).sqrt(),
    );
    let chord = ((p3[0] - p0[0]).powi(2) + (p3[1] - p0[1]).powi(2)).sqrt();
    let ratio = (lv + lm + lw) / chord; // NaN/Inf if chord == 0
    let a = (vx * mx + vy * my) / lv; // may be +-inf/NaN on degenerate legs
    let b = -(wx * mx + wy * my) / lw;
    // x86 MINSS semantics: pick `a` unless b is strictly less (NaN -> a).
    let minimum = if b < a { b } else { a };
    let score = minimum / lm;
    let bend = !(chord > 0.0 && ratio <= cfg.max_arc_ratio && score >= cfg.split_cos_threshold);
    (wrong, bend)
}

/// Full pipeline: ink -> time-major feature sequence.
/// Returns (features, curve count). Gaps are real fitted 2-point strokes.
pub fn extract(ink: &Ink, _area: Option<(f32, f32)>, cfg: &FeatureConfig) -> (Vec<[f32; 10]>, usize) {
    // 1-2. Collect strokes; global t origin; hallucinate if lengths mismatch.
    // (Ink always carries t per point; the GUI/CLI synthetic-20ms fallback in
    // Ink::from_raw covers missing timestamps, so lengths always match here.)
    let mut strokes: Vec<Stroke> = Vec::new();
    for s in &ink.strokes {
        if s.points.is_empty() {
            continue;
        }
        strokes.push(Stroke {
            pts: s.points.iter().map(|p| [p.x as f64, p.y as f64, p.t as f64]).collect(),
            pen_up: false,
        });
    }
    if strokes.is_empty() {
        return (vec![], 0);
    }
    normalize_time_strokes(&mut strokes);
    // (x/t length mismatch cannot happen here: Ink always carries t per point.
    // The GUI/CLI synthetic-20ms fallback in Ink::from_raw covers missing t.)
    // 3. Size normalize (no writing guide): ink bbox.
    normalize_size_strokes(&mut strokes);
    // 4. Pen-up bridges (fitted as real strokes downstream).
    let mut seq: Vec<Stroke> = Vec::with_capacity(strokes.len() * 2);
    for (i, s) in strokes.iter().enumerate() {
        seq.push(s.clone());
        if i + 1 < strokes.len()
            && let (Some(&a), Some(&b)) = (s.pts.last(), strokes[i + 1].pts.first())
        {
            seq.push(Stroke { pts: vec![a, b], pen_up: true });
        }
    }
    // 5. Per stroke: thin -> rescale time -> split -> merge -> refit -> encode.
    let mut feats = Vec::new();
    let mut n_curves = 0;
    for stroke in &seq {
        if stroke.pts.is_empty() {
            continue;
        }
        let diag = bbox_diag(&stroke.pts);
        let mut pts = thin_points(&stroke.pts);
        rescale_time(&mut pts);
        let segs = split_points(&pts, cfg, diag);
        let merged = merge_segments(segs, cfg, diag);
        for seg in &merged {
            let (omega, _, _) = fit_curve(seg, cfg.fit_iters);
            feats.push(encode_curve(&omega, !stroke.pen_up));
            n_curves += 1;
            if std::env::var("TEGAKI_DEBUG3").is_ok() {
                let cp = control_points(&omega);
                eprintln!(
                    "curve n={} p0=({:.3},{:.3}) p1=({:.3},{:.3}) p2=({:.3},{:.3}) p3=({:.3},{:.3})",
                    seg.len(),
                    cp[0][0],
                    cp[0][1],
                    cp[1][0],
                    cp[1][1],
                    cp[2][0],
                    cp[2][1],
                    cp[3][0],
                    cp[3][1]
                );
            }
        }
    }
    (feats, n_curves)
}

fn normalize_time_strokes(strokes: &mut [Stroke]) {
    let t0 = strokes.iter().flat_map(|s| s.pts.first().map(|p| p[2])).next();
    let Some(t0) = t0 else { return };
    for s in strokes.iter_mut() {
        for p in s.pts.iter_mut() {
            p[2] -= t0;
        }
    }
}

fn normalize_size_strokes(strokes: &mut [Stroke]) {
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    for s in strokes.iter() {
        for p in &s.pts {
            xs.push(p[0]);
            ys.push(p[1]);
        }
    }
    if xs.is_empty() {
        return;
    }
    let (mut xmin, mut xmax) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut ymin, mut ymax) = (f64::INFINITY, f64::NEG_INFINITY);
    for (&x, &y) in xs.iter().zip(&ys) {
        xmin = xmin.min(x);
        xmax = xmax.max(x);
        ymin = ymin.min(y);
        ymax = ymax.max(y);
    }
    let _ = xmin;
    let mut h = (ymax - ymin).max((xmax - xmin) / 100.0);
    if h < 2f64.powi(-23) {
        h = 1.0;
    }
    let x0 = strokes.iter().flat_map(|s| s.pts.first()).next().map(|p| p[0]).unwrap_or(0.0);
    for s in strokes.iter_mut() {
        for p in s.pts.iter_mut() {
            p[0] = (p[0] - x0) / h;
            p[1] = (p[1] - ymin) / h;
        }
    }
}
