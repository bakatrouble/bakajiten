//! Dictionary search and read methods: tiered search, the
//! deinflection passthrough, and on-demand entry
//! materialization for the handle defined in the parent
//! module (its constructors stay there).

use crate::ffi::records::{Deinflection, DictEntry, SearchHit, SearchMode};
use crate::gloss::search::{ArchivedDictionaryFile, SearchType};
use crate::gloss::{ArchivedDictIndex, decode_entry, deinflect, entry_classes, sort_hits};

use super::{Dictionary, index_bytes, single_char};

#[uniffi::export]
impl Dictionary {
    /// Japanese key lookup: prefix/suffix edge, substring when
    /// `mode` is `Middle`, exact forms only when `Exact` (no
    /// deinflection, no partials). Record indices in file order,
    /// `cap` total. Empty query or `cap = 0` returns empty.
    pub fn search(&self, query: String, mode: SearchMode, cap: u32) -> Vec<DictEntry> {
        self.search_indices(query, mode, cap)
            .into_iter()
            .filter_map(|h| self.entry_at(h.idx))
            .collect()
    }

    /// Word entries for one kanji (the kanji dialog's Words
    /// tab), most relevant first, capped. Words only. Runs the
    /// substring index (`Middle` tier + relevance rank) instead of
    /// the old keb linear scan: single-kanji queries carry no
    /// trigrams, so short queries fall back to a bounded scan
    /// inside `Middle` — same result set for kanji (readings are
    /// kana and never contain one), ranked order instead of raw
    /// frequency. Readings count now (all keys, not keb only);
    /// empty and multi-char inputs miss.
    pub fn search_middle(&self, character: String, cap: u32) -> Vec<DictEntry> {
        let Some(ch) = single_char(&character) else {
            return Vec::new();
        };
        if cap == 0 {
            return Vec::new();
        }
        let bytes = self.bytes.as_slice();
        let Some((rkyv_bytes, blob)) = crate::gloss::sections_unchecked(bytes) else {
            return Vec::new();
        };
        // SAFETY: same contract as [`Dictionary::view`].
        let index: &ArchivedDictIndex = unsafe { rkyv::access_unchecked(rkyv_bytes) };
        let hits = index.search(
            crate::gloss::SearchType::Middle,
            &ch.to_string(),
            usize::MAX,
        );
        ranked(index, blob, hits)
            .into_iter()
            .take(cap as usize)
            .filter_map(|idx| self.entry_at(idx as u32))
            .collect()
    }

    /// Index-only lookup behind [`Dictionary::search`]: file flag plus    /// record index per hit, no entry contents. Backs on-demand row
    /// materialization (the table holds these, converting rows as
    /// they scroll into view). Tiered (§7): exact dictionary-form
    /// matches and class-verified deinflected hits share ONE
    /// frequency bucket per file (frequency primary, relevance
    /// order within equal frequencies; exact wins shared records
    /// and keeps its empty chain), then edge-partial leftovers.
    /// `cap` total.
    pub fn search_indices(&self, query: String, mode: SearchMode, cap: u32) -> Vec<SearchHit> {
        if query.is_empty() || cap == 0 {
            return Vec::new();
        }
        let cap = cap as usize;
        let bytes = self.bytes.as_slice();
        let view = self.view();
        let blob = crate::gloss::sections_unchecked(bytes)
            .map(|(_, blob)| blob)
            .unwrap_or_default();
        let mut out = Vec::new();
        let mut tiered: std::collections::HashSet<usize> = std::collections::HashSet::new();
        // Deinflected candidates (uncapped — the tier below caps
        // after merging). Exact mode skips them (exact forms only).
        let deinflected = if mode == SearchMode::Exact {
            Vec::new()
        } else {
            self.deinflected(&query, usize::MAX)
        };
        // Tier 1: exact + deinflected in one frequency bucket. Runs
        // in both modes — exact forms are edge-independent, and so
        // are dictionary-form candidates.
        let exact: std::collections::HashSet<usize> =
            view.exact(&query, usize::MAX).into_iter().collect();
        let mut chains: std::collections::HashMap<usize, Vec<String>> =
            std::collections::HashMap::new();
        let mut surfaces: std::collections::HashMap<usize, String> =
            std::collections::HashMap::new();
        for (idx, chain, matched) in &deinflected {
            if exact.contains(&(*idx as usize)) {
                continue;
            }
            chains.insert(*idx as usize, chain.clone());
            surfaces.insert(*idx as usize, matched.clone());
        }
        let mut combined: Vec<usize> = exact.into_iter().chain(chains.keys().copied()).collect();
        sort_hits(view, blob, &mut combined);
        // Stable: frequency primary, relevance order within
        // equal frequencies.
        combined.sort_by_key(|&i| {
            std::cmp::Reverse(if i < view.freqs.len() {
                view.freqs[i].to_native()
            } else {
                0
            })
        });
        for i in combined.into_iter().take(cap) {
            tiered.insert(i);
            out.push(SearchHit {
                idx: i as u32,
                chain: chains.remove(&i).unwrap_or_default(),
                matched: surfaces.remove(&i).unwrap_or_default(),
            });
        }
        // Tier 2: edge-partial leftovers (ranked hits minus the Tier 1
        // set — exact keys always prefix-match too). Exact mode has
        // no Tier 2 (exact forms only).
        if mode != SearchMode::Exact {
            let edge = match mode {
                SearchMode::Prefix => SearchType::Prefix,
                SearchMode::Suffix => SearchType::Suffix,
                SearchMode::Middle => SearchType::Middle,
                SearchMode::Exact => unreachable!("guarded above"),
            };
            let partial = ranked(view, blob, view.search(edge, &query, usize::MAX));
            for i in partial {
                if out.len() >= cap {
                    break;
                }
                if tiered.insert(i) {
                    out.push(SearchHit {
                        idx: i as u32,
                        chain: Vec::new(),
                        matched: String::new(),
                    });
                }
            }
        }
        out
    }

    /// English gloss substring lookup (the UI's meaning mode):
    /// normalized casefolded substring, `cap` total,
    /// relevance-ranked. No deinflection (English input) and no
    /// edge modes — substring only. Empty query or `cap = 0`
    /// returns empty. Hits carry empty chains (never tinted) and
    /// empty surfaces (the table highlights the query itself,
    /// which the gloss contains).
    pub fn search_meaning_indices(&self, query: String, cap: u32) -> Vec<SearchHit> {
        if query.is_empty() || cap == 0 {
            return Vec::new();
        }
        let cap = cap as usize;
        let bytes = self.bytes.as_slice();
        let view = self.view();
        let blob = crate::gloss::sections_unchecked(bytes)
            .map(|(_, blob)| blob)
            .unwrap_or_default();
        ranked(view, blob, view.search_meaning(blob, &query, usize::MAX))
            .into_iter()
            .take(cap)
            .map(|i| SearchHit {
                idx: i as u32,
                chain: Vec::new(),
                matched: String::new(),
            })
            .collect()
    }

    /// Conjugated-form candidates for `query`: dictionary-form
    /// surfaces with reason chains, shallowest first. No dictionary
    /// verification here — the "did you mean" path from §8; see
    /// [`Dictionary::search_indices`] for class-verified hits.
    pub fn deinflect(&self, query: String) -> Vec<Deinflection> {
        deinflect(&query)
            .into_iter()
            .map(|c| Deinflection {
                surface: c.surface,
                chain: c.chain.into_iter().map(str::to_string).collect(),
            })
            .collect()
    }

    /// Record count.
    pub fn count(&self) -> u64 {
        self.view().len() as u64
    }

    /// One entry's contents on demand: `idx` is a record index from
    /// [`Dictionary::search`]. `None` for out-of-range indices or
    /// corrupt frames (logged, never unwound through paint). The
    /// table model calls this per visible row instead of
    /// materializing every hit up front.
    pub fn entry_at(&self, idx: u32) -> Option<DictEntry> {
        let bytes = self.bytes.as_slice();
        let (rkyv_bytes, blob) = crate::gloss::sections_unchecked(bytes)?;
        // SAFETY: same contract as [`Dictionary::view`], plus an exact-length
        // header check at load (offsets cannot overrun).
        let index: &ArchivedDictIndex = unsafe { rkyv::access_unchecked(rkyv_bytes) };
        let frame = index.entry_frame(blob, idx as usize)?;
        match decode_entry(frame) {
            Ok(entry) => Some(DictEntry::from_native(
                &entry,
                &index.pool,
                &index.str_blob,
                self.names,
            )),
            Err(e) => {
                // Corrupt frame means a bad pack, not a bad query.
                eprintln!("Dictionary::entry_at: {e}");
                None
            }
        }
    }
}

impl Dictionary {
    /// Borrowed index (unchecked: header-checked at load, own
    /// pack output, storage owned and immutable — see module docs).
    fn view(&self) -> &ArchivedDictIndex {
        // SAFETY: same contract as `KanjiDictionary::view`.
        unsafe { rkyv::access_unchecked(index_bytes(self.bytes.as_slice())) }
    }

    /// Class-verified deinflected hits: `(file flag, record index,
    /// reason chain, candidate surface)` in BFS order (shallowest chains first),
    /// capped. Each candidate surface exact-lookups its file; hits
    /// survive when the entry's `pos` classes intersect the
    /// candidate's claims (empty claims = any entry — transparent
    /// chains carry no class info).
    fn deinflected(&self, query: &str, cap: usize) -> Vec<(u32, Vec<String>, String)> {
        let mut out = Vec::new();
        // BFS order (shallowest chains first) — mirrors the direct
        // phase.
        let candidates = deinflect(query);
        let bytes = self.bytes.as_slice();
        let view = self.view();
        let blob = crate::gloss::sections_unchecked(bytes)
            .map(|(_, blob)| blob)
            .unwrap_or_default();
        for candidate in &candidates {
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
                    out.push((idx as u32, chain.clone(), matched.clone()));
                }
                if out.len() >= cap {
                    return out;
                }
            }
        }
        out
    }
}

/// Trait hits in relevance order with duplicates removed.
/// Matching and verification live in the trait; ranking (`sort_hits`:
/// zkanji relevance over stored frequencies) lives here. Callers cap
/// after tier filtering so filtered hits eat no cap slots.
fn ranked(view: &ArchivedDictIndex, blob: &[u8], hits: Vec<usize>) -> Vec<usize> {
    let mut hits = hits;
    sort_hits(view, blob, &mut hits);
    // Dedup after ranking (equal records sort adjacently).
    hits.dedup();
    hits
}
