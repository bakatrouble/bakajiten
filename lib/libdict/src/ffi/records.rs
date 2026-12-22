//! FFI record/error types plus native-to-foreign conversion.
mod kanji;

pub use kanji::{JisKuten, KanjiDetailKey, KanjiDetailRow, KanjiEntry, KanjiPoint, KanjiStroke};

use crate::gloss::record::{EntryRecord, StrRef};
use crate::kanji::codes::{ArchivedKuten, Kuten};

/// Native twin of an archived kuten (archived `u8`s are already
/// native — see the `jis208_code` precedent above).
pub(super) fn native_kuten(k: &ArchivedKuten) -> Kuten {
    Kuten {
        plane: k.plane,
        ku: k.ku,
        ten: k.ten,
    }
}

/// One sense: tag indices plus its texts. `pos` holds table
/// indices, not strings — words index the `pos` table, names the
/// `name_type` table (see `is_name` on [`DictEntry`); resolve with
/// [`pos_label`] / [`name_type_label`]). `field` and `misc` index
/// their own tables (words only; resolve with [`field_label`] /
/// [`misc_label`]). JMdict senses carry English glosses; JMnedict
/// translations carry every transliteration regardless of language.
/// Restriction and reference lists ride along raw (words only).
#[derive(Debug, Clone, uniffi::Record)]
pub struct DictSense {
    pub pos: Vec<u8>,
    pub field: Vec<u8>,
    pub misc: Vec<u8>,
    pub glosses: Vec<String>,
    /// Cross-references (`see: X`).
    pub xref: Vec<String>,
    /// Antonyms.
    pub ant: Vec<String>,
    /// Kanji forms this sense is restricted to.
    pub stagk: Vec<String>,
    /// Readings this sense is restricted to.
    pub stagr: Vec<String>,
    /// Free-text notes.
    pub info: Vec<String>,
    /// Source-language attestations.
    pub sources: Vec<LangSource>,
}

/// One source-language attestation (`lsource`). `lang` is absent
/// for the rare unattributed ones.
#[derive(Debug, Clone, uniffi::Record)]
pub struct LangSource {
    pub lang: Option<String>,
    pub text: String,
}

/// One kanji form with its annotations. `info` indexes the
/// `ke_inf` table (resolve with [`inf_label`]); `priorities` are
/// raw `ke_pri` codes (`news1`, `ichi1`, …).
#[derive(Debug, Clone, uniffi::Record)]
pub struct DictKanjiElement {
    pub keb: String,
    pub info: Vec<u8>,
    pub priorities: Vec<String>,
}

/// One reading with its annotations. `restricted_to` lists the
/// kanji forms it belongs to (empty = all); `nokanji` marks
/// readings never written with kanji.
#[derive(Debug, Clone, uniffi::Record)]
pub struct DictReadingElement {
    pub reb: String,
    pub nokanji: bool,
    pub restricted_to: Vec<String>,
    pub info: Vec<u8>,
    pub priorities: Vec<String>,
}

/// One index hit: record index for [`Dictionary::entry_at`].
/// The table model holds these without touching entry contents.
#[derive(Debug, Clone, uniffi::Record)]
pub struct SearchHit {
    pub idx: u32,
    /// Reason chain for deinflected hits (`食べて → 食べる ·
    /// conjunctive`); empty for direct matches.
    pub chain: Vec<String>,
    /// Dictionary form behind a deinflected hit (the candidate
    /// surface, e.g. `たべる` for query `たべた`); empty for direct
    /// hits, which highlight the query itself. The table highlights
    /// its first occurrence per cell.
    pub matched: String,
}

/// One deinflected candidate: dictionary-form surface plus the
/// reason chain that produced it. No dictionary verification here
/// (see [`Dictionary::search_indices`] for verified hits) — this
/// is the "did you mean" path from §8.
#[derive(Debug, Clone, uniffi::Record)]
pub struct Deinflection {
    pub surface: String,
    pub chain: Vec<String>,
}

/// Search edge mode (Qt search-mode buttons: prefix-only,
/// suffix-only, both toggled = substring, neither = exact).
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum SearchMode {
    Prefix,
    Suffix,
    Middle,
    Exact,
}

impl From<SearchMode> for crate::gloss::search::SearchType {
    fn from(mode: SearchMode) -> Self {
        match mode {
            SearchMode::Prefix => crate::gloss::search::SearchType::Prefix,
            SearchMode::Suffix => crate::gloss::search::SearchType::Suffix,
            SearchMode::Middle => crate::gloss::search::SearchType::Middle,
            SearchMode::Exact => crate::gloss::search::SearchType::Exact,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct DictEntry {
    /// First kanji form, else first reading (never empty for packed
    /// records).
    pub heading: String,
    /// First reading (may equal the heading).
    pub reading: String,
    pub senses: Vec<DictSense>,
    /// All kanji forms with annotations.
    pub kanji: Vec<DictKanjiElement>,
    /// All readings with annotations.
    pub readings: Vec<DictReadingElement>,
    /// True for JMnedict (names) hits.
    pub is_name: bool,
    pub ent_seq: u32,
    /// JLPT level 1–5, 0 when unknown.
    pub jlpt: u8,
}

/// Failures surfaced across the FFI boundary.
///
/// Payloads are named fields (not tuple variants): the TypeScript
/// generator needs field names to emit valid types.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum DictError {
    /// Artifact bytes fail the header check (magic, version, exact
    /// length). The archive itself is never validated — see module
    /// docs for the trust model.
    #[error("invalid dictionary artifact: {message}")]
    InvalidArtifact { message: String },
}

impl DictEntry {
    /// Decoded entry plus its file pool (headword forms) and file
    /// flag. Single conversion for words and names: `pos` holds
    /// `pos`-table indices for words, `name_type`-table indices for
    /// names (see `is_name`; resolve with [`pos_label`] /
    /// [`name_type_label`]).
    pub fn from_native(
        r: &EntryRecord,
        pool: &[rkyv::Archived<StrRef>],
        str_blob: &[u8],
        is_name: bool,
    ) -> Self {
        let text = |id: u32| {
            let at = &pool[id as usize];
            let (o, l) = (at.offset.to_native() as usize, at.len.to_native() as usize);
            String::from_utf8_lossy(&str_blob[o..o + l]).into_owned()
        };
        let word = |at: &StrRef| {
            let (o, l) = (at.offset as usize, at.len as usize);
            String::from_utf8_lossy(&str_blob[o..o + l]).into_owned()
        };
        let words = |refs: &[StrRef]| refs.iter().map(&word).collect();
        Self {
            heading: r
                .kanji
                .first()
                .map(|k| text(k.keb))
                .or_else(|| r.readings.first().map(|x| text(x.reb)))
                .unwrap_or_default(),
            reading: r.readings.first().map(|x| text(x.reb)).unwrap_or_default(),
            senses: r
                .senses
                .iter()
                .map(|s| DictSense {
                    pos: s.tag_indices(),
                    field: s.field_indices(),
                    misc: s.misc_indices(),
                    glosses: s.glosses.iter().map(|g| word(&g.text)).collect(),
                    xref: words(s.xref()),
                    ant: words(s.ant()),
                    stagk: words(s.stagk()),
                    stagr: words(s.stagr()),
                    info: words(s.info_notes()),
                    sources: s
                        .sources()
                        .iter()
                        .map(|l| LangSource {
                            lang: l.lang.as_ref().map(word),
                            text: word(&l.text),
                        })
                        .collect(),
                })
                .collect(),
            kanji: r
                .kanji
                .iter()
                .map(|k| DictKanjiElement {
                    keb: text(k.keb),
                    info: k.info.iter().map(|i| *i as u8).collect(),
                    priorities: k
                        .priorities
                        .iter()
                        .map(|p| p.entity().to_string())
                        .collect(),
                })
                .collect(),
            readings: r
                .readings
                .iter()
                .map(|x| DictReadingElement {
                    reb: text(x.reb),
                    nokanji: x.nokanji,
                    restricted_to: words(&x.restricted_to),
                    info: x.info.iter().map(|i| *i as u8).collect(),
                    priorities: x
                        .priorities
                        .iter()
                        .map(|p| p.entity().to_string())
                        .collect(),
                })
                .collect(),
            is_name,
            ent_seq: r.ent_seq,
            jlpt: r.jlpt,
        }
    }
}

/// Tag group for one shaped badge (parallel to the label tables).
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum TagKind {
    Pos,
    Field,
    Misc,
}

/// One display badge: abbreviated label (`vt`, or `kana` for the
/// `uk` tag) plus its description tip.
#[derive(Debug, Clone, uniffi::Record)]
pub struct ShapedTag {
    pub label: String,
    pub tip: String,
    pub kind: TagKind,
}

/// One source-language attestation, passed through for display.
#[derive(Debug, Clone, uniffi::Record)]
pub struct ShapedSource {
    pub lang: Option<String>,
    pub text: String,
}

/// One display-shaped sense: tag groups plus texts. Groups stay
/// separate (pos/field/misc) — row order (pos/field/misc/gloss on
/// Android+web vs pos/misc/gloss/field on Qt) stays trackside
/// presentation, not shaping.
#[derive(Debug, Clone, uniffi::Record)]
pub struct ShapedSense {
    /// 1-based original sense number (gaps stay visible).
    pub n: u32,
    pub pos: Vec<ShapedTag>,
    pub field: Vec<ShapedTag>,
    pub misc: Vec<ShapedTag>,
    pub glosses: Vec<String>,
    pub xref: Vec<String>,
    pub ant: Vec<String>,
    pub info: Vec<String>,
    pub sources: Vec<ShapedSource>,
    /// Kanji forms this sense is restricted to.
    pub restricted_kanji: Vec<String>,
    /// Readings this sense is restricted to.
    pub restricted_reading: Vec<String>,
    /// Usually written in kana alone (first-sense `uk` tag: badge
    /// reads "kana").
    pub uk: bool,
}

/// Query-match span for highlight: UTF-16 code-unit start+length,
/// ready for Kotlin/JS/Qt spans.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct MatchRange {
    pub start: u32,
    pub len: u32,
}
