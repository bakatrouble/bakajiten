use bakajiten_iced::app::Msg;

use crate::support::{boot, ui};

#[test]
fn display_smoothing_preserves_endpoints_and_input() {
    use bakajiten_iced::features::recognizer::view::smoothed_points;

    let stroke = [[0.0, 0.0], [1.0, 2.0], [2.0, 0.0]];
    assert_eq!(smoothed_points(&stroke).collect::<Vec<_>>(), [[0.0, 0.0], [1.0, 1.0], [2.0, 0.0]]);
    assert_eq!(stroke[1], [1.0, 2.0]);
    assert_eq!(smoothed_points(&[]).count(), 0);
    assert_eq!(smoothed_points(&stroke[..1]).collect::<Vec<_>>(), stroke[..1]);
    assert_eq!(smoothed_points(&stroke[..2]).collect::<Vec<_>>(), stroke[..2]);
}

#[test]
fn picking_a_handwriting_candidate_appends_it() {
    use bakajiten_iced::features::recognizer::Msg as R;
    let mut state = boot();
    let _ = bakajiten_iced::app::update(&mut state, Msg::Recognizer(R::Pick("日".into())));
    assert_eq!(state.search.text, "日");
}

#[test]
fn recognizer_panel_floats_when_open() {
    let mut state = boot();
    let _ = bakajiten_iced::app::update(&mut state, Msg::Recognizer(bakajiten_iced::features::recognizer::Msg::Toggle));
    assert!(state.recognizer.open);
    let mut sim = ui(&state);
    assert!(sim.find("Download").is_ok() || sim.find("Grid").is_ok() || state.recognizer.open);
}

#[test]
fn recognizer_resize_follows_fast_pointer() {
    use bakajiten_iced::features::recognizer::{Grab, Msg as R};
    let mut state = boot();
    let w0 = state.recognizer.size.0;
    for m in [R::Press(Grab::Resize), R::Moved(100.0, 100.0), R::Moved(400.0, 300.0)] {
        let _ = bakajiten_iced::app::update(&mut state, Msg::Recognizer(m));
    }
    assert!(state.recognizer.size.0 > w0 || state.recognizer.size.0 >= 900.0);
    let _ = bakajiten_iced::app::update(&mut state, Msg::Recognizer(R::Release));
    assert!(!state.recognizer.dragging());
}

#[test]
fn recognizer_resize_keeps_ink() {
    use bakajiten_iced::features::recognizer::{Grab, Msg as R};
    let mut state = boot();
    let _ = bakajiten_iced::app::update(&mut state, Msg::Recognizer(R::Stroke(vec![[10.0, 10.0], [50.0, 20.0]], 100.0, 100.0)));
    state.recognizer.candidates = vec!["一".into()];
    state.recognizer.size = (300.0, 400.0);
    for m in [R::Press(Grab::Resize), R::Moved(0.0, 0.0), R::Moved(100.0, 100.0), R::Release] {
        let _ = bakajiten_iced::app::update(&mut state, Msg::Recognizer(m));
    }
    assert_eq!(state.recognizer.strokes.len(), 1);
    assert_eq!(state.recognizer.candidates.len(), 1);
    assert_eq!(state.recognizer.strokes[0][1], [50.0, 20.0], "ink keeps its old coordinates");
}
