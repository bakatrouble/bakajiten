//! Release-list selection logic (port of the C++
//! `UpdateChecker` statics): version parsing, highest stable
//! `qt-v*` selection, asset matching, and paginated fetching.

use crate::net::fetch_bytes_headers;

pub const RELEASES_URL: &str = "https://api.github.com/repos/bakatrouble/bakajiten/releases";
const PAGE_SIZE: usize = 100;

/// The release list endpoint: `BAKAJITEN_RELEASES_URL` (for testing
/// against a local server, see the `update_server` example) or GitHub.
pub fn releases_url() -> String {
    std::env::var("BAKAJITEN_RELEASES_URL")
        .ok()
        .filter(|url| !url.is_empty())
        .unwrap_or_else(|| RELEASES_URL.to_string())
}

fn parse_version(s: &str) -> Option<Vec<u64>> {
    if s.is_empty() {
        return None;
    }
    s.split('.')
        .map(|seg| {
            if seg.is_empty() || !seg.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            seg.parse::<u64>().ok()
        })
        .collect()
}

/// `desktop-vX.Y.Z` tag (or the legacy `qt-v`) -> version string (stable
/// numeric only).
pub fn release_version(tag: &str) -> Option<&str> {
    let version = tag.strip_prefix("desktop-v").or_else(|| tag.strip_prefix("qt-v"))?;
    parse_version(version).map(|_| version)
}

/// Tag newer than `current` (`qt-v` or `v` prefix tolerated;
/// unparseable either side reads as not-newer).
pub fn is_newer(current: &str, tag: &str) -> bool {
    let stripped = tag
        .strip_prefix("desktop-v")
        .or_else(|| tag.strip_prefix("qt-v"))
        .or_else(|| tag.strip_prefix('v'))
        .or_else(|| tag.strip_prefix('V'))
        .unwrap_or(tag);
    let (Some(have), Some(latest)) = (parse_version(current), parse_version(stripped)) else {
        return false;
    };
    let len = have.len().max(latest.len());
    for i in 0..len {
        let h = have.get(i).copied().unwrap_or(0);
        let l = latest.get(i).copied().unwrap_or(0);
        if l != h {
            return l > h;
        }
    }
    false
}

/// Whether `tag` is newer than the current best release (or
/// there is no best yet).
fn beats(best: Option<&serde_json::Value>, tag: &str) -> bool {
    let Some(best) = best else {
        return true;
    };
    let best_tag = best.get("tag_name").and_then(|v| v.as_str()).unwrap_or("");
    is_newer(release_version(best_tag).unwrap_or(""), tag)
}

/// Highest stable `qt-v*` release in a page (drafts and
/// prereleases skipped), or `None` when none match.
pub fn select_release(releases: &[serde_json::Value]) -> Option<serde_json::Value> {
    let mut best: Option<serde_json::Value> = None;
    for release in releases {
        let tag = release.get("tag_name").and_then(|v| v.as_str()).unwrap_or("");
        if release_version(tag).is_none()
            || release.get("draft").and_then(|v| v.as_bool()).unwrap_or(false)
            || release
                .get("prerelease")
                .and_then(|v| v.as_bool())
                .unwrap_or(false)
        {
            continue;
        }
        if beats(best.as_ref(), tag) {
            best = Some(release.clone());
        }
    }
    best
}

/// First asset name matching the artifact kind's distinctive
/// suffix (`appimage` -> `*.AppImage`, `win64` -> `*.exe`, …).
pub fn matched_asset(names: &[String], artifact: &str) -> Option<String> {
    let suffixes: &[&str] = match artifact {
        "appimage" => &[".appimage"],
        "win64" => &[".exe", "win-x86_64.zip"],
        "linux-static" => &[".tar.gz"],
        "macos-arm64" => &["macos-aarch64.zip"],
        "macos-x64" => &["macos-x86_64.zip"],
        _ => return None,
    };
    names
        .iter()
        .find(|name| {
            let lower = name.to_lowercase();
            suffixes.iter().any(|s| lower.ends_with(s))
        })
        .cloned()
}

/// Paginate the releases list; highest stable qt-v* wins.
pub fn fetch_best_release() -> Result<Option<serde_json::Value>, String> {
    let mut best: Option<serde_json::Value> = None;
    let mut page = 1u32;
    loop {
        let url = format!(
            "{}?per_page={}&page={page}",
            releases_url(),
            PAGE_SIZE
        );
        let bytes = fetch_bytes_headers(
            &url,
            &[
                ("User-Agent", "bakajiten-update-check"),
                ("Accept", "application/vnd.github+json"),
            ],
        )?;
        let doc: serde_json::Value =
            serde_json::from_slice(&bytes).map_err(|_| String::from("Could not read the release list"))?;
        let Some(releases) = doc.as_array() else {
            return Err(String::from("Could not read the release list"));
        };
        if let Some(candidate) = select_release(releases) {
            let tag = candidate.get("tag_name").and_then(|v| v.as_str()).unwrap_or("");
            if beats(best.as_ref(), tag) {
                best = Some(candidate);
            }
        }
        if releases.len() < PAGE_SIZE {
            break;
        }
        page += 1;
    }
    Ok(best)
}

/// A release newer than the running version.
#[derive(Clone, Debug)]
pub struct Found {
    pub version: String,
    pub notes: String,
    /// The build for this platform, when the release has one.
    pub asset: Option<crate::self_update::Asset>,
}

/// Latest release when it is newer than `current`; `Ok(None)` when
/// up to date. `Err` when the list cannot be read or has no release.
pub fn latest_newer(current: &str) -> Result<Option<Found>, String> {
    let release = fetch_best_release()?.ok_or("No release found")?;
    let tag = release.get("tag_name").and_then(|v| v.as_str()).unwrap_or("");
    if !is_newer(current, tag) {
        return Ok(None);
    }
    Ok(Some(Found {
        version: release_version(tag).unwrap_or("").to_string(),
        notes: release.get("body").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        asset: crate::self_update::find_asset(&release, &crate::self_update::current_asset_name()),
    }))
}
