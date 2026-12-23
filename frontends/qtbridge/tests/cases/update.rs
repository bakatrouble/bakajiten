use bakajiten_qtbridge::update_backend::{is_newer, matched_asset, release_version, select_release};
use serde_json::json;

#[test]
fn is_newer_compares_numeric_segments() {
    assert!(is_newer("0.3.4", "qt-v0.3.5"));
    assert!(is_newer("0.3.4", "v1"));
    assert!(is_newer("0.3.4", "0.4"));
    assert!(!is_newer("0.3.4", "qt-v0.3.4"));
    assert!(!is_newer("0.3.4", "v0.3.3"));
    assert!(is_newer("0.3.4", "V0.10.0"));
}

#[test]
fn is_newer_rejects_unparseable() {
    assert!(!is_newer("0.3.4", "qt-v0.4.0-beta"));
    assert!(!is_newer("0.3.4", "android-v9.9.9"));
    assert!(!is_newer("0.3.4", "qt-v"));
    assert!(!is_newer("dev", "qt-v9.9.9"));
    assert!(!is_newer("", "qt-v9.9.9"));
}

#[test]
fn release_version_requires_stable_qt_tag() {
    assert_eq!(release_version("qt-v1.2.3"), Some("1.2.3"));
    assert_eq!(release_version("qt-v1.2"), Some("1.2"));
    assert_eq!(release_version("v1.2.3"), None);
    assert_eq!(release_version("qt-v1.2.x"), None);
}

#[test]
fn select_release_picks_highest_stable_qt() {
    let releases = vec![
        json!({"tag_name": "qt-v0.3.5", "draft": false, "prerelease": false}),
        json!({"tag_name": "qt-v0.4.0", "draft": true, "prerelease": false}),
        json!({"tag_name": "qt-v0.5.0", "draft": false, "prerelease": true}),
        json!({"tag_name": "android-v9.9.9", "draft": false, "prerelease": false}),
        json!({"tag_name": "qt-v0.3.9", "draft": false, "prerelease": false}),
        json!({"tag_name": "qt-v0.3.4", "draft": false, "prerelease": false}),
    ];
    let best = select_release(&releases).expect("a stable qt release");
    assert_eq!(best["tag_name"], "qt-v0.3.9");
    assert!(select_release(&[]).is_none());
    assert!(select_release(&[json!({"tag_name": "android-v1"})]).is_none());
}

#[test]
fn matched_asset_suffixes_by_kind() {
    let names = vec![
        "bakajiten-linux-x86_64.AppImage".to_string(),
        "bakajiten-windows-x86_64.zip".to_string(),
        "bakajiten-win-x86_64.zip".to_string(),
        "bakajiten-linux-x86_64.tar.gz".to_string(),
        "bakajiten-macos-aarch64.zip".to_string(),
        "bakajiten-macos-x86_64.zip".to_string(),
    ];
    assert_eq!(
        matched_asset(&names, "appimage").as_deref(),
        Some("bakajiten-linux-x86_64.AppImage")
    );
    assert_eq!(
        matched_asset(&names, "linux-static").as_deref(),
        Some("bakajiten-linux-x86_64.tar.gz")
    );
    assert_eq!(
        matched_asset(&names, "macos-arm64").as_deref(),
        Some("bakajiten-macos-aarch64.zip")
    );
    assert_eq!(
        matched_asset(&names, "macos-x64").as_deref(),
        Some("bakajiten-macos-x86_64.zip")
    );
    assert_eq!(
        matched_asset(&names, "win64").as_deref(),
        Some("bakajiten-win-x86_64.zip")
    );
    assert_eq!(
        matched_asset(&["setup.EXE".to_string()], "win64").as_deref(),
        Some("setup.EXE")
    );
    assert_eq!(matched_asset(&names, ""), None);
    assert_eq!(matched_asset(&names, "bogus"), None);
}
