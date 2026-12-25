use appcore::self_update::{Asset, asset_name, find_asset};
use serde_json::json;

#[test]
fn names_follow_the_platform() {
    assert_eq!(asset_name("linux", "x86_64", ""), "bakajiten-iced-linux-x86_64");
    assert_eq!(asset_name("windows", "x86_64", ".exe"), "bakajiten-iced-windows-x86_64.exe");
}

#[test]
fn the_asset_is_found_by_name_with_its_digest() {
    let digest = "A".repeat(64);
    let release = json!({"assets": [
        {"name": "other", "browser_download_url": "http://x/other"},
        {"name": "bakajiten-iced-linux-x86_64", "browser_download_url": "http://x/app", "size": 7, "digest": format!("sha256:{digest}")},
    ]});
    let want = Asset { name: "bakajiten-iced-linux-x86_64".into(), url: "http://x/app".into(), size: 7, sha256: Some("a".repeat(64)) };
    assert_eq!(find_asset(&release, "bakajiten-iced-linux-x86_64"), Some(want));
    assert_eq!(find_asset(&release, "missing"), None);
    assert_eq!(find_asset(&json!({}), "other"), None);
}
