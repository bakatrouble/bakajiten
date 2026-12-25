//! Handwriting pack catalog and bundle paths.

use std::path::{Path, PathBuf};

/// The handwriting language the app ships (Japanese covers kanji,
/// hiragana and katakana).
pub const HANDWRITING_TAG: &str = "ja";

/// One Google pack zip: everything needed to fetch and verify it.
#[derive(Debug, Clone, Copy)]
pub struct PackSpec {
    /// Pack name in Google's catalog.
    pub pack: &'static str,
    /// Plain unauthenticated dl.google.com download URL.
    pub url: &'static str,
    /// sha1 of the pack zip, lowercase hex.
    pub sha1_hex: &'static str,
    /// Pack zip size in bytes (also the download total).
    pub zip_size: u64,
    /// The wanted member ends with this; each pack holds exactly one.
    pub member_suffix: &'static str,
    /// Role file name under `<root>/ja/`.
    pub role_file: &'static str,
    /// Extracted member size in bytes (the cache-hit check).
    pub artifact_size: u64,
}

/// The `ja` pack set, in load order.
pub static JA_SPECS: &[PackSpec] = &[
    PackSpec {
        pack: "qrnn_ja_reco_20191217_fst_20190322_recospec_zip",
        url: "https://dl.google.com/handwriting/models/qrnn.ja.reco_20191217.fst_20190322.recospec.zip",
        sha1_hex: "0cc70076bfeaee959e558ca55f0ae079f2fe5f25",
        zip_size: 46002,
        member_suffix: ".recospec.local",
        role_file: "recospec",
        artifact_size: 94195,
    },
    PackSpec {
        pack: "lstm_japanese_tflite_5x144_tflite_20190523_zip",
        url: "https://dl.google.com/handwriting/models/lstm.japanese.tflite_5x144.tflite.20190523.zip",
        sha1_hex: "fc5c5f0a999635dfabb9bebb7a4834cc1b7f075d",
        zip_size: 3132494,
        member_suffix: ".tflite",
        role_file: "network.tflite",
        artifact_size: 4186912,
    },
];

/// Role file name of the converted bundle under `<root>/ja/`.
pub const BUNDLE_ROLE_FILE: &str = "network.safetensors";

/// Byte length of the converted bundle (single source: the
/// `EXPECTED_SAFETENSORS_LEN` the recognizer tests pin).
pub const BUNDLE_LEN: u64 = recognizer::convert::EXPECTED_SAFETENSORS_LEN as u64;

/// Pack specs for a language tag: exact `ja` only (normalized like
/// mlkit's resolver: trim, `lowercase`, `_` → `-`). Anything else is
/// `None` — unknown languages never silently become Japanese.
pub fn specs_for(tag: &str) -> Option<&'static [PackSpec]> {
    let normalized = tag.trim().replace('_', "-").to_lowercase();
    (normalized == HANDWRITING_TAG).then_some(JA_SPECS)
}

/// Extracted artifact path for one spec.
pub fn artifact_path(root: &Path, tag: &str, spec: &PackSpec) -> PathBuf {
    root.join(tag).join(spec.role_file)
}

/// Cached pack-zip path for one spec.
pub fn zip_path(root: &Path, spec: &PackSpec) -> PathBuf {
    root.join(".zips").join(format!("{}.zip", spec.pack))
}

/// Converted bundle path for the tag.
pub fn bundle_path(root: &Path, tag: &str) -> PathBuf {
    root.join(tag).join(BUNDLE_ROLE_FILE)
}

/// True when the converted bundle is present at its catalog size.
/// Unknown tags read as missing, not as an error. Sources may come
/// and go; only the bundle loads.
pub fn is_cached(tag: &str, root: &Path) -> bool {
    if specs_for(tag).is_none() {
        return false;
    }
    std::fs::metadata(bundle_path(root, tag))
        .map(|m| m.len())
        .ok()
        == Some(BUNDLE_LEN)
}
