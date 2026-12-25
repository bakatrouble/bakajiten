//! Native dictionary search + row shaping for the qtbridge frontend.
//!
//! One-to-one port of the `Dictionary` query tiering
//! (`search_indices`, `search_meaning_indices`, `search_middle` in
//! `lib/libdict/src/ffi/objects.rs`) rebuilt on the native
//! `dict::gloss` API: same tiers (exact + class-verified deinflected
//! share one frequency bucket, then edge-partials; meaning mode is
//! substring-only), same shaping policy as `gloss::display` (tag
//! abbreviation, per-group dedup, `uk` kana badge, content-bearing =
//! glosses or info).

use dict::gloss::misc::Misc;
use dict::gloss::record::StrRef;
use dict::gloss::{
    ArchivedDictIndex, ArchivedDictionaryFile, EntryRecord, SearchType, decode_entry, deinflect,
    entry_classes, sort_hits,
};

mod shaping;

pub use shaping::{ArticleRun, ShapedSense, sense_runs, shaped_senses};

/// Affix mode behind the search row toggles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchMode {
    Prefix,
    Suffix,
    Middle,
    Exact,
}

/// One index hit with its deinflection chain (empty = direct).
pub struct NativeHit {
    pub idx: usize,
    /// Reason chain (`past`, `-tara conditional, past`, …).
    pub chain: Vec<String>,
    /// Candidate surface behind a deinflected hit.
    pub matched: String,
}

/// Class-verified deinflected hits in BFS order (shallowest first).
fn deinflected(
    view: &ArchivedDictIndex,
    blob: &[u8],
    query: &str,
    cap: usize,
) -> Vec<(usize, Vec<String>, String)> {
    let mut out = Vec::new();
    for candidate in &deinflect(query) {
        let chain: Vec<String> = candidate.chain.iter().map(|r| r.to_string()).collect();
        let matched = candidate.surface.clone();
        for idx in view.exact(&candidate.surface, cap.saturating_sub(out.len())) {
            let verified = view
                .entry_frame(blob, idx)
                .and_then(|frame| decode_entry(frame).ok())
                .map(|entry| {
                    candidate.classes.is_empty()
                        || entry_classes(&entry).intersects(&candidate.classes)
                })
                .unwrap_or(false);
            if verified {
                out.push((idx, chain.clone(), matched.clone()));
            }
            if out.len() >= cap {
                return out;
            }
        }
    }
    out
}

fn ranked(view: &ArchivedDictIndex, blob: &[u8], mut hits: Vec<usize>) -> Vec<usize> {
    sort_hits(view, blob, &mut hits);
    hits.dedup();
    hits
}

/// Japanese key lookup: tiered exactly like the Widgets table model.
pub fn search_japanese(
    view: &ArchivedDictIndex,
    blob: &[u8],
    query: &str,
    mode: SearchMode,
    cap: usize,
) -> Vec<NativeHit> {
    if query.is_empty() || cap == 0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut tiered = std::collections::HashSet::new();
    // Tier 1: exact + class-verified deinflected in one frequency bucket.
    let exact: std::collections::HashSet<usize> =
        view.exact(query, usize::MAX).into_iter().collect();
    let mut chains = std::collections::HashMap::new();
    let mut surfaces = std::collections::HashMap::new();
    if mode != SearchMode::Exact {
        for (idx, chain, matched) in deinflected(view, blob, query, usize::MAX) {
            if exact.contains(&idx) {
                continue;
            }
            chains.insert(idx, chain);
            surfaces.insert(idx, matched);
        }
    }
    let mut combined: Vec<usize> = exact.into_iter().chain(chains.keys().copied()).collect();
    sort_hits(view, blob, &mut combined);
    // Stable: frequency primary, relevance order within equal
    // frequencies (exact wins shared records with an empty chain).
    combined.sort_by_key(|&i| {
        std::cmp::Reverse(if i < view.freqs.len() {
            view.freqs[i].to_native()
        } else {
            0
        })
    });
    for i in combined.into_iter().take(cap) {
        tiered.insert(i);
        out.push(NativeHit {
            idx: i,
            chain: chains.remove(&i).unwrap_or_default(),
            matched: surfaces.remove(&i).unwrap_or_default(),
        });
    }
    // Tier 2: edge-partial leftovers (exact keys prefix-match too).
    if mode != SearchMode::Exact {
        let edge = match mode {
            SearchMode::Prefix => SearchType::Prefix,
            SearchMode::Suffix => SearchType::Suffix,
            SearchMode::Middle => SearchType::Middle,
            SearchMode::Exact => unreachable!("guarded above"),
        };
        for i in ranked(view, blob, view.search(edge, query, usize::MAX)) {
            if out.len() >= cap {
                break;
            }
            if tiered.insert(i) {
                out.push(NativeHit {
                    idx: i,
                    chain: Vec::new(),
                    matched: String::new(),
                });
            }
        }
    }
    out
}

/// English gloss substring lookup (meaning mode): relevance-ranked,
/// never tinted, never deinflected.
pub fn search_meaning(
    view: &ArchivedDictIndex,
    blob: &[u8],
    query: &str,
    cap: usize,
) -> Vec<NativeHit> {
    if query.is_empty() || cap == 0 {
        return Vec::new();
    }
    ranked(view, blob, view.search_meaning(blob, query, usize::MAX))
        .into_iter()
        .take(cap)
        .map(|i| NativeHit {
            idx: i,
            chain: Vec::new(),
            matched: String::new(),
        })
        .collect()
}

/// Word entries for one kanji (Words tab): substring index, relevance
/// order, capped. Empty for multi-char input.
pub fn search_middle(
    view: &ArchivedDictIndex,
    blob: &[u8],
    character: char,
    cap: usize,
) -> Vec<usize> {
    if cap == 0 {
        return Vec::new();
    }
    ranked(
        view,
        blob,
        view.search(SearchType::Middle, &character.to_string(), usize::MAX),
    )
    .into_iter()
    .take(cap)
    .collect()
}

pub fn decode(view: &ArchivedDictIndex, blob: &[u8], idx: usize) -> Option<EntryRecord> {
    let frame = view.entry_frame(blob, idx)?;
    match decode_entry(frame) {
        Ok(entry) => Some(entry),
        Err(e) => {
            eprintln!("qtbridge search: entry_at: {e}");
            None
        }
    }
}

// --- shaping (mirrors `gloss::display` policy on native records) ---

/// One pool string by id.
pub fn pool_str(view: &ArchivedDictIndex, id: u32) -> &str {
    view.pool_str(id)
}

/// One blob string behind a postcard ref.
pub fn ref_text<'a>(view: &'a ArchivedDictIndex, at: &StrRef) -> &'a str {
    let (o, l) = (at.offset as usize, at.len as usize);
    std::str::from_utf8(&view.str_blob()[o..o + l]).unwrap_or_default()
}

/// Heading: first kanji form, else first reading.
pub fn heading_of(view: &ArchivedDictIndex, entry: &EntryRecord) -> String {
    entry
        .kanji
        .first()
        .map(|k| pool_str(view, k.keb).to_string())
        .or_else(|| {
            entry
                .readings
                .first()
                .map(|r| pool_str(view, r.reb).to_string())
        })
        .unwrap_or_default()
}

/// Heading preferring the kanji spelling for the matched edge:
/// exact match, then edge-anchored, then first containing, else
/// the default headword.
pub fn prefer_keb(
    view: &ArchivedDictIndex,
    entry: &EntryRecord,
    query: &str,
    mode: SearchMode,
) -> String {
    if !query.is_empty() {
        for k in &entry.kanji {
            let form = pool_str(view, k.keb);
            if form == query {
                return form.to_string();
            }
        }
        let anchored = |f: &str| match mode {
            SearchMode::Prefix => f.starts_with(query),
            SearchMode::Suffix => f.ends_with(query),
            SearchMode::Middle | SearchMode::Exact => false,
        };
        for k in &entry.kanji {
            let form = pool_str(view, k.keb);
            if anchored(form) {
                return form.to_string();
            }
        }
        for k in &entry.kanji {
            let form = pool_str(view, k.keb);
            if form.contains(query) {
                return form.to_string();
            }
        }
    }
    heading_of(view, entry)
}

/// Reading preferring the spelling for the matched edge:
/// exact match, then edge-anchored, then first containing, else
/// the first reading.
pub fn prefer_reb(
    view: &ArchivedDictIndex,
    entry: &EntryRecord,
    query: &str,
    _mode: SearchMode,
) -> String {
    let fallback = entry
        .readings
        .first()
        .map(|r| pool_str(view, r.reb).to_string())
        .unwrap_or_default();
    if !query.is_empty() {
        for r in &entry.readings {
            let form = pool_str(view, r.reb);
            if form.contains(query) {
                return form.to_string();
            }
        }
    }
    fallback
}

/// Flat meaning text: `gloss; gloss | …` (foreign-only senses drop).
pub fn meaning_of(view: &ArchivedDictIndex, entry: &EntryRecord) -> String {
    entry
        .senses
        .iter()
        .filter_map(|sense| {
            let texts: Vec<&str> = sense
                .glosses
                .iter()
                .map(|g| ref_text(view, &g.text))
                .filter(|t| !t.is_empty())
                .collect();
            (!texts.is_empty()).then(|| texts.join("; "))
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

/// Kana-only entry: first sense tagged `uk`.
pub fn is_kana_entry(entry: &EntryRecord) -> bool {
    use dict::gloss::record::SenseDetail;
    entry
        .senses
        .first()
        .and_then(|s| s.detail.as_deref())
        .is_some_and(|detail| match detail {
            SenseDetail::Word { misc, .. } => misc.contains(&Misc::Uk),
            SenseDetail::Name { .. } => false,
        })
}

/// Display reading for the article (Romaji::displayReading
/// parity): the kana setting shows kana, otherwise Hepburn/Kunrei
/// romaji. Kanji passes through untouched, so this is safe to run
/// over mixed text. Headings never go through here — they always
/// show as packed.
pub fn display_reading(text: &str, reading: &crate::settings::Reading) -> String {
    use crate::settings::Reading;
    match reading {
        Reading::Kana => text.to_string(),
        Reading::Hepburn => dict::romaji::to_romaji(text, dict::romaji::RomajiStyle::Hepburn),
        Reading::Kunrei => dict::romaji::to_romaji(text, dict::romaji::RomajiStyle::Kunrei),
    }
}

/// UTF-16 match span for highlight paint (empty query → None).
#[allow(dead_code, reason = "ported helper awaiting QML highlight wiring")]
pub fn match_span(text: &str, query: &str) -> Option<(u32, u32)> {
    if query.is_empty() {
        return None;
    }
    let byte_at = text.find(query)?;
    Some((
        text[..byte_at].encode_utf16().count() as u32,
        query.encode_utf16().count() as u32,
    ))
}
