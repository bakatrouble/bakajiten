//! In-place update of a single-binary application: pick the release asset
//! built for this platform, download and verify it, replace the running
//! executable and start the new one.
//!
//! The asset is the bare executable, named
//! `bakajiten-iced-<os>-<arch>[.exe]` (`std::env::consts` names).

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

/// A release asset to install.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asset {
    pub name: String,
    pub url: String,
    pub size: u64,
    /// Lowercase hex SHA-256 when the release publishes a digest.
    pub sha256: Option<String>,
}

/// The asset name for a platform.
pub fn asset_name(os: &str, arch: &str, exe_suffix: &str) -> String {
    format!("bakajiten-iced-{os}-{arch}{exe_suffix}")
}

/// The asset name for the platform this build runs on.
pub fn current_asset_name() -> String {
    use std::env::consts::{ARCH, EXE_SUFFIX, OS};
    asset_name(OS, ARCH, EXE_SUFFIX)
}

/// The asset called `name` of a GitHub-style release.
pub fn find_asset(release: &serde_json::Value, name: &str) -> Option<Asset> {
    release.get("assets")?.as_array()?.iter().find_map(|asset| {
        let text = |key: &str| asset.get(key).and_then(|v| v.as_str());
        (text("name")? == name).then(|| Asset {
            name: name.to_string(),
            url: text("browser_download_url").unwrap_or_default().to_string(),
            size: asset.get("size").and_then(|v| v.as_u64()).unwrap_or(0),
            sha256: text("digest")
                .and_then(|d| d.strip_prefix("sha256:"))
                .filter(|h| h.len() == 64)
                .map(str::to_ascii_lowercase),
        })
        .filter(|a| !a.url.is_empty())
    })
}

/// Download `asset` into `dir` and verify its size and digest. Returns the
/// path of the verified file.
pub fn download(asset: &Asset, dir: &Path, progress: impl FnMut(u64, u64)) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("Cannot create {}: {e}", dir.display()))?;
    let dest = dir.join(&asset.name);
    let never = AtomicBool::new(false);
    let result = fetch(asset, &dest, &never, progress);
    if result.is_err() {
        let _ = std::fs::remove_file(&dest);
    }
    result.map(|()| dest)
}

fn fetch(asset: &Asset, dest: &Path, cancel: &AtomicBool, progress: impl FnMut(u64, u64)) -> Result<(), String> {
    let got = crate::net::fetch_to_file(&asset.url, dest, &[("User-Agent", "bakajiten-update")], asset.size, cancel, progress)?;
    if asset.size > 0 && got != asset.size {
        return Err(format!("incomplete download (got {got} of {} bytes)", asset.size));
    }
    if let Some(expected) = &asset.sha256 {
        let actual = crate::checksum::sha256_file(dest)?;
        if &actual != expected {
            return Err(String::from("checksum mismatch"));
        }
    }
    Ok(())
}

/// Replace the running executable with `new` (made executable first).
/// Returns the path to start again: taken before the replacement, as the
/// path of a replaced executable can read `(deleted)` afterwards.
pub fn install(new: &Path) -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(new, std::fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    }
    self_replace::self_replace(new).map_err(|e| format!("Cannot replace {}: {e}", exe.display()))?;
    let _ = std::fs::remove_file(new);
    Ok(exe)
}

/// Start `exe` again with the arguments of this process. The caller exits.
pub fn restart(exe: &Path) -> Result<(), String> {
    std::process::Command::new(exe)
        .args(std::env::args_os().skip(1))
        .spawn()
        .map(drop)
        .map_err(|e| format!("Cannot start {}: {e}", exe.display()))
}
