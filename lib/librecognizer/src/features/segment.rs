use super::curve::{eval_deriv, eval_deriv2, fit_curve};
use super::{FeatureConfig, Pt, fit_failures};

/// Earliest argmin corner with neighbours at radius `tol1*diag` on both sides.
pub(super) fn split_at_min_angle(pts: &[Pt], radius: f64) -> Option<usize> {
    let mut best: Option<(f64, usize)> = None; // (score, idx), strictly decreasing
    for i in 1..pts.len().saturating_sub(1) {
        let mut l = i - 1;
        while l > 0
            && ((pts[i][0] - pts[l][0]).powi(2) + (pts[i][1] - pts[l][1]).powi(2)).sqrt() < radius
        {
            l -= 1;
        }
        let mut r = i + 1;
        while r + 1 < pts.len()
            && ((pts[r][0] - pts[i][0]).powi(2) + (pts[r][1] - pts[i][1]).powi(2)).sqrt() < radius
        {
            r += 1;
        }
        // Exhausting either side skips the candidate.
        let dl = ((pts[i][0] - pts[l][0]).powi(2) + (pts[i][1] - pts[l][1]).powi(2)).sqrt();
        let dr = ((pts[r][0] - pts[i][0]).powi(2) + (pts[r][1] - pts[i][1]).powi(2)).sqrt();
        if dl < radius || dr < radius {
            continue;
        }
        let (ax, ay) = (pts[i][0] - pts[l][0], pts[i][1] - pts[l][1]);
        let (bx, by) = (pts[r][0] - pts[i][0], pts[r][1] - pts[i][1]);
        let denom = (ax * ax + ay * ay).sqrt() * (bx * bx + by * by).sqrt();
        if denom <= 0.0 {
            continue;
        }
        let score = (ax * bx + ay * by) / denom;
        if score < best.map(|(s, _)| s).unwrap_or(1.0) {
            best = Some((score, i));
        }
    }
    best.map(|(_, i)| i)
}

/// Max-curvature split: 100-sample interior grid, nearest input parameter.
pub(super) fn split_at_max_curvature(pts: &[Pt], omega: &[[f64; 3]; 4], s: &[f64]) -> usize {
    let n = pts.len();
    let (a, b) = (s[1], s[n - 2]);
    let mut best_ss = a;
    let mut best_k = f64::NEG_INFINITY;
    let ox = [omega[0][0], omega[1][0], omega[2][0], omega[3][0]];
    let oy = [omega[0][1], omega[1][1], omega[2][1], omega[3][1]];
    for j in 0..100 {
        let f = j as f64 / 99.0;
        let ss = if a.abs() <= b.abs() { a + (b - a) * f } else { b + (a - b) * (1.0 - f) };
        let ss = if j == 99 { b } else { ss };
        let dx = eval_deriv(&ox, ss);
        let dy = eval_deriv(&oy, ss);
        let ddx = eval_deriv2(&ox, ss);
        let ddy = eval_deriv2(&oy, ss);
        let num = (dx * ddy - dy * ddx).abs();
        let sp2 = dx * dx + dy * dy;
        let den = (sp2 * sp2 * sp2).sqrt();
        let kappa = if den > 0.0 { num / den } else { 0.0 };
        if kappa > best_k {
            best_k = kappa;
            best_ss = ss;
        }
    }
    // Earliest nearest input parameter among interior points.
    let mut best_i = 1;
    let mut best_d = f64::INFINITY;
    for (i, &si) in s.iter().enumerate().take(n - 1).skip(1) {
        let d = (si - best_ss).abs();
        if d < best_d {
            best_d = d;
            best_i = i;
        }
    }
    best_i.clamp(1, n - 2)
}

/// Recursively split point set; carries the ORIGINAL stroke scale.
/// N<4 segments are accepted as-is (exact fit, no geometric gate).
pub(super) fn split_points(pts: &[Pt], cfg: &FeatureConfig, diag: f64) -> Vec<Vec<Pt>> {
    if pts.len() < 4 {
        return vec![pts.to_vec()];
    }
    let (omega, _, s) = fit_curve(pts, cfg.fit_iters);
    let (wrong, bend) = fit_failures(pts, &omega, &s, cfg, diag);
    if !(wrong || bend) {
        return vec![pts.to_vec()];
    }
    let mut idx = if wrong {
        split_at_min_angle(pts, cfg.tol1 * diag)
    } else {
        None
    };
    if idx.is_none() {
        if !bend {
            return vec![pts.to_vec()];
        }
        idx = Some(split_at_max_curvature(pts, &omega, &s));
    }
    let Some(idx) = idx else {
        return vec![pts.to_vec()];
    };
    let k = idx.clamp(1, pts.len() - 2);
    let mut out = split_points(&pts[..=k], cfg, diag);
    out.extend(split_points(&pts[k..], cfg, diag));
    out
}

/// Merge adjacent segments when the combined fit passes the gates.
/// Operates on point sets (drops the duplicated joint), repeats to fixpoint.
pub(super) fn merge_segments(segs: Vec<Vec<Pt>>, cfg: &FeatureConfig, diag: f64) -> Vec<Vec<Pt>> {
    let mut segs = segs;
    if segs.len() < 2 {
        return segs;
    }
    loop {
        let mut changed = false;
        let mut out: Vec<Vec<Pt>> = Vec::with_capacity(segs.len());
        let mut i = 0;
        while i < segs.len() {
            if i + 1 < segs.len() {
                let mut combined = segs[i].clone();
                combined.extend_from_slice(&segs[i + 1][1..]);
                let (omega, _, s) = fit_curve(&combined, cfg.fit_iters);
                let (wrong, bend) = fit_failures(&combined, &omega, &s, cfg, diag);
                if !wrong && !bend {
                    out.push(combined);
                    i += 2;
                    changed = true;
                    continue;
                }
            }
            out.push(segs[i].clone());
            i += 1;
        }
        segs = out;
        if !changed {
            break;
        }
    }
    segs
}

/// Power basis -> Bézier control points (x/y).
pub(super) fn control_points(omega: &[[f64; 3]; 4]) -> [[f64; 2]; 4] {
    let (ax, ay) = ([omega[0][0], omega[1][0], omega[2][0], omega[3][0]], [omega[0][1], omega[1][1], omega[2][1], omega[3][1]]);
    let p0 = [ax[0], ay[0]];
    let p1 = [ax[0] + ax[1] / 3.0, ay[0] + ay[1] / 3.0];
    let p2 = [2.0 * p1[0] - p0[0] + ax[2] / 3.0, 2.0 * p1[1] - p0[1] + ay[2] / 3.0];
    let p3 = [ax[0] + ax[1] + ax[2] + ax[3], ay[0] + ay[1] + ay[2] + ay[3]];
    [p0, p1, p2, p3]
}

/// Encode one curve as the native 10-vector:
/// `(pen_down, dx, dy, a1, d1, a2, d2, dt, start_leg, end_leg)`.
/// `a1` = signed D→V angle, `a2` = signed −D→W angle (atan2 unconditional);
/// `d1/d2` are control-arm / endpoint ratios (0 when L == 0 exactly);
/// time legs come straight from the power-basis γ (no cancellation).
pub(super) fn encode_curve(omega: &[[f64; 3]; 4], pen_down: bool) -> [f32; 10] {
    let [p0, p1, p2, p3] = control_points(omega);
    let (ex, ey) = (p3[0] - p0[0], p3[1] - p0[1]);
    let len = (ex * ex + ey * ey).sqrt();
    let (vx, vy) = (p1[0] - p0[0], p1[1] - p0[1]);
    let (wx, wy) = (p2[0] - p3[0], p2[1] - p3[1]);
    let (d1, d2) = if len > 0.0 {
        ((vx * vx + vy * vy).sqrt() / len, (wx * wx + wy * wy).sqrt() / len)
    } else {
        (0.0, 0.0)
    };
    let a1 = (ex * vy - ey * vx).atan2(ex * vx + ey * vy);
    let a2 = (ey * wx - ex * wy).atan2(-(ex * wx + ey * wy));
    let (g1, g2, g3) = (omega[1][2], omega[2][2], omega[3][2]);
    let dt = g1 + g2 + g3;
    let start_leg = g1 / 3.0;
    let end_leg = -g1 / 3.0 - 2.0 * g2 / 3.0 - g3;
    [
        if pen_down { 1.0 } else { 0.0 },
        ex as f32,
        ey as f32,
        a1 as f32,
        d1 as f32,
        a2 as f32,
        d2 as f32,
        dt as f32,
        start_leg as f32,
        end_leg as f32,
    ]
}
