#[test]
fn panic_hook_writes_breadcrumbs() {
    let dir = std::env::temp_dir().join("opencode").join("probe-test");
    let _ = std::fs::remove_dir_all(&dir);
    bakajiten_iced::platform::probe::install_at(dir.join("crash.log"));
    bakajiten_iced::platform::probe::note("marker-event");
    let _ = std::panic::catch_unwind(|| panic!("boom"));
    let log = std::fs::read_to_string(dir.join("crash.log")).expect("crash.log");
    assert!(log.contains("boom") && log.contains("marker-event") && log.contains("backtrace"));
}
