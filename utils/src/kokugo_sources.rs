//! Kokugo source-date stamp: written by fetch-data next to the
//! kokugo inputs (`--kokugo-versions`), extraction/update ISO
//! dates of the two origins. Lives in the library so its tests
//! run as integration tests under `tests/`.

/// Source-date stamp (`kokugo-sources.json`): kaikki extract date
/// and Japanese WordNet update date. Unknown sides are null.
#[derive(serde::Deserialize)]
struct KokugoSources {
    kaikki_extracted: Option<String>,
    wnja_updated: Option<String>,
}

/// Latest known source date from a fetch-data stamp file (kaikki
/// extract vs WordNet update). `None` when the file is absent or
/// both sides are unknown — the caller falls back to the content
/// hash.
pub fn kokugo_source_date(path: Option<&std::path::Path>) -> Option<String> {
    let path = path?;
    let raw = std::fs::read_to_string(path).ok()?;
    let stamp: KokugoSources = serde_json::from_str(&raw).ok()?;
    dict::kanji::version::latest_date(
        stamp.kaikki_extracted.as_deref(),
        stamp.wnja_updated.as_deref(),
    )
}
