//! E2E boot test (headless app launch under Xvfb).
//!
//! Gated behind `BAKAJITEN_E2E=1` so plain `cargo test` stays fast.
//! The shell script owns the X11 contract
//! (`env -u WAYLAND_DISPLAY DISPLAY=:99 QT_QPA_PLATFORM=xcb`);
//! this test just invokes it and asserts success.

#[test]
fn e2e_boot_smoke() {
    if std::env::var("BAKAJITEN_E2E").as_deref() != Ok("1") {
        eprintln!("skipped: set BAKAJITEN_E2E=1 to run headless boot");
        return;
    }
    let script = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/e2e_smoke.sh");
    assert!(script.is_file(), "e2e script exists");
    let out = std::process::Command::new("bash")
        .arg(&script)
        .env("SHOT", "/tmp/opencode/e2e-cargo.png")
        .env("LOG", "/tmp/opencode/e2e-cargo.log")
        .output()
        .expect("run e2e script");
    let stdout = String::from_utf8_lossy(&out.stdout);
    eprintln!("{stdout}");
    assert!(out.status.success(), "e2e_smoke.sh passes");
}
