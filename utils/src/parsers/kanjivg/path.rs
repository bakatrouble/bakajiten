//! SVG path `d` parsing: tokenize an SVG path string and flatten
//! M/L/H/V/C/S/Q/T/A segments into a sampled [`Stroke`].

use dict::kanji::{Point, Stroke};

/// Parse an SVG path `d` string into a polyline by sampling curves.
///
/// Supports M/L/H/V/C/S/Q/T/A (A approximated as line to endpoint) and
/// relative variants. Numbers may be comma/space separated, including
/// compact forms like `M10-20` (handled via tokenizer).
#[allow(
    clippy::cognitive_complexity,
    reason = "SVG path state machine; branches are the path commands"
)]
pub fn parse_path_d(d: &str) -> Option<Stroke> {
    let tokens = tokenize_path(d);
    if tokens.is_empty() {
        return None;
    }
    let mut pts: Vec<Point> = Vec::new();
    let mut cx = 0.0f32;
    let mut cy = 0.0f32;
    let mut sx = 0.0f32; // subpath start
    let mut sy = 0.0f32;
    let mut i = 0;
    let mut cmd = 'M';

    while i < tokens.len() {
        let t = &tokens[i];
        if t.len() == 1 && t.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) {
            cmd = t.chars().next().unwrap_or_default();
            i += 1;
            if cmd == 'Z' || cmd == 'z' {
                // close: line back to subpath start
                pts.push(Point::new(sx, sy));
                cx = sx;
                cy = sy;
            }
            continue;
        }
        let rel = cmd.is_ascii_lowercase();
        match cmd.to_ascii_uppercase() {
            'M' => {
                if i + 1 >= tokens.len() {
                    break;
                }
                let (x, y) = (num(&tokens[i]), num(&tokens[i + 1]));
                i += 2;
                let (x, y) = if rel { (cx + x, cy + y) } else { (x, y) };
                cx = x;
                cy = y;
                sx = x;
                sy = y;
                pts.push(Point::new(x, y));
                // subsequent implicit pairs are linetos
                cmd = if rel { 'l' } else { 'L' };
            }
            'L' => {
                if i + 1 >= tokens.len() {
                    break;
                }
                let (x, y) = (num(&tokens[i]), num(&tokens[i + 1]));
                i += 2;
                let (x, y) = if rel { (cx + x, cy + y) } else { (x, y) };
                cx = x;
                cy = y;
                pts.push(Point::new(x, y));
            }
            'H' => {
                let x = num(&tokens[i]);
                i += 1;
                cx = if rel { cx + x } else { x };
                pts.push(Point::new(cx, cy));
            }
            'V' => {
                let y = num(&tokens[i]);
                i += 1;
                cy = if rel { cy + y } else { y };
                pts.push(Point::new(cx, cy));
            }
            'C' => {
                if i + 5 >= tokens.len() {
                    break;
                }
                let mut c = [0.0f32; 6];
                for k in 0..6 {
                    c[k] = num(&tokens[i + k]);
                }
                i += 6;
                let (x1, y1, x2, y2, x, y) = if rel {
                    (
                        cx + c[0],
                        cy + c[1],
                        cx + c[2],
                        cy + c[3],
                        cx + c[4],
                        cy + c[5],
                    )
                } else {
                    (c[0], c[1], c[2], c[3], c[4], c[5])
                };
                sample_cubic(&mut pts, (cx, cy), (x1, y1), (x2, y2), (x, y), 12);
                cx = x;
                cy = y;
            }
            'S' => {
                // smooth cubic: reflect previous control point — we don't track
                // it, so treat first control == current point.
                if i + 3 >= tokens.len() {
                    break;
                }
                let mut c = [0.0f32; 4];
                for k in 0..4 {
                    c[k] = num(&tokens[i + k]);
                }
                i += 4;
                let (x2, y2, x, y) = if rel {
                    (cx + c[0], cy + c[1], cx + c[2], cy + c[3])
                } else {
                    (c[0], c[1], c[2], c[3])
                };
                sample_cubic(&mut pts, (cx, cy), (cx, cy), (x2, y2), (x, y), 12);
                cx = x;
                cy = y;
            }
            'Q' => {
                if i + 3 >= tokens.len() {
                    break;
                }
                let mut c = [0.0f32; 4];
                for k in 0..4 {
                    c[k] = num(&tokens[i + k]);
                }
                i += 4;
                let (x1, y1, x, y) = if rel {
                    (cx + c[0], cy + c[1], cx + c[2], cy + c[3])
                } else {
                    (c[0], c[1], c[2], c[3])
                };
                sample_quad(&mut pts, (cx, cy), (x1, y1), (x, y), 10);
                cx = x;
                cy = y;
            }
            'T' => {
                if i + 1 >= tokens.len() {
                    break;
                }
                let (x, y) = (num(&tokens[i]), num(&tokens[i + 1]));
                i += 2;
                let (x, y) = if rel { (cx + x, cy + y) } else { (x, y) };
                sample_quad(&mut pts, (cx, cy), (cx, cy), (x, y), 6);
                cx = x;
                cy = y;
            }
            'A' => {
                // Arc: skip radii/rotation/flags, line to endpoint.
                if i + 6 >= tokens.len() {
                    break;
                }
                let (x, y) = (num(&tokens[i + 5]), num(&tokens[i + 6]));
                i += 7;
                let (x, y) = if rel { (cx + x, cy + y) } else { (x, y) };
                cx = x;
                cy = y;
                pts.push(Point::new(x, y));
            }
            _ => {
                i += 1; // unknown command: skip one token
            }
        }
    }
    if pts.is_empty() {
        None
    } else {
        Some(Stroke(pts))
    }
}

fn num(s: &str) -> f32 {
    s.parse::<f32>().unwrap_or(0.0)
}

fn tokenize_path(d: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let chars = d.chars().peekable();
    let flush = |cur: &mut String, out: &mut Vec<String>| {
        if !cur.is_empty() {
            out.push(std::mem::take(cur));
        }
    };
    for c in chars {
        if c.is_ascii_alphabetic() {
            flush(&mut cur, &mut out);
            out.push(c.to_string());
        } else if c == ',' || c.is_whitespace() {
            flush(&mut cur, &mut out);
        } else if c == '-' || c == '+' {
            // sign starts a new number unless it directly follows e/E
            // or is the first char of the current number
            let is_exp = cur.ends_with('e') || cur.ends_with('E');
            if !cur.is_empty() && !is_exp {
                flush(&mut cur, &mut out);
            }
            cur.push(c);
        } else if c == '.' {
            if cur.contains('.') && !cur.to_lowercase().contains('e') {
                flush(&mut cur, &mut out);
            }
            cur.push(c);
        } else {
            cur.push(c);
        }
    }
    flush(&mut cur, &mut out);
    out
}

fn sample_cubic(
    pts: &mut Vec<Point>,
    p0: (f32, f32),
    p1: (f32, f32),
    p2: (f32, f32),
    p3: (f32, f32),
    n: usize,
) {
    for k in 1..=n {
        let t = k as f32 / n as f32;
        let mt = 1.0 - t;
        let x = mt * mt * mt * p0.0
            + 3.0 * mt * mt * t * p1.0
            + 3.0 * mt * t * t * p2.0
            + t * t * t * p3.0;
        let y = mt * mt * mt * p0.1
            + 3.0 * mt * mt * t * p1.1
            + 3.0 * mt * t * t * p2.1
            + t * t * t * p3.1;
        pts.push(Point::new(x, y));
    }
}

fn sample_quad(pts: &mut Vec<Point>, p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), n: usize) {
    for k in 1..=n {
        let t = k as f32 / n as f32;
        let mt = 1.0 - t;
        let x = mt * mt * p0.0 + 2.0 * mt * t * p1.0 + t * t * p2.0;
        let y = mt * mt * p0.1 + 2.0 * mt * t * p1.1 + t * t * p2.1;
        pts.push(Point::new(x, y));
    }
}
