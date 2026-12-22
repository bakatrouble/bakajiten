//! Kanji FFI records: entries, strokes and detail rows.
use crate::kanji::codes::{Deroo, FourCorner, Nelson, Njecd, Oneill, ShDesc, Skip};
use crate::kanji::record::ArchivedKanjiRecord;

use super::native_kuten;

/// One kanji record: display metadata plus the stroke count (the
/// strokes themselves stay in the recognizer bank).
#[derive(Debug, Clone, uniffi::Record)]
pub struct KanjiEntry {
    /// The character, as a single-char string (UniFFI has no `char`).
    pub character: String,
    pub on: Vec<String>,
    pub kun: Vec<String>,
    pub meanings: Vec<String>,
    pub grade: Option<u32>,
    pub jlpt: Option<u32>,
    pub freq: Option<u32>,
    /// KanjiVG stroke count.
    pub strokes: u32,
    /// Classical Kangxi radical number 1–214, absent when the
    /// source carries none.
    pub radical: Option<u32>,
    /// Stroke-order parts from kradfile, in stroke order (single-char
    /// strings — UniFFI has no `char`). Empty without an entry.
    pub parts: Vec<String>,
    /// Own JIS X 0208 codepoint, absent without one.
    pub jis208: Option<JisKuten>,
    /// Name readings (`nanori*`, kana).
    pub nanori: Vec<String>,
    /// Radical names (`rad_name*`, usually the character itself).
    pub rad_names: Vec<String>,
    /// Chinese readings (`pinyin`, marked tone form).
    pub chinese: Vec<String>,
    /// Korean readings (`korean_r` + `korean_h`).
    pub korean: Vec<String>,
    /// Vietnamese readings (`vietnam`).
    pub vietnamese: Vec<String>,
    /// SKIP codes (`pattern-first-second`).
    pub skip: Vec<String>,
    /// Any SKIP code flagged as a known miscount.
    pub skip_misgrade: bool,
    /// Four-corner codes (`TLTRBLBR.extra`).
    pub four_corner: Vec<String>,
    /// De Roo codes.
    pub deroo: Vec<String>,
    /// Spahn/Hadamitzky descriptors (`nxnn.n`).
    pub sh_desc: Vec<String>,
    /// JIS X 0208 variant references (`plane-ku-ten`).
    pub jis208_refs: Vec<String>,
    /// JIS X 0212 variant references (`plane-ku-ten`).
    pub jis212: Vec<String>,
    /// JIS X 0213 variant references (`plane-ku-ten`).
    pub jis213: Vec<String>,
    /// De Roo variant references.
    pub deroo_variant: Vec<String>,
    /// Nelson variant references.
    pub nelson_c: Vec<String>,
    /// NJECD variant references.
    pub njecd: Vec<String>,
    /// O'Neill variant references (digits plus suffix letter).
    pub oneill: Vec<String>,
    /// SH variant references (opaque codes).
    pub s_h: Vec<String>,
}

/// Own JIS X 0208 kuten (`ku`, `ten` as in `cp_value`).
#[derive(Debug, Clone, uniffi::Record)]
pub struct JisKuten {
    pub ku: u8,
    pub ten: u8,
}

/// One KanjiVG stroke polyline in pen space (0..255), in stroke
/// order — the stroke-order diagram source.
#[derive(Debug, Clone, uniffi::Record)]
pub struct KanjiStroke {
    pub points: Vec<KanjiPoint>,
}

/// One pen-space point.
#[derive(Debug, Clone, uniffi::Record)]
pub struct KanjiPoint {
    pub x: f32,
    pub y: f32,
}

impl From<&ArchivedKanjiRecord> for KanjiEntry {
    fn from(r: &ArchivedKanjiRecord) -> Self {
        Self {
            character: r.character.to_string(),
            on: r.on.iter().map(|s| s.to_string()).collect(),
            kun: r.kun.iter().map(|s| s.to_string()).collect(),
            meanings: r.meanings_en.iter().map(|s| s.to_string()).collect(),
            grade: r.grade.as_ref().map(|g| g.to_native()),
            jlpt: r.jlpt.as_ref().map(|j| j.to_native()),
            freq: r.freq.as_ref().map(|f| f.to_native()),
            strokes: r.strokes.len() as u32,
            radical: r.radical.as_ref().map(|g| g.to_native()),
            parts: r.parts.iter().map(|c| c.to_string()).collect(),
            jis208: r.jis208_code.as_ref().map(|k| JisKuten {
                ku: k[0],
                ten: k[1],
            }),
            nanori: r.nanori.iter().map(|s| s.to_string()).collect(),
            rad_names: r.rad_names.iter().map(|s| s.to_string()).collect(),
            chinese: r.chinese.iter().map(|s| s.to_string()).collect(),
            korean: r.korean.iter().map(|s| s.to_string()).collect(),
            vietnamese: r.vietnamese.iter().map(|s| s.to_string()).collect(),
            // Lookup codes format through their native twins (one
            // Display source of truth — see `kanji::codes`).
            skip: r
                .skip
                .iter()
                .map(|s| {
                    Skip {
                        pattern: s.pattern,
                        first: s.first,
                        second: s.second,
                    }
                    .to_string()
                })
                .collect(),
            skip_misgrade: r.skip_misgrade,
            four_corner: r
                .four_corner
                .iter()
                .map(|c| {
                    FourCorner {
                        top_left: c.top_left,
                        top_right: c.top_right,
                        bottom_left: c.bottom_left,
                        bottom_right: c.bottom_right,
                        extra: c.extra,
                    }
                    .to_string()
                })
                .collect(),
            deroo: r
                .deroo
                .iter()
                .map(|d| Deroo(d.0.to_native()).to_string())
                .collect(),
            sh_desc: r
                .sh_desc
                .iter()
                .map(|d| {
                    ShDesc {
                        radical_strokes: d.radical_strokes.to_native(),
                        radical: d.radical.to_string().chars().next().unwrap_or('?'),
                        other_strokes: d.other_strokes.to_native(),
                        index: d.index.to_native(),
                    }
                    .to_string()
                })
                .collect(),
            jis208_refs: r
                .jis208
                .iter()
                .map(|k| native_kuten(k).to_string())
                .collect(),
            jis212: r
                .jis212
                .iter()
                .map(|k| native_kuten(k).to_string())
                .collect(),
            jis213: r
                .jis213
                .iter()
                .map(|k| native_kuten(k).to_string())
                .collect(),
            deroo_variant: r
                .deroo_variant
                .iter()
                .map(|d| Deroo(d.0.to_native()).to_string())
                .collect(),
            nelson_c: r
                .nelson_c
                .iter()
                .map(|n| Nelson(n.0.to_native()).to_string())
                .collect(),
            njecd: r
                .njecd
                .iter()
                .map(|n| Njecd(n.0.to_native()).to_string())
                .collect(),
            oneill: r
                .oneill
                .iter()
                .map(|o| {
                    Oneill {
                        num: o.num.to_native(),
                        suffix: o.suffix.as_ref().and_then(|c| c.to_string().chars().next()),
                    }
                    .to_string()
                })
                .collect(),
            s_h: r.s_h.iter().map(|s| s.to_string()).collect(),
        }
    }
}

/// One kanji detail table row: stable key plus the preformatted
/// value. Labels stay trackside (Qt translates captions) —
/// frontends map the key. Row order is the desktop dialog order
/// (Android/web); Qt reorders to match.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum KanjiDetailKey {
    Meaning,
    On,
    Kun,
    Nanori,
    Chinese,
    Korean,
    Vietnamese,
    Strokes,
    Grade,
    Jlpt,
    Frequency,
    Radical,
    RadicalNames,
    Unicode,
    Jis0208,
    Jis0212,
    Jis0213,
    Jis0208Refs,
    Skip,
    FourCorner,
    Deroo,
    ShDesc,
    Nelson,
    Njecd,
    Oneill,
    DerooVariant,
    ShRefs,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct KanjiDetailRow {
    pub key: KanjiDetailKey,
    /// English caption ("Meaning", "ON", …). Qt maps the key to its
    /// own translations instead.
    pub label: String,
    /// Preformatted value ("-" when the source carries nothing).
    pub value: String,
}
