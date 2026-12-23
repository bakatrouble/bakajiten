use bakajiten_qtbridge::ui_state::change;

#[test]
fn change_reports_only_real_transitions() {
    let mut open = false;
    assert!(change(&mut open, true, "t"));
    assert!(open);
    assert!(!change(&mut open, true, "t"));
    assert!(change(&mut open, false, "t"));
    assert!(!open);
    assert!(!change(&mut open, false, "t"));
}
