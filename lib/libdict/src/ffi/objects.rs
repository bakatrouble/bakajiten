//! Opaque dictionary handles: mmapped artifacts with zero-copy
//! queries (no validation — see `super` docs).

mod dictionary;
mod kanji;
mod labels;

pub use kanji::{KanjiDictionary, KanjiVersions, kanji_details, kanji_version, kanji_versions};
pub use labels::{
    display_senses, field_description, field_label, furigana_segment, grade_kind, inf_label,
    is_common_word, is_kana, is_kana_entry, jis_hex, kana_to_romaji, match_range, misc_description,
    misc_label, name_type_description, name_type_label, pinyin_marked, pos_description, pos_label,
    prefer_keb, prefer_reb, preview_gloss, query_for, radical_glyph, romaji_display,
    romaji_has_pending, romaji_to_kana,
};

use std::sync::Arc;

use crate::ffi::records::DictError;
use crate::gloss::{
    GLOSS_JMDICT_MAGIC, GLOSS_JMNEDICT_MAGIC, GLOSS_KOKUGO_MAGIC, gloss_header, gloss_view,
};

/// Owned artifact storage: a file mapping on native targets
/// (instant, page-aligned, shared page cache), caller-provided bytes
/// on WASM (no mmap syscalls there). Both present the same borrowed
/// slice to the zero-copy views.
#[derive(Debug)]
enum Artifact {
    #[cfg(not(target_arch = "wasm32"))]
    Mapped(memmap2::Mmap),
    Owned(Vec<u8>),
}

impl Artifact {
    /// Map (native) or read (WASM) one artifact file.
    fn load(path: &str) -> Result<Self, String> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let file = std::fs::File::open(path).map_err(|e| format!("{path}: {e}"))?;
            // SAFETY: read-only mapping of a file we never write;
            // pack output is immutable once written.
            let map = unsafe { memmap2::Mmap::map(&file) }.map_err(|e| format!("{path}: {e}"))?;
            Ok(Self::Mapped(map))
        }
        #[cfg(target_arch = "wasm32")]
        {
            std::fs::read(path)
                .map(Self::Owned)
                .map_err(|e| format!("{path}: {e}"))
        }
    }

    fn as_slice(&self) -> &[u8] {
        match self {
            #[cfg(not(target_arch = "wasm32"))]
            Self::Mapped(map) => map,
            Self::Owned(bytes) => bytes,
        }
    }
}

/// Opaque dictionary: one JMdict, JMnedict, or kokugo artifact,
/// searched in place without decoding. The app loads exactly the
/// scoped file (scope switches reload); only one dictionary is
/// ever live.
#[derive(Debug, uniffi::Object)]
pub struct Dictionary {
    bytes: Artifact,
    /// True for JMnedict artifacts (name-type tags instead of pos):
    /// sniffed from the magic at construction.
    names: bool,
}

#[uniffi::export]
impl Dictionary {
    /// Load one gloss artifact from bytes (`GLD1` words, `GLN1`
    /// names, or `GLK1` kokugo as written by `pack-data`). Header
    /// check only (magic, version, exact length — instant); the
    /// archive itself is never validated, see module docs. Prefer
    /// [`Dictionary::from_path`] on native targets (no copy). Share
    /// the handle across threads and queries.
    #[uniffi::constructor]
    pub fn new(bytes: Vec<u8>) -> Result<Arc<Self>, DictError> {
        let names =
            check_artifact(&bytes).map_err(|message| DictError::InvalidArtifact { message })?;
        Ok(Arc::new(Self {
            bytes: Artifact::Owned(bytes),
            names,
        }))
    }

    /// Load one gloss artifact from a file path (mmapped on native
    /// targets — the Qt frontend path; instant, no copy).
    #[uniffi::constructor]
    pub fn from_path(path: String) -> Result<Arc<Self>, DictError> {
        let invalid = |message: String| DictError::InvalidArtifact { message };
        let bytes = Artifact::load(&path).map_err(invalid)?;
        let names = check_artifact(bytes.as_slice()).map_err(invalid)?;
        Ok(Arc::new(Self { bytes, names }))
    }
}

/// Header check accepting any gloss artifact (`GLD1` words,
/// `GLN1` names, `GLK1` kokugo): returns the names flag (JMnedict
/// entries carry name-type tags instead of pos). Header only
/// (magic, version, exact length — instant).
fn check_artifact(bytes: &[u8]) -> Result<bool, String> {
    const MAGICS: [&[u8; 4]; 3] = [GLOSS_JMDICT_MAGIC, GLOSS_JMNEDICT_MAGIC, GLOSS_KOKUGO_MAGIC];
    let magic = MAGICS
        .into_iter()
        .find(|m| bytes.get(..4) == Some(m.as_slice()))
        .ok_or_else(|| "gloss: missing magic (want GLD1, GLN1, or GLK1)".to_string())?;
    gloss_header(bytes, magic).map_err(|e| e.to_string())?;
    Ok(magic == GLOSS_JMNEDICT_MAGIC)
}

/// rkyv index section of mapped artifact bytes (header-checked at
/// load, so the split cannot fail — bad lengths fail the
/// exact-length gate first).
#[allow(
    clippy::expect_used,
    reason = "header check at load guarantees the split succeeds"
)]
fn index_bytes(bytes: &[u8]) -> &[u8] {
    crate::gloss::index_section(bytes).expect("header checked")
}

/// Source version stamp of one gloss artifact on disk (`GLD1`
/// words, `GLN1` names, or `GLK1` kokugo): the `DictIndex.version`
/// packed at build time (JMdict/JMnedict date or mtime), read
/// zero-copy off the mapping. Lets the Android dictionary manager
/// show the saved version without opening a search handle.
#[uniffi::export]
pub fn gloss_version(path: String) -> Result<String, DictError> {
    let invalid = |message: String| DictError::InvalidArtifact { message };
    let bytes = Artifact::load(&path).map_err(invalid)?;
    let bytes = bytes.as_slice();
    let magic = [GLOSS_JMDICT_MAGIC, GLOSS_JMNEDICT_MAGIC, GLOSS_KOKUGO_MAGIC]
        .into_iter()
        .find(|m| bytes.get(..4) == Some(m.as_slice()))
        .ok_or_else(|| invalid("gloss: missing magic (want GLD1, GLN1, or GLK1)".to_string()))?;
    let view = gloss_view(bytes, magic).map_err(invalid)?;
    Ok(view.index.version.as_str().to_owned())
}

/// Single-char string to `char` (UniFFI has no `char` type, so the
/// boundary speaks strings and validates here).
fn single_char(s: &str) -> Option<char> {
    let mut chars = s.chars();
    let ch = chars.next()?;
    chars.next().is_none().then_some(ch)
}
