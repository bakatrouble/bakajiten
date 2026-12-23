//! Sense display shaping: the single implementation behind the
//! Android (`domain/Labels.kt`), web (`labels.ts`), and Qt
//! (`DictionaryModel::displaySenses` + `MeaningBuilder`) copies.
//!
//! Unified policy (divergences resolved here):
//! - entity labels abbreviated (`&vt;` -> `vt`), deduplicated per
//!   group, with description tips; names resolve the name-type table
//!   (Android resolved name tags through the pos table — fixed).
//! - `uk` renders as a `kana` badge (description stays); the `uk`
//!   flag marks kana-only entries.
//! - groups stay separate (pos/field/misc) — row order
//!   (pos/field/misc/gloss on Android+web vs pos/misc/gloss/field
//!   on Qt) stays trackside presentation, not shaping.
//! - a sense is content-bearing when it has glosses OR info
//!   (Android/web rule; Qt dropped info-only senses — that branch
//!   now renders); numbering is 1-based over the original list so
//!   gaps stay visible.
//! - heading/reading preference for the matched edge: exact
//!   match, then edge-anchored (starts-with for prefix, ends-with
//!   for suffix), then first containing form, else the entry
//!   default (empty query -> default).
//! - `query_for` strips a numeric ・n tail only (Qt split at the
//!   first ・ — narrowed to match Android/web; unpinned by Qt tests).
//! - `match_range` is the first indexOf (empty query -> `None`);
//!   offsets are UTF-16 code units for Kotlin/JS/Qt spans.
use super::{field::Field, misc::Misc, name_type::NameType, pos::Pos};
use super::search::SearchType;
use crate::ffi::records::{
    DictEntry, MatchRange, ShapedSense, ShapedSource, ShapedTag, TagKind,
};

/// Common-word priorities, verified identical in all three
/// frontends (Qt `ArticleRuns`, web `labels.ts`, Android `Labels`).
const COMMON_PRIOS: [&str; 4] = ["news1", "news2", "ichi1", "ichi2"];

/// One abbreviated label (`&n;` -> `n`; anything else passes through).
pub fn abbreviate(label: &str) -> &str {
    match label.strip_prefix('&') {
        Some(rest) => rest.strip_suffix(';').unwrap_or(label),
        None => label,
    }
}

pub fn collect(
    indices: &[u8],
    kind: TagKind,
    resolve: impl Fn(u8) -> Option<(&'static str, &'static str)>,
) -> Vec<ShapedTag> {
    let mut out = Vec::new();
    for &i in indices {
        let Some((label, tip)) = resolve(i) else {
            continue;
        };
        let badge = abbreviate(label);
        if badge.is_empty() || out.iter().any(|t: &ShapedTag| t.label == badge) {
            continue;
        }
        out.push(ShapedTag {
            label: badge.to_string(),
            tip: tip.to_string(),
            kind,
        });
    }
    out
}

/// Every content sense, numbered (gaps stay visible).
pub fn shaped_senses(entry: &DictEntry) -> Vec<ShapedSense> {
    let mut out = Vec::new();
    for (i, s) in entry.senses.iter().enumerate() {
        if s.glosses.is_empty() && s.info.is_empty() {
            continue;
        }
        let pos = collect(&s.pos, TagKind::Pos, |idx| {
            if entry.is_name {
                NameType::from_index(idx).map(|t| (t.entity(), t.description()))
            } else {
                Pos::from_index(idx).map(|t| (t.entity(), t.description()))
            }
        });
        let field = collect(&s.field, TagKind::Field, |idx| {
            Field::from_index(idx).map(|t| (t.entity(), t.description()))
        });
        let misc_raw = collect(&s.misc, TagKind::Misc, |idx| {
            Misc::from_index(idx).map(|t| (t.entity(), t.description()))
        });
        let uk = misc_raw.iter().any(|t| t.label == "uk");
        let misc = misc_raw
            .into_iter()
            .map(|mut t| {
                if t.label == "uk" {
                    t.label = "kana".to_string();
                }
                t
            })
            .collect();
        out.push(ShapedSense {
            n: (i + 1) as u32,
            pos,
            field,
            misc,
            glosses: s.glosses.clone(),
            xref: s.xref.clone(),
            ant: s.ant.clone(),
            info: s.info.clone(),
            sources: s
                .sources
                .iter()
                .map(|l| ShapedSource {
                    lang: l.lang.clone(),
                    text: l.text.clone(),
                })
                .collect(),
            restricted_kanji: s.stagk.clone(),
            restricted_reading: s.stagr.clone(),
            uk,
        });
    }
    out
}

/// Entry is usually written in kana alone (first content sense's
/// `uk` tag).
pub fn is_kana_entry(entry: &DictEntry) -> bool {
    shaped_senses(entry).first().is_some_and(|s| s.uk)
}

/// Common-word badge: news/ichi priorities on any form.
pub fn is_common_word(entry: &DictEntry) -> bool {
    entry
        .kanji
        .iter()
        .flat_map(|k| k.priorities.iter())
        .chain(entry.readings.iter().flat_map(|r| r.priorities.iter()))
        .any(|p| COMMON_PRIOS.contains(&p.as_str()))
}

/// Heading form preferring the kanji spelling that contains the
/// query (desktop heading rule); otherwise the first form.
pub fn prefer_keb(entry: &DictEntry, query: &str, edge: SearchType) -> String {
    if !query.is_empty() {
        if let Some(k) = entry.kanji.iter().find(|k| k.keb == query) {
            return k.keb.clone();
        }
        let anchored = match edge {
            SearchType::Prefix => entry.kanji.iter().find(|k| k.keb.starts_with(query)),
            SearchType::Suffix => entry.kanji.iter().find(|k| k.keb.ends_with(query)),
            SearchType::Middle | SearchType::Exact => None,
        };
        if let Some(k) = anchored {
            return k.keb.clone();
        }
        if let Some(k) = entry.kanji.iter().find(|k| k.keb.contains(query)) {
            return k.keb.clone();
        }
    }
    entry.heading.clone()
}

/// Reading preferring the spelling that matched the query — an
/// exact match first (the query read itself, e.g. と for an entry
/// also read そと), then a prefix match (とり for an entry read
/// にわとり／とり), then the first containing spelling, then the
/// first reading.
pub fn prefer_reb(entry: &DictEntry, query: &str, edge: SearchType) -> String {
    if !query.is_empty() {
        if let Some(r) = entry.readings.iter().find(|r| r.reb == query) {
            return r.reb.clone();
        }
        let anchored = match edge {
            SearchType::Prefix => entry.readings.iter().find(|r| r.reb.starts_with(query)),
            SearchType::Suffix => entry.readings.iter().find(|r| r.reb.ends_with(query)),
            SearchType::Middle | SearchType::Exact => None,
        };
        if let Some(r) = anchored {
            return r.reb.clone();
        }
        if let Some(r) = entry.readings.iter().find(|r| r.reb.contains(query)) {
            return r.reb.clone();
        }
    }
    entry.reading.clone()
}

/// Byte offset of the query-match span is not what paint needs:
/// UTF-16 code-unit start+length for Kotlin/JS/Qt spans.
pub fn match_range(text: &str, query: &str) -> Option<MatchRange> {
    if query.is_empty() {
        return None;
    }
    let byte_at = text.find(query)?;
    let start = text[..byte_at].encode_utf16().count() as u32;
    let len = query.encode_utf16().count() as u32;
    Some(MatchRange { start, len })
}

/// Drop a numeric ・n tail from cross-reference queries.
pub fn query_for(term: &str) -> String {
    match term.rfind('・') {
        Some(i) if !term[i + '・'.len_utf8()..].is_empty()
            && term[i + '・'.len_utf8()..].bytes().all(|b| b.is_ascii_digit()) =>
        {
            term[..i].to_string()
        }
        _ => term.to_string(),
    }
}

/// First gloss of the first sense (row preview).
pub fn preview_gloss(entry: &DictEntry) -> String {
    entry
        .senses
        .first()
        .and_then(|s| s.glosses.first())
        .cloned()
        .unwrap_or_default()
}
