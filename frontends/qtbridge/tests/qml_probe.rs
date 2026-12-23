//! Offscreen QML probe test (bakavid `components` pattern): one
//! `QApp` run loads `ProbeMain.qml` (test-only wrapper: real
//! `Main.qml` + `ProbeDriver`) with a recorder handed in
//! as the `probe` initial object; a phase timer in `Main.qml`
//! drives the live scene with QtTest synthesis (item-local
//! mouse/key events, no OS cursor, no Xvfb) and records
//! observations back. Run it plainly — the test sets
//! `QT_QPA_PLATFORM=offscreen` itself before creating the app:
//!
//! ```sh
//! cargo test -p bakajiten-qtbridge --test qml_probe
//! ```
//!
//! Skips when the packed data dir is absent (like the shape
//! tests). Painting/pixel checks stay in the Xvfb boot smoke.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use qtbridge::QApp;
use qtbridge::qobject;

/// Recorder handed to the QML probe timer in `Main.qml`.
#[derive(Default)]
pub struct Probe {
    last_phase: i32,
    notes: HashMap<String, String>,
}

#[qobject(NoQmlElement)]
impl Probe {
    qproperty!("last_phase", Member = last_phase, Notify = changed);

    #[qsignal]
    fn changed(&mut self);

    /// Record the current probe phase (first on every tick, so
    /// the count survives a later throwing expression).
    #[qslot]
    fn mark_phase(&mut self, phase: i32) {
        self.last_phase = phase;
    }

    /// Record one named observation from the probe script.
    #[qslot]
    fn note(&mut self, key: String, value: String) {
        self.notes.insert(key, value);
    }
}

#[test]
fn offscreen_probe_drives_main_window() {
    let manifest = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let repo_data = manifest.join("../../data");
    if !repo_data.join("jmdict.bin").is_file() {
        eprintln!("skipped: no packed data");
        return;
    }
    // Isolated data dir: symlinked artifacts (startup gate stays
    // satisfied, incl. the handwriting pack) + scratch settings.
    let scratch = std::env::temp_dir().join(format!("bj-probe-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scratch);
    std::fs::create_dir_all(&scratch).expect("probe scratch dir");
    for name in ["jmdict.bin", "jmnedict.bin", "kanji.bin", "kokugo.bin"] {
        let link = scratch.join(name);
        #[cfg(unix)]
        std::os::unix::fs::symlink(repo_data.join(name), &link).expect("symlink artifact");
        #[cfg(not(unix))]
        std::fs::copy(repo_data.join(name), &link).expect("copy artifact");
    }
    #[cfg(unix)]
    {
        let _ = std::os::unix::fs::symlink(repo_data.join("mlkit-ink"), scratch.join("mlkit-ink"));
    }
    // SAFETY: single-threaded test body (one #[test] in this
    // binary); env is set before the first QGuiApplication.
    unsafe {
        std::env::set_var("QT_QPA_PLATFORM", "offscreen");
        std::env::set_var("BAKAJITEN_DATA_DIR", &scratch);
        std::env::set_var("BAKAJITEN_SETTINGS", scratch.join("settings.yaml"));
    }

    let recorded = Rc::new(RefCell::new(Probe::default()));
    let mut app = QApp::new();
    bakajiten_qtbridge::prepare_app(&mut app);
    app.set_initial_object("probe", recorded.clone());
    app.load_qml_from_file("qrc:/qt/qml/bakajiten/qml/ProbeMain.qml");
    let code = app.run();
    let _ = std::fs::remove_dir_all(&scratch);

    assert_eq!(code, 0, "the Qt event loop must exit cleanly");
    let recorded = recorded.borrow();
    assert!(
        recorded.last_phase >= 21,
        "probe must run to completion (last_phase={})",
        recorded.last_phase
    );
    assert!(
        !recorded.notes.contains_key("error"),
        "probe script error: {:?}",
        recorded.notes.get("error")
    );
    check_notes(&recorded.notes);
}

/// Assertions on the observations recorded by the probe script.
fn check_notes(notes: &HashMap<String, String>) {
    let rows: i32 = notes
        .get("rows")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    assert!(
        rows > 0,
        "search must produce rows, notes: {:?}",
        notes
    );
    assert_eq!(notes.get("heading").map(String::as_str), Some("手当て"));
    assert_eq!(notes.get("hasArticle").map(String::as_str), Some("true"));
    let selection = notes.get("selection").map(String::as_str).unwrap_or("");
    assert!(
        selection.contains("当て"),
        "drag selection must span the heading tail, got {selection:?}"
    );
    assert_eq!(
        notes.get("hoverChar").map(String::as_str),
        Some("手"),
        "hover over the heading kanji must resolve it, notes: {notes:?}"
    );
    assert_eq!(
        notes.get("hoverVisible").map(String::as_str),
        Some("true"),
        "kanji hover card anchor must show, notes: {notes:?}"
    );
    assert_eq!(
        notes.get("hoverOpened").map(String::as_str),
        Some("true"),
        "shadcn HoverCard popup must open, notes: {notes:?}"
    );
    assert_eq!(
        notes.get("dialogVisible").map(String::as_str),
        Some("true"),
        "double-click on the heading kanji must open the dialog"
    );
    assert_eq!(notes.get("dialogChar").map(String::as_str), Some("手"));
    assert!(
        notes.get("partOfFirst").map(|s| !s.is_empty()).unwrap_or(false),
        "part-of strip first cell must render text, notes: {notes:?}"
    );
    assert_eq!(
        notes.get("recogVisible").map(String::as_str),
        Some("true"),
        "recognizer panel must open from the pen button, notes: {notes:?}"
    );
    assert_eq!(
        notes.get("hoverRow").map(String::as_str),
        Some("9"),
        "hovering a cell must set the hover row, notes: {notes:?}"
    );
    assert_eq!(
        notes.get("tableY2").map(String::as_str),
        notes.get("tableY0").map(String::as_str),
        "wheel over the recognizer panel must not scroll the main table, notes: {notes:?}"
    );
    check_extra_notes(notes);
}

/// Dialog modality/type/header assertions (split out for
/// clippy cognitive-complexity).
fn check_extra_notes(notes: &HashMap<String, String>) {
    assert_eq!(
        notes.get("tableY1").map(String::as_str),
        notes.get("tableY0").map(String::as_str),
        "wheel over the article pane must not scroll the covered table, notes: {notes:?}"
    );
    let menu_w: i32 = notes
        .get("menuImplicitW")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let menu_h: i32 = notes
        .get("menuImplicitH")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    assert!(
        menu_w > 100 && menu_h > 50,
        "File menu must have a real size, got {menu_w}x{menu_h}, notes: {notes:?}"
    );
    assert_eq!(
        notes.get("menuOpened").map(String::as_str),
        Some("true"),
        "File menu must open with nonzero size, notes: {notes:?}"
    );
    assert_eq!(
        notes.get("dictVisible").map(String::as_str),
        Some("true"),
        "dictionaries dialog must open"
    );
    check_dict_close(notes);
    // Popup has no minimum-size API (Qt 6.12): the dialogs clamp
    // width back to their content floor after a manual resize
    // breaks the width binding. Force-collapse both and check.
    for (clamp, floor) in [("dictMinClamp", "dictMinFloor"), ("settingsMinClamp", "settingsMinFloor")] {
        assert_eq!(
            notes.get(clamp),
            notes.get(floor),
            "{clamp} must clamp back to {floor}, notes: {notes:?}"
        );
        let floor_w: i32 = notes
            .get(floor)
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        assert!(floor_w >= 300, "{floor} must be a real floor, got {floor_w}");
    }
    for key in ["dictWindow", "settingsWindow", "aboutWindow", "kanjiWindow"] {
        assert_eq!(
            notes.get(key).map(String::as_str),
            Some("1"),
            "{key} must be a top-level window popup (Popup.Window=1), notes: {notes:?}"
        );
    }
    assert_eq!(
        notes.get("overlayBlur").map(String::as_str),
        Some("0"),
        "modal backdrop blur must stay off (unvendored shaders), notes: {notes:?}"
    );
    for key in [
        "dictHeader",
        "settingsHeader",
        "aboutHeader",
        "aboutQtHeader",
        "kanjiHeader",
    ] {
        assert_eq!(
            notes.get(key).map(String::as_str),
            Some("false"),
            "{key} must be false (no duplicated in-dialog header), notes: {notes:?}"
        );
    }
    for key in ["dictModal", "settingsModal", "aboutModal"] {
        assert_eq!(
            notes.get(key).map(String::as_str),
            Some("true"),
            "{key} must be modal, notes: {notes:?}"
        );
    }
}

/// Reopen applies the width floor immediately (not only on a
/// resize attempt), and Close really closes (no reopen loop).
fn check_dict_close(notes: &HashMap<String, String>) {
    let reopen_w: i32 = notes
        .get("dictWidthAfterOpen")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let reopen_floor: i32 = notes
        .get("dictReopenFloor")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    assert!(
        reopen_w >= reopen_floor - 1 && reopen_floor >= 300,
        "reopen width {reopen_w} must meet floor {reopen_floor}, notes: {notes:?}"
    );
    assert_eq!(
        notes.get("dictClosedAfterClick").map(String::as_str),
        Some("false"),
        "Close button must hide the dialog, notes: {notes:?}"
    );
    assert_eq!(
        notes.get("dictStillClosed").map(String::as_str),
        Some("false"),
        "dialog must stay closed (no reopen loop), notes: {notes:?}"
    );
}
