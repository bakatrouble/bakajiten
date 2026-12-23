use recognizer::ink::*;

#[test]
fn relative_timestamps() {
    let ink = Ink::from_raw(vec![vec![(0.0, 0.0, Some(100)), (1.0, 1.0, Some(150))]]);
    assert_eq!(ink.strokes[0].points[0].t, 0.0);
    assert_eq!(ink.strokes[0].points[1].t, 50.0);
}

#[test]
fn synthetic_timestamps() {
    let ink = Ink::from_raw(vec![vec![(0.0, 0.0, None), (1.0, 1.0, None)]]);
    assert_eq!(ink.strokes[0].points[0].t, 0.0);
    assert_eq!(ink.strokes[0].points[1].t, 20.0);
}
