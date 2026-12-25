//! Handwriting model sourcing for the Qt Quick frontend.
//!
//! Google's Japanese pack set (names, dl.google.com URLs, sha1
//! checksums, sizes — catalog facts from the
//! `digital-ink-recognition` AAR's `assets/manifest.json`),
//! downloaded and converted into one runtime bundle:
//!
//! ```text
//! <root>/ja/recospec             the recognizer spec (protobuf, converts into the bundle)
//! <root>/ja/network.tflite       the script network (converts into the bundle)
//! <root>/ja/network.safetensors  the converted bundle (net + vocab metadata: what loads)
//! <root>/.zips/<pack>.zip        cached pack zips (sha1-verified)
//! ```
//!
//! The word-level language model pack is not fetched: the engine
//! decodes without it. Fixed role file names (not the zips'
//! member names) so a cache hit is a pure existence + size check.
//! Blocking: call [`ensure_pack`] on a worker thread. This
//! frontend owns its download — the shared `recognizer` crate
//! converts the packs and decodes the bundle.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use sha1::{Digest, Sha1};

mod catalog;

pub use catalog::{BUNDLE_LEN, BUNDLE_ROLE_FILE, HANDWRITING_TAG, JA_SPECS, PackSpec};
pub use catalog::{artifact_path, bundle_path, is_cached, specs_for, zip_path};

/// Bounded wait for one pack download: 15 MB on a slow link still
/// finishes, a blackholed network still surfaces as an error.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(600);

/// One active download, for progress UI.
#[derive(Debug, Clone)]
pub struct Progress {
    /// Pack name being fetched.
    pub file: &'static str,
    /// One-based position among this tag's packs, cache hits included.
    pub file_index: usize,
    pub file_count: usize,
    pub received: u64,
    /// Always known: the catalog zip size.
    pub total: u64,
}

/// Converted bundle for one language tag.
#[derive(Debug, Clone)]
pub struct PackPaths {
    pub bundle: PathBuf,
}

/// Failures fetching or unpacking model packs.
#[derive(Debug, thiserror::Error)]
pub enum SourceError {
    /// No packs for this tag — unknown languages never silently
    /// become Japanese.
    #[error("unknown handwriting language: {0}")]
    UnknownLanguage(String),
    /// Transport / timeout / protocol failure.
    #[error("download failed: {0}")]
    Http(String),
    /// Non-2xx status.
    #[error("HTTP {status}: {url}")]
    Status { url: String, status: u16 },
    /// Local filesystem failure.
    #[error("io error: {0}")]
    Io(String),
    /// Pack bytes do not match the catalog sha1.
    #[error("integrity check for {pack}: expected sha1 {expected}, got {actual}")]
    ShaMismatch {
        pack: &'static str,
        expected: &'static str,
        actual: String,
    },
    /// Zip layout not exactly one wanted member, or a short member.
    #[error("unpack failed for {pack}: {message}")]
    Unpack { pack: &'static str, message: String },
    /// TFLite + recospec would not convert.
    #[error("conversion failed: {0}")]
    Convert(String),
}

impl From<std::io::Error> for SourceError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e.to_string())
    }
}

fn http_error(url: &str, e: ureq::Error) -> SourceError {
    match e {
        ureq::Error::StatusCode(status) => SourceError::Status {
            url: String::from(url),
            status,
        },
        _ => SourceError::Http(e.to_string()),
    }
}

/// Download + unpack every pack for the tag, then convert once
/// into the runtime bundle. Skips artifacts that are already
/// cached at their catalog sizes and a bundle that is already
/// converted. Blocking: call it on a worker thread. Returns the
/// converted bundle path.
pub fn ensure_pack(
    tag: &str,
    root: &Path,
    mut on_progress: impl FnMut(Progress),
) -> Result<PackPaths, SourceError> {
    let specs = specs_for(tag).ok_or_else(|| SourceError::UnknownLanguage(String::from(tag)))?;
    let count = specs.len();
    let mut artifacts = Vec::with_capacity(count);
    for (i, spec) in specs.iter().enumerate() {
        let path = ensure_artifact(root, tag, spec, i + 1, count, &mut on_progress)?;
        artifacts.push(path);
    }
    ensure_converted(root, tag, &artifacts)?;
    Ok(PackPaths {
        bundle: bundle_path(root, tag),
    })
}

/// Converted bundle path without downloading: the install
/// contract apps read back after [`ensure_pack`].
pub fn pack_paths(tag: &str, root: &Path) -> Result<PackPaths, SourceError> {
    specs_for(tag).ok_or_else(|| SourceError::UnknownLanguage(String::from(tag)))?;
    Ok(PackPaths {
        bundle: bundle_path(root, tag),
    })
}

/// Convert installed sources into the bundle once (atomic rename);
/// drops the obsolete word-LM artifacts.
fn ensure_converted(root: &Path, tag: &str, artifacts: &[PathBuf]) -> Result<(), SourceError> {
    let dest = bundle_path(root, tag);
    if std::fs::metadata(&dest).map(|m| m.len()).ok() == Some(BUNDLE_LEN) {
        return Ok(());
    }
    let (recospec, tflite) = (&artifacts[0], &artifacts[1]);
    let recospec = std::fs::read(recospec)?;
    let tflite = std::fs::read(tflite)?;
    let bundle = recognizer::convert::convert_model(&tflite, &recospec)
        .map_err(|e| SourceError::Convert(e.to_string()))?;
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = dest.with_extension("part");
    std::fs::write(&tmp, &bundle.safetensors)?;
    std::fs::rename(&tmp, &dest)?;
    // The engine decodes without the word-level language model, so
    // existing obsolete copies go away.
    std::fs::remove_file(root.join(tag).join("lm.fst")).ok();
    std::fs::remove_file(root.join(".zips").join("ja_20190322_compact_fst_zip.zip")).ok();
    if std::fs::metadata(&dest).map(|m| m.len()).ok() != Some(BUNDLE_LEN) {
        return Err(SourceError::Convert(String::from(
            "converted bundle has wrong size",
        )));
    }
    Ok(())
}

pub fn ensure_artifact(
    root: &Path,
    tag: &str,
    spec: &PackSpec,
    file_index: usize,
    file_count: usize,
    on_progress: &mut impl FnMut(Progress),
) -> Result<PathBuf, SourceError> {
    let dest = artifact_path(root, tag, spec);
    if std::fs::metadata(&dest).map(|m| m.len()).ok() == Some(spec.artifact_size) {
        return Ok(dest);
    }
    let zipped = zip_path(root, spec);
    let have_zip = std::fs::metadata(&zipped).is_ok_and(|m| m.len() == spec.zip_size)
        && zip_sha1(&zipped)?.as_str() == spec.sha1_hex;
    if !have_zip {
        download_pack(spec, &zipped, file_index, file_count, on_progress)?;
    }
    unpack_member(spec, &zipped, &dest)?;
    Ok(dest)
}

fn download_pack(
    spec: &PackSpec,
    zipped: &Path,
    file_index: usize,
    file_count: usize,
    on_progress: &mut impl FnMut(Progress),
) -> Result<(), SourceError> {
    if let Some(parent) = zipped.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let agent = ureq::Agent::new_with_config(
        ureq::Agent::config_builder()
            .timeout_global(Some(DOWNLOAD_TIMEOUT))
            .build(),
    );
    let mut resp = agent
        .get(spec.url)
        // Widgets parity: DataDownloader sends this UA on model
        // pack requests too (Android sends "bakajiten-android").
        .header("User-Agent", "bakajiten-data")
        .call()
        .map_err(|e| http_error(spec.url, e))?;
    let tmp = zipped.with_extension("part");
    let out = std::fs::File::create(&tmp)?;
    let mut out = std::io::BufWriter::new(out);
    let mut hasher = Sha1::new();
    let mut received = 0u64;
    let mut reader = resp.body_mut().as_reader();
    let mut chunk = [0u8; 1 << 20];
    loop {
        let n = reader
            .read(&mut chunk)
            .map_err(|e| SourceError::Http(e.to_string()))?;
        if n == 0 {
            break;
        }
        hasher.update(&chunk[..n]);
        out.write_all(&chunk[..n])?;
        received += n as u64;
        on_progress(Progress {
            file: spec.pack,
            file_index,
            file_count,
            received,
            total: spec.zip_size,
        });
    }
    drop(out);
    let actual = hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    if actual != spec.sha1_hex {
        std::fs::remove_file(&tmp).ok();
        return Err(SourceError::ShaMismatch {
            pack: spec.pack,
            expected: spec.sha1_hex,
            actual,
        });
    }
    std::fs::rename(&tmp, zipped)?;
    Ok(())
}

fn zip_sha1(zipped: &Path) -> Result<String, SourceError> {
    let mut file = std::fs::File::open(zipped)?;
    let mut hasher = Sha1::new();
    let mut chunk = [0u8; 1 << 20];
    loop {
        let n = file.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        hasher.update(&chunk[..n]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

pub fn unpack_member(spec: &PackSpec, zipped: &Path, dest: &Path) -> Result<(), SourceError> {
    let file = std::fs::File::open(zipped)?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| SourceError::Unpack {
        pack: spec.pack,
        message: e.to_string(),
    })?;
    let mut wanted = None;
    for i in 0..archive.len() {
        let entry = archive.by_index(i).map_err(|e| SourceError::Unpack {
            pack: spec.pack,
            message: e.to_string(),
        })?;
        // `enclosed_name` rejects absolute paths and `..` escapes.
        if entry.enclosed_name().is_some_and(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.ends_with(spec.member_suffix))
        }) {
            if wanted.is_some() {
                return Err(SourceError::Unpack {
                    pack: spec.pack,
                    message: String::from("more than one wanted member"),
                });
            }
            wanted = Some(i);
        }
    }
    let i = wanted.ok_or_else(|| SourceError::Unpack {
        pack: spec.pack,
        message: format!("no *{} member", spec.member_suffix),
    })?;
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = dest.with_extension("part");
    let mut entry = archive.by_index(i).map_err(|e| SourceError::Unpack {
        pack: spec.pack,
        message: e.to_string(),
    })?;
    let out = std::fs::File::create(&tmp)?;
    let mut out = std::io::BufWriter::new(out);
    let copied = std::io::copy(&mut entry, &mut out)?;
    drop(out);
    if copied != spec.artifact_size {
        std::fs::remove_file(&tmp).ok();
        return Err(SourceError::Unpack {
            pack: spec.pack,
            message: format!(
                "member is {copied} bytes, catalog says {}",
                spec.artifact_size
            ),
        });
    }
    std::fs::rename(&tmp, dest)?;
    Ok(())
}
