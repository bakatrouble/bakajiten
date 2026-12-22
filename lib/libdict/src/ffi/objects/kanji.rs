//! Kanji dictionary handle plus the kanji version/details
//! free functions read off the artifact on disk.

use std::sync::Arc;

use crate::ffi::records::{DictError, KanjiEntry, KanjiPoint, KanjiStroke};
use crate::kanji::{ArchivedKanjiFile, kanji_header};

use super::{Artifact, single_char};

/// Source versions stamped into `kanji.bin`: kanjidic2
/// `<date_of_creation>` plus the KanjiVG marker.
#[derive(Debug, Clone, uniffi::Record)]
pub struct KanjiVersions {
    pub kanjidic2: String,
    pub kanjivg: String,
}

/// Saved versions of one kanji artifact on disk, read zero-copy off
/// the mapping (same use as [`gloss_version`]).
#[uniffi::export]
pub fn kanji_versions(path: String) -> Result<KanjiVersions, DictError> {
    let invalid = |message: String| DictError::InvalidArtifact { message };
    let bytes = Artifact::load(&path).map_err(invalid)?;
    let file = crate::kanji::kanji_view(bytes.as_slice()).map_err(invalid)?;
    Ok(KanjiVersions {
        kanjidic2: file.kanjidic2_version.as_str().to_owned(),
        kanjivg: file.kanjivg_version.as_str().to_owned(),
    })
}

/// Single date version of one kanji artifact: the latest of the
/// KanjiVG release and kanjidic2 creation stamps (`unknown` when
/// neither parses). Lets the Android dictionary manager show one
/// saved version instead of two provenance strings.
#[uniffi::export]
pub fn kanji_version(path: String) -> Result<String, DictError> {
    let invalid = |message: String| DictError::InvalidArtifact { message };
    let bytes = Artifact::load(&path).map_err(invalid)?;
    let file = crate::kanji::kanji_view(bytes.as_slice()).map_err(invalid)?;
    Ok(crate::kanji::version::kanji_version(
        file.kanjivg_version.as_str(),
        file.kanjidic2_version.as_str(),
    ))
}

/// One kanji detail table, compiled once for all frontends: stable
/// key plus preformatted value per row in desktop dialog order.
/// Qt maps keys to translated captions; Android/web render the
/// English labels directly.
#[uniffi::export]
pub fn kanji_details(entry: KanjiEntry) -> Vec<crate::ffi::records::KanjiDetailRow> {
    crate::kanji::display::kanji_details(&entry)
}

/// Opaque kanji dictionary: `KJD1` artifact with lookup by
/// character.
#[derive(Debug, uniffi::Object)]
pub struct KanjiDictionary {
    bytes: Artifact,
}

#[uniffi::export]
impl KanjiDictionary {
    /// Load the kanji artifact from bytes (header check only — see
    /// [`Dictionary::new`]); share the handle across threads and
    /// queries.
    #[uniffi::constructor]
    pub fn new(kanji_bytes: Vec<u8>) -> Result<Arc<Self>, DictError> {
        kanji_header(&kanji_bytes).map_err(|e| DictError::InvalidArtifact {
            message: e.to_string(),
        })?;
        Ok(Arc::new(Self {
            bytes: Artifact::Owned(kanji_bytes),
        }))
    }

    /// Load the kanji artifact from a file path (mmapped on native
    /// targets — instant, no copy).
    #[uniffi::constructor]
    pub fn from_path(kanji_path: String) -> Result<Arc<Self>, DictError> {
        let invalid = |message: String| DictError::InvalidArtifact { message };
        let bytes = Artifact::load(&kanji_path).map_err(invalid)?;
        kanji_header(bytes.as_slice()).map_err(|e| invalid(e.to_string()))?;
        Ok(Arc::new(Self { bytes }))
    }

    /// Metadata for one character (single-char string; anything else
    /// returns `None`), or `None` when absent.
    pub fn lookup(&self, character: String) -> Option<KanjiEntry> {
        let ch = single_char(&character)?;
        self.view()
            .records
            .iter()
            .find(|r| r.character == ch)
            .map(KanjiEntry::from)
    }

    /// Kanji record count.
    pub fn kanji_count(&self) -> u64 {
        self.view().records.len() as u64
    }

    /// KanjiVG stroke polylines for one character, in stroke order —
    /// the stroke-order diagram source. Empty for uncovered
    /// characters (kana etc. carry no kanjidic2 entry, or no
    /// strokes at all).
    pub fn strokes(&self, character: String) -> Vec<KanjiStroke> {
        let Some(ch) = single_char(&character) else {
            return Vec::new();
        };
        self.view()
            .records
            .iter()
            .find(|r| r.character == ch)
            .map(|r| {
                r.strokes
                    .iter()
                    .map(|s| KanjiStroke {
                        points: s
                            .0
                            .iter()
                            .map(|p| KanjiPoint {
                                x: p.x.into(),
                                y: p.y.into(),
                            })
                            .collect(),
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Characters whose kradfile parts contain `part` (the "part of"
    /// tab), in file order. Empty for multi-char or partless input.
    pub fn containing(&self, part: String) -> Vec<String> {
        let Some(ch) = single_char(&part) else {
            return Vec::new();
        };
        self.view()
            .records
            .iter()
            .filter(|r| r.parts.iter().any(|c| *c == ch))
            .map(|r| r.character.to_string())
            .collect()
    }
}

impl KanjiDictionary {
    /// Borrowed file view (unchecked: header-checked at load, own
    /// pack output, storage owned and immutable — see module docs).
    fn view(&self) -> &ArchivedKanjiFile {
        // SAFETY: see `Dictionary::view`.
        unsafe { rkyv::access_unchecked(self.bytes.as_slice()) }
    }
}
