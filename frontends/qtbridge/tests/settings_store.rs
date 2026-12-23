//! Settings + store persistence (both frontends share the files).

#![expect(clippy::unwrap_used, reason = "tests lock and write known temp files")]

use bakajiten_qtbridge::settings::{Icons, Memorized, Reading, Settings};
use bakajiten_qtbridge::store::{OPTIONAL_FILES, REQUIRED_FILES, data_dir, display_name};
use std::sync::Mutex;

static ENV_LOCK: Mutex<()> = Mutex::new(());

fn with_data_dir(dir: &std::path::Path, f: impl FnOnce()) {
    let _guard = ENV_LOCK.lock().unwrap();
    let key = "BAKAJITEN_DATA_DIR";
    let saved = std::env::var(key).ok();
    // SAFETY: callers hold ENV_LOCK / run single-threaded tests.
    unsafe { std::env::set_var(key, dir) };
    f();
    match saved {
        Some(v) => unsafe { std::env::set_var(key, v) },
        None => unsafe { std::env::remove_var(key) },
    }
}

#[test]
fn scale_snaps_to_25_steps() {
    assert_eq!(Settings::snap_scale(100), 100);
    assert_eq!(Settings::snap_scale(101), 100);
    assert_eq!(Settings::snap_scale(113), 125);
    assert_eq!(Settings::snap_scale(200), 200);
    assert_eq!(Settings::snap_scale(201), 200);
    assert_eq!(Settings::snap_scale(0), 75);
}

#[test]
fn settings_defaults_match_widgets() {
    let s = Settings::default();
    assert_eq!(s.scale, 100);
    assert_eq!(s.icons, Icons::Auto);
    assert_eq!(s.reading, Reading::Kana);
    assert!(s.check_updates);
}

#[test]
fn settings_roundtrip_with_temp_dir() {
    let dir = std::env::temp_dir().join(format!("bj-e2e-set-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    with_data_dir(&dir, || {
        let mut s = Settings::load();
        assert_eq!(s.scale, 100, "missing file gives defaults");
        s.scale = 175;
        s.style = "Fusion".into();
        s.icons = Icons::Dark;
        s.reading = Reading::Kunrei;
        s.check_updates = false;
        s.latin_font = "Inter Tight".into();
        s.save();
        let back = Settings::load();
        assert_eq!(back.scale, 175);
        assert_eq!(back.style, "Fusion");
        assert_eq!(back.icons, Icons::Dark);
        assert_eq!(back.reading, Reading::Kunrei);
        assert!(!back.check_updates);
        assert_eq!(back.latin_font, "Inter Tight");
    });
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn memorized_roundtrip_columns_and_panel() {
    let dir = std::env::temp_dir().join(format!("bj-e2e-mem-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    with_data_dir(&dir, || {
        let mut m = Memorized::load();
        assert_eq!((m.col0, m.col1), (140, 140));
        m.col0 = 220;
        m.col1 = 180;
        m.save();
        let back = Memorized::load();
        assert_eq!((back.col0, back.col1), (220, 180));
        Memorized::save_panel_size(386, 370);
        let sized = Memorized::load();
        assert_eq!((sized.panel_w, sized.panel_h), (386, 370));
    });
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn store_lists_and_labels() {
    assert_eq!(REQUIRED_FILES, ["jmdict.bin", "kanji.bin"]);
    assert_eq!(OPTIONAL_FILES, ["jmnedict.bin", "kokugo.bin"]);
    for f in REQUIRED_FILES.iter().chain(OPTIONAL_FILES.iter()) {
        assert_ne!(display_name(f), "Unknown");
    }
    let _ = data_dir();
}

#[test]
fn window_state_roundtrip() {
    let dir = std::env::temp_dir().join(format!("bj-e2e-win-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    with_data_dir(&dir, || {
        let m = Memorized::load();
        assert_eq!((m.win_w, m.win_h, m.win_max), (1100, 750, false));
        Memorized::save_window(900, 640, true);
        let back = Memorized::load();
        assert_eq!((back.win_w, back.win_h, back.win_max), (900, 640, true));
        assert_eq!(back.col0, m.col0, "other fields survive");
    });
    std::fs::remove_dir_all(&dir).ok();
}
