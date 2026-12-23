//! Kanji/reading info codes (`ke_inf`/`re_inf` entities, one
//! shared pool of 11): stored directly as variants instead of
//! repeated entity strings. Unknown codes at pack time fail loudly
//! (see `from_strs`) — same contract as [`Pos`]. Sense-level `info`
//! is free text and stays a `String` (see `SenseExtras`).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Inf {
    Ateji,
    Gikun,
    IrregularKanji,
    IrregularKana,
    IrregularOkurigana,
    OutdatedKanji,
    OutdatedKana,
    RareKanji,
    RareKana,
    SearchKanji,
    SearchKana,
}

/// `from_index` order. Pinned by tests: appending is fine,
/// reordering is a format break.
pub const TABLE: [&str; 11] = [
    "&ateji;", "&gikun;", "&iK;", "&ik;", "&io;", "&oK;", "&ok;", "&rK;", "&rk;", "&sK;", "&sk;",
];

impl Inf {
    /// Entity to variant, via the table.
    pub fn from_entity(tag: &str) -> Option<Self> {
        TABLE
            .iter()
            .position(|&e| e == tag)
            .and_then(|i| u8::try_from(i).ok())
            .and_then(Self::from_index)
    }

    /// Discriminant to variant. Single place where table order meets
    /// discriminant order.
    pub fn from_index(i: u8) -> Option<Self> {
        Some(match i {
            0 => Self::Ateji,
            1 => Self::Gikun,
            2 => Self::IrregularKanji,
            3 => Self::IrregularKana,
            4 => Self::IrregularOkurigana,
            5 => Self::OutdatedKanji,
            6 => Self::OutdatedKana,
            7 => Self::RareKanji,
            8 => Self::RareKana,
            9 => Self::SearchKanji,
            10 => Self::SearchKana,
            _ => return None,
        })
    }

    /// Variant to entity.
    pub fn entity(self) -> &'static str {
        TABLE[self as usize]
    }

    /// Fold raw entity strings into variants. Returns the variants
    /// plus the unknown tags (borrowed — pack fails loudly on these).
    pub fn from_strs<'a>(tags: impl IntoIterator<Item = &'a str>) -> (Vec<Self>, Vec<&'a str>) {
        let mut out = Vec::new();
        let mut unknown = Vec::new();
        for tag in tags {
            match Self::from_entity(tag) {
                Some(inf) => out.push(inf),
                None => unknown.push(tag),
            }
        }
        (out, unknown)
    }
}
