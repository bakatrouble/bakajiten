use bakajiten_qtbridge::settings::*;
use bakajiten_qtbridge::store::data_dir;

fn with_data_dir(dir: &std::path::Path, f: impl FnOnce()) {
    // Shared with store.rs tests: env vars are process-global.
    let _guard = bakajiten_qtbridge::store::ENV_LOCK.lock().unwrap();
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
fn snap_steps() {
    assert_eq!(Settings::snap_scale(0), 75);
    assert_eq!(Settings::snap_scale(74), 75);
    assert_eq!(Settings::snap_scale(76), 75);
    assert_eq!(Settings::snap_scale(88), 100);
    assert_eq!(Settings::snap_scale(112), 100);
    assert_eq!(Settings::snap_scale(113), 125);
    assert_eq!(Settings::snap_scale(140), 150);
    assert_eq!(Settings::snap_scale(190), 200);
    assert_eq!(Settings::snap_scale(999), 200);
}

#[test]
fn icons_roundtrip() {
    assert_eq!(Icons::parse("light"), Icons::Light);
    assert_eq!(Icons::parse("DARK"), Icons::Dark);
    assert_eq!(Icons::parse("bogus"), Icons::Auto);
    assert_eq!(Icons::Light.render(), "light");
    assert_eq!(Icons::Auto.render(), "auto");
}

#[test]
fn reading_roundtrip() {
    assert_eq!(Reading::parse("hepburn"), Reading::Hepburn);
    assert_eq!(Reading::parse("KUNREI"), Reading::Kunrei);
    assert_eq!(Reading::parse("x"), Reading::Kana);
    assert_eq!(Reading::Hepburn.render(), "hepburn");
    assert_eq!(Reading::Kana.render(), "kana");
}

#[test]
fn theme_roundtrip() {
    assert_eq!(Theme::parse("light"), Theme::Light);
    assert_eq!(Theme::parse("DARK"), Theme::Dark);
    assert_eq!(Theme::parse("bogus"), Theme::System);
    assert_eq!(Theme::parse(""), Theme::System);
    assert_eq!(Theme::Light.render(), "light");
    assert_eq!(Theme::System.render(), "system");
}

#[test]
fn settings_save_load() {
    let dir = std::env::temp_dir().join(format!("bj-set-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    with_data_dir(&dir, || {
        let s = Settings {
            scale: 150,
            theme: Theme::Dark,
            reading: Reading::Hepburn,
            check_updates: false,
            ..Default::default()
        };
        s.save();
        let back = Settings::load();
        assert_eq!(back.scale, 150);
        assert_eq!(back.theme, Theme::Dark);
        assert_eq!(back.reading, Reading::Hepburn);
        assert!(!back.check_updates);
    });
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn memorized_clamp_and_persist() {
    let dir = std::env::temp_dir().join(format!("bj-mem-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    with_data_dir(&dir, || {
        Memorized::save_panel_size(50, 9999);
        let m = Memorized::load();
        assert_eq!(m.panel_w, 200);
        assert_eq!(m.panel_h, 1200);
        let _ = data_dir();
    });
    std::fs::remove_dir_all(&dir).ok();
}
