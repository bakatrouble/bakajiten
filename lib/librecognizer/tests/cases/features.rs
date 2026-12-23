use recognizer::features::*;
use recognizer::ink::{Ink, Point, Stroke as InkStroke};

fn line_ink() -> Ink {
    Ink {
        strokes: vec![InkStroke {
            points: (0..11)
                .map(|i| Point {
                    x: i as f32 * 10.0,
                    y: 5.0,
                    t: i as f32 * 10.0,
                })
                .collect(),
        }],
    }
}

#[test]
fn straight_line_features() {
    // Straight horizontal line: pen_down=1, dx>0, dy~0, d1=d2=1/3, angles~0.
    let (feats, n) = extract(&line_ink(), None, &FeatureConfig::default());
    assert!(!feats.is_empty());
    assert!(n > 0);
    let f = &feats[0];
    assert!(
        f.iter().all(|v| v.is_finite()),
        "all features finite: {f:?}"
    );
    assert_eq!(f[0], 1.0, "pen_down flag first");
    assert!(f[1] > 0.0, "dx positive");
    assert!(f[2].abs() < 0.05, "dy ~ 0, got {}", f[2]);
    assert!((f[4] - 1.0 / 3.0).abs() < 0.05, "d1 ~ 1/3, got {}", f[4]);
    assert!((f[6] - 1.0 / 3.0).abs() < 0.05, "d2 ~ 1/3, got {}", f[6]);
    assert!(
        f[3].abs() < 0.05 && f[5].abs() < 0.05,
        "angles ~ 0: {:?}",
        &f[3..6]
    );
}

#[test]
fn empty_ink_no_features() {
    let (feats, _) = extract(&Ink::default(), None, &FeatureConfig::default());
    assert!(feats.is_empty());
}

#[test]
fn gap_curve_has_pen_down_zero() {
    let ink = Ink {
        strokes: vec![
            InkStroke {
                points: vec![
                    Point {
                        x: 0.0,
                        y: 0.0,
                        t: 0.0,
                    },
                    Point {
                        x: 1.0,
                        y: 0.0,
                        t: 10.0,
                    },
                ],
            },
            InkStroke {
                points: vec![
                    Point {
                        x: 5.0,
                        y: 5.0,
                        t: 30.0,
                    },
                    Point {
                        x: 6.0,
                        y: 5.0,
                        t: 40.0,
                    },
                ],
            },
        ],
    };
    let (feats, _) = extract(&ink, None, &FeatureConfig::default());
    assert!(
        feats.iter().any(|f| f[0] == 0.0),
        "a pen-up bridge row is emitted"
    );
    assert!(feats.iter().any(|f| f[0] == 1.0), "pen-down rows exist");
}
