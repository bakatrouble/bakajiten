use bakajiten_qtbridge::window_track::{Vis, WindowTrack};

#[test]
fn maximize_discards_the_resize_that_precedes_it() {
    let mut t = WindowTrack::new(1100, 750, false);
    t.resized(1920, 1080, Vis::Windowed);
    t.visibility(Vis::Maximized);
    t.commit();
    assert_eq!((t.width, t.height, t.maximized), (1100, 750, true));
}

#[test]
fn unmaximize_returns_the_remembered_size() {
    let mut t = WindowTrack::new(1100, 750, true);
    assert_eq!(t.visibility(Vis::Windowed), Some((1100, 750)));
    assert!(!t.maximized);
}

#[test]
fn manual_resize_is_kept_on_commit() {
    let mut t = WindowTrack::new(1100, 750, false);
    t.resized(900, 600, Vis::Windowed);
    t.resized(1000, 640, Vis::Windowed);
    t.commit();
    assert_eq!((t.width, t.height), (1000, 640));
    assert_eq!(t.visibility(Vis::Windowed), None);
}
