//! Dictionary artifact download: `.bin.gz` stream, manifest
//! verification, atomic unpack. Qt-free; both frontends call it.

use crate::store::{data_dir, data_file};

pub const RELEASE_BASE: &str =
    "https://github.com/bakatrouble/bakajiten-data/releases/latest/download";

/// Recognizer model-pack root (`<data>/mlkit-ink`).
pub fn model_root() -> std::path::PathBuf {
    data_dir().join("mlkit-ink")
}

/// Where the artifacts and `manifest.json` are served from:
/// `BAKAJITEN_DATA_URL` (for testing against a local server, see the
/// `update_server` example) or the release download base.
pub fn release_base() -> String {
    std::env::var("BAKAJITEN_DATA_URL")
        .ok()
        .map(|url| url.trim_end_matches('/').to_string())
        .filter(|url| !url.is_empty())
        .unwrap_or_else(|| RELEASE_BASE.to_string())
}

/// Remote manifest url.
pub fn manifest_url() -> String {
    format!("{}/manifest.json", release_base())
}

/// Local path of one artifact.
pub fn local_path(file: &str) -> std::path::PathBuf {
    data_file(file)
}

/// Hard ceiling on one unpacked artifact (guards against
/// decompression bombs; the largest real pack is far below).
const MAX_UNPACKED: u64 = 4 * 1024 * 1024 * 1024;

/// What the manifest promises about a `.gz` transport file.
#[derive(Default, Clone)]
pub struct Expected {
    pub gz_size: u64,
    pub sha256: Option<String>,
}

/// Fetch one artifact: stream the `.bin.gz` to disk, verify the
/// manifest size / SHA-256 when known, then stream-gunzip into
/// a `.part` file and rename (atomic). Runs on a worker thread;
/// errors come back as the status strings the UI shows.
pub fn fetch_and_save(
    file: &str,
    dest: &std::path::Path,
    expect: &Expected,
) -> Result<(), String> {
    fetch_and_save_with(file, dest, expect, |_, _| {})
}

/// [`fetch_and_save`] reporting `(received, total)` bytes of the download.
pub fn fetch_and_save_with(
    file: &str,
    dest: &std::path::Path,
    expect: &Expected,
    progress: impl FnMut(u64, u64),
) -> Result<(), String> {
    let fail = |e: String| format!("Download failed for {file}: {e}");
    if let Some(parent) = dest.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let gz_part = dest.with_extension("gz.part");
    let part = dest.with_extension("part");
    let result = download_unpack(file, &gz_part, &part, expect, progress).map_err(fail);
    let _ = std::fs::remove_file(&gz_part);
    if let Err(e) = result {
        let _ = std::fs::remove_file(&part);
        return Err(e);
    }
    std::fs::rename(&part, dest).map_err(|_| format!("Could not save {file}."))
}

fn download_unpack(
    file: &str,
    gz_part: &std::path::Path,
    part: &std::path::Path,
    expect: &Expected,
    progress: impl FnMut(u64, u64),
) -> Result<(), String> {
    let url = format!("{}/{file}.gz", release_base());
    let never = std::sync::atomic::AtomicBool::new(false);
    let got = crate::net::fetch_to_file(&url, gz_part, &[], expect.gz_size, &never, progress)?;
    if expect.gz_size > 0 && got != expect.gz_size {
        return Err(format!("incomplete (got {got} of {} bytes)", expect.gz_size));
    }
    let input = std::fs::File::open(gz_part).map_err(|e| e.to_string())?;
    let decoder = flate2::read::GzDecoder::new(std::io::BufReader::new(input));
    let mut limited = std::io::Read::take(decoder, MAX_UNPACKED + 1);
    let mut out = std::fs::File::create(part).map_err(|e| e.to_string())?;
    let written = std::io::copy(&mut limited, &mut out).map_err(|_| String::from("bad gzip"))?;
    if written > MAX_UNPACKED {
        return Err(String::from("unpacked size over limit"));
    }
    drop(out);
    // The manifest digest is of the unpacked artifact, not the .gz.
    if let Some(sha) = &expect.sha256 {
        crate::checksum::verify(part, sha)?;
    }
    Ok(())
}

