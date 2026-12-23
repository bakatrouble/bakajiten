use super::Pt;

// ---------------------------------------------------------------------------
// cubic fitting (paper eq. 3-6, native schedule)
// ---------------------------------------------------------------------------

/// Solve 4x4 linear system `A x = b` (Gaussian elimination, partial pivot).
pub(super) fn solve4(a: [[f64; 4]; 4], b: [f64; 4]) -> [f64; 4] {
    let mut m = [[0.0f64; 5]; 4];
    for i in 0..4 {
        for j in 0..4 {
            m[i][j] = a[i][j];
        }
        m[i][4] = b[i];
    }
    for col in 0..4 {
        let mut piv = col;
        for r in col + 1..4 {
            if m[r][col].abs() > m[piv][col].abs() {
                piv = r;
            }
        }
        m.swap(col, piv);
        let d = m[col][col];
        if d.abs() < 1e-18 {
            continue;
        }
        for r in 0..4 {
            if r != col {
                let f = m[r][col] / d;
                for c in col..5 {
                    m[r][c] -= f * m[col][c];
                }
            }
        }
    }
    [0, 1, 2, 3].map(|i| {
        let d = m[i][i];
        if d.abs() < 1e-18 {
            0.0
        } else {
            m[i][4] / d
        }
    })
}

/// Least-squares power-basis fit. N<4: fit degree N-1, zero-pad (a 2-point
/// segment is an exact straight line). N==1: singleton at the point.
pub(super) fn fit_omega(pts: &[Pt], s: &[f64]) -> [[f64; 3]; 4] {
    let n = pts.len();
    assert_eq!(n, s.len());
    if n == 1 {
        let mut o = [[0.0; 3]; 4];
        o[0][0] = pts[0][0];
        o[0][1] = pts[0][1];
        return o; // time polynomial stays zero (native singleton path)
    }
    let mut mtm = [[0.0f64; 4]; 4];
    let mut mtz = [[0.0f64; 3]; 4];
    for (p, &si) in pts.iter().zip(s) {
        let v = [1.0, si, si * si, si * si * si];
        for i in 0..4 {
            for j in 0..4 {
                mtm[i][j] += v[i] * v[j];
            }
            for k in 0..3 {
                mtz[i][k] += v[i] * p[k];
            }
        }
    }
    let mut omega = [[0.0f64; 3]; 4];
    if n >= 4 {
        for k in 0..3 {
            let col = solve4(mtm, [mtz[0][k], mtz[1][k], mtz[2][k], mtz[3][k]]);
            for i in 0..4 {
                omega[i][k] = col[i];
            }
        }
        return omega;
    }
    fit_omega_underdetermined(pts, s)
}

/// Underdetermined fit (N<4): highest exactly-determined degree,
/// zero-padded.
pub(super) fn fit_omega_underdetermined(pts: &[Pt], s: &[f64]) -> [[f64; 3]; 4] {
    let n = pts.len();
    let mut sub_mtm = [[0.0f64; 4]; 4];
    let mut sub_mtz = [[0.0f64; 3]; 4];
    for (p, &si) in pts.iter().zip(s) {
        let mut v = [0.0; 4];
        for (i, vi) in v.iter_mut().enumerate().take(n) {
            *vi = si.powi(i as i32);
        }
        for i in 0..n {
            for j in 0..n {
                sub_mtm[i][j] += v[i] * v[j];
            }
            for k in 0..3 {
                sub_mtz[i][k] += v[i] * p[k];
            }
        }
    }
    let mut omega = [[0.0f64; 3]; 4];
    for k in 0..3 {
        let mut b = [0.0; 4];
        for i in 0..n {
            b[i] = sub_mtz[i][k];
        }
        let mut a = [[0.0; 4]; 4];
        for i in 0..n {
            for j in 0..n {
                a[i][j] = sub_mtm[i][j];
            }
            a[i][i] += 1e-12;
        }
        let col = solve4(a, b);
        for i in 0..n {
            omega[i][k] = col[i];
        }
    }
    omega
}

pub(super) fn eval_poly(o: &[f64; 4], s: f64) -> f64 {
    o[0] + s * (o[1] + s * (o[2] + s * o[3]))
}
pub(super) fn eval_deriv(o: &[f64; 4], s: f64) -> f64 {
    o[1] + s * (2.0 * o[2] + s * 3.0 * o[3])
}
pub(super) fn eval_deriv2(o: &[f64; 4], s: f64) -> f64 {
    2.0 * o[2] + s * 6.0 * o[3]
}

/// Sum of squared errors (eq.3, includes time).
pub(super) fn sse_of(pts: &[Pt], s: &[f64], omega: &[[f64; 3]; 4]) -> f64 {
    let mut e = 0.0;
    for (p, &si) in pts.iter().zip(s) {
        for k in 0..3 {
            let d = eval_poly(&[omega[0][k], omega[1][k], omega[2][k], omega[3][k]], si) - p[k];
            e += d * d;
        }
    }
    e
}

/// Chord-length s in [0,1]; uniform fallback for zero spatial extent.
pub(super) fn initial_s(pts: &[Pt]) -> Vec<f64> {
    let n = pts.len();
    let mut s = vec![0.0; n];
    if n > 1 {
        let mut dist = vec![0.0; n];
        for i in 1..n {
            let dx = pts[i][0] - pts[i - 1][0];
            let dy = pts[i][1] - pts[i - 1][1];
            dist[i] = dist[i - 1] + (dx * dx + dy * dy).sqrt();
        }
        let total = dist[n - 1];
        if total > 1e-12 {
            for i in 0..n {
                s[i] = dist[i] / total;
            }
        } else {
            for (i, si) in s.iter_mut().enumerate() {
                *si = i as f64 / (n - 1).max(1) as f64;
            }
        }
    }
    s
}

/// Fit one cubic: alternate least squares with Newton reprojection (eq.6,
/// x/y only). A Newton step that does not strictly descend is rejected
/// (keeps the previous fit) rather than letting s wander into degeneracy.
pub(super) fn fit_curve(pts: &[Pt], iters: usize) -> ([[f64; 3]; 4], f64, Vec<f64>) {
    let n = pts.len();
    let mut s = initial_s(pts);
    let mut omega = fit_omega(pts, &s);
    let mut sse = sse_of(pts, &s, &omega);
    for _ in 0..iters {
        let ox = [omega[0][0], omega[1][0], omega[2][0], omega[3][0]];
        let oy = [omega[0][1], omega[1][1], omega[2][1], omega[3][1]];
        let mut s_new = s.clone();
        for i in 0..n {
            let si = s[i];
            let fx = eval_poly(&ox, si) - pts[i][0];
            let fy = eval_poly(&oy, si) - pts[i][1];
            let dx = eval_deriv(&ox, si);
            let dy = eval_deriv(&oy, si);
            let num = dx * fx + dy * fy;
            let den = eval_deriv2(&ox, si) * fx - dx * dx
                + eval_deriv2(&oy, si) * fy
                - dy * dy;
            if den.abs() > 1e-12 {
                s_new[i] = (si - num / den).clamp(0.0, 1.0);
            }
        }
        let omega_new = fit_omega(pts, &s_new);
        let sse_new = sse_of(pts, &s_new, &omega_new);
        if sse_new > sse - 1e-12 {
            break;
        }
        s = s_new;
        omega = omega_new;
        sse = sse_new;
        if std::env::var("TEGAKI_DEBUG").is_ok() {
            eprintln!("  iter sse={sse:.5}");
        }
    }
    if std::env::var("TEGAKI_DEBUG2").is_ok() {
        eprintln!(
            "fit n={n} sse={sse:.4} tspan=[{:.3},{:.3}] gam=[{:.2},{:.2},{:.2},{:.2}]",
            pts.first().map(|p| p[2]).unwrap_or(0.0),
            pts.last().map(|p| p[2]).unwrap_or(0.0),
            omega[0][2],
            omega[1][2],
            omega[2][2],
            omega[3][2]
        );
    }
    (omega, sse, s)
}
/// Bbox diagonal of point set (spatial only).
pub(super) fn bbox_diag(pts: &[Pt]) -> f64 {
    if pts.is_empty() {
        return 0.0;
    }
    let (mut mnx, mut mxx, mut mny, mut mxy) =
        (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for p in pts {
        mnx = mnx.min(p[0]);
        mxx = mxx.max(p[0]);
        mny = mny.min(p[1]);
        mxy = mxy.max(p[1]);
    }
    ((mxx - mnx).powi(2) + (mxy - mny).powi(2)).sqrt()
}
