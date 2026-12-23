use bakajiten_qtbridge::live_search::LiveSearch;

#[test]
fn only_the_latest_edit_fires() {
    let mut s = LiveSearch::default();
    let a = s.edit("a", 1);
    let b = s.edit("ab", 2);
    assert_eq!(s.due(a, false), None);
    assert_eq!(s.due(b, false), Some("ab"));
}

#[test]
fn pending_mora_defers_and_set_cancels() {
    let mut s = LiveSearch::default();
    let g = s.edit("k", 1);
    assert_eq!(s.due(g, true), None);
    s.set("");
    assert_eq!(s.due(g, false), None);
    assert_eq!(s.raw, "");
}
