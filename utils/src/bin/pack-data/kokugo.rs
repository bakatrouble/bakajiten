//! Kokugo import: kaikki jawiktionary extract plus Japanese WordNet
//! LMF into entry lines shaped exactly like the JMdict parser's
//! `Entry` (plus `synonyms`, `hypernyms`, `source`, which pack-data
//! ignores). Rust port of the retired `utils/kokugo_import.py` —
//! same rules, same audit counters, same deterministic output:
//!
//! - Entries: `lang_code == "ja"` only; `character` (kanjidic2 covers
//!   it) and `name` (JMnedict covers it) skipped.
//! - keb: non-kana headword + non-kana forms tagged `kanji`.
//! - reb: kana headword + kana forms whose tags are a subset of the
//!   reading tag set (conjugations and on-reading variants never
//!   qualify); reb-less entries stay empty here — pack-data fills
//!   them from JMdict (`--jmdict-backfill`) when exactly one reading
//!   exists across all keb.
//! - pos: conservative kaikki→JMdict map, plus verb classes derived
//!   from conjugation tags (row + grade); unmapped kinds omitted,
//!   never fabricated.
//! - WordNet backfills headwords Wiktionary misses (one sense per
//!   synset definition) and attaches synonym/hypernym member words.
//! - Deterministic: entries sorted by headword, ent_seq 1..N,
//!   relation lists sorted and capped at 12.

mod emit;
mod kaikki;
mod wordnet;

use dict::gloss::pos::Pos;
use emit::{WN_POS_N, emit_entry};
use kaikki::{Stats, parse_kaikki};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;
use wordnet::{parse_wordnet, related};

const REL_CAP: usize = 12;

/// kaikki pos -> JMdict entity ref. Verbs derive separately (a bare
/// `&v1;` on a godan verb would be wrong data).
fn pos_entity(pos: &str) -> Option<&'static str> {
    Some(match pos {
        "noun" => "&n;",
        "adj_noun" => "&adj-na;",
        "adj" => "&adj-i;",
        "adv" => "&adv;",
        "pron" => "&pn;",
        "intj" => "&int;",
        "conj" => "&conj;",
        "particle" => "&prt;",
        "prefix" => "&pref;",
        "suffix" => "&suf;",
        "num" => "&num;",
        "counter" => "&ctr;",
        "adnominal" => "&adj-pn;",
        // No &abbr; entity exists — abbreviations pack as nouns.
        "abbrev" => "&n;",
        "phrase" => "&exp;",
        "proverb" => "&exp;",
        _ => return None,
    })
}

fn godan_row(row: char) -> Option<&'static str> {
    Some(match row {
        'k' => "&v5k;",
        'g' => "&v5g;",
        's' => "&v5s;",
        't' => "&v5t;",
        'n' => "&v5n;",
        'b' => "&v5b;",
        'm' => "&v5m;",
        'r' => "&v5r;",
        'w' => "&v5u;",
        _ => return None,
    })
}

fn yodan_row(row: char) -> Option<&'static str> {
    Some(match row {
        'b' => "&v4b;",
        'g' => "&v4g;",
        'h' => "&v4h;",
        'k' => "&v4k;",
        'm' => "&v4m;",
        'r' => "&v4r;",
        's' => "&v4s;",
        't' => "&v4t;",
        _ => return None,
    })
}

fn is_kana(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| ('\u{3040}'..='\u{30ff}').contains(&c) || c == 'ー' || c == '・')
}

fn is_reading_tagset(tags: &BTreeSet<String>) -> bool {
    tags.iter().all(|t| {
        matches!(
            t.as_str(),
            "transliteration"
                | "kun"
                | "ko-kun"
                | "joyo"
                | "hiragana"
                | "katakana"
                | "kana"
                | "canonical"
        )
    })
}

/// JMdict verb classes evidenced by conjugation-form tags. Rows
/// without an entity stay untagged; multiple classes all emit.
fn verb_classes(forms: &[Vec<String>]) -> Vec<String> {
    let mut tags = BTreeSet::new();
    let mut rows = BTreeSet::new();
    for form_tags in forms {
        for t in form_tags {
            tags.insert(t.clone());
            if let Some(row) = t.strip_suffix("-row").and_then(|r| r.chars().next()) {
                rows.insert(row);
            }
        }
    }
    let mut out = BTreeSet::new();
    if tags.contains("ichidan") {
        // Modern ichidan governs; co-listed historical forms are
        // never v2 classes.
        out.insert("&v1;".to_string());
    }
    if tags.contains("irregular") {
        for (row, entity) in [('s', "&vs;"), ('k', "&vk;"), ('z', "&vz;")] {
            if rows.contains(&row) {
                out.insert(entity.to_string());
            }
        }
    }
    if tags.contains("godan") {
        for r in &rows {
            if let Some(entity) = godan_row(*r) {
                out.insert(entity.to_string());
            }
        }
    }
    if tags.contains("yodan") && !tags.contains("ichidan") {
        for r in &rows {
            if let Some(entity) = yodan_row(*r) {
                out.insert(entity.to_string());
            }
        }
    }
    out.into_iter().collect()
}

fn js(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| String::from("\"\""))
}

/// Merged dictionary entry: Wiktionary and WordNet passes append
/// here, readings backfilled downstream at pack time.
struct Merged {
    word: String,
    keb: Vec<String>,
    reb: Vec<String>,
    senses: Vec<(Vec<String>, Vec<String>)>,
    syn: Vec<String>,
    hyp: Vec<String>,
    source: &'static str,
}

#[allow(
    clippy::too_many_arguments,
    reason = "pre-existing signature; see STYLE.md baseline"
)]
#[allow(
    clippy::cognitive_complexity,
    reason = "two-pass merge pipeline over kaikki + WordNet entries"
)]
pub fn run(kaikki: &Path, wordnet: &Path) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut stats = Stats::default();
    // Pass 1: Wiktionary.
    let mut merged: Vec<Merged> = Vec::new();
    let mut headwords = HashSet::new();
    for e in parse_kaikki(kaikki, &mut stats).map_err(|e| e.to_string())? {
        headwords.insert(e.word.clone());
        headwords.extend(e.keb.iter().cloned());
        headwords.extend(e.reb.iter().cloned());
        merged.push(Merged {
            word: e.word,
            keb: e.keb,
            reb: e.reb,
            senses: e.senses,
            syn: e.synonyms,
            hyp: Vec::new(),
            source: "wiktionary",
        });
    }
    // Pass 2: WordNet (definitions, members, relations).
    let wn = parse_wordnet(wordnet, &mut stats).map_err(|e| e.to_string())?;
    // Member sense-ids look like "synset-wNNNNN"; match by suffix.
    let mut by_suffix: HashMap<String, Vec<String>> = HashMap::new();
    let mut sense_ids: Vec<_> = wn.sense_lemma.keys().cloned().collect();
    sense_ids.sort();
    for sid in sense_ids {
        let suffix = sid
            .rsplit_once('-')
            .map(|(_, s)| s)
            .unwrap_or(&sid)
            .to_string();
        // Insertion order follows sorted sense ids; only membership
        // is consumed downstream, so any order works.
        by_suffix
            .entry(suffix)
            .or_default()
            .push(wn.sense_lemma[&sid].clone());
    }
    let mut syn_members: HashMap<String, Vec<String>> = HashMap::new();
    let mut syn_ids: Vec<_> = wn.synsets.keys().cloned().collect();
    syn_ids.sort();
    for sid in syn_ids {
        let syn = &wn.synsets[&sid];
        let mut members = BTreeSet::new();
        for mid in syn.members.split_whitespace() {
            let suffix = mid.rsplit_once('-').map(|(_, s)| s).unwrap_or(mid);
            if let Some(lemmas) = by_suffix.get(suffix) {
                members.extend(lemmas.iter().cloned());
            }
        }
        syn_members.insert(sid.clone(), members.into_iter().collect());
    }
    // Attach relations to Wiktionary entries; backfill missing lemmas.
    for m in &mut merged {
        let mut keys = BTreeSet::from([m.word.clone()]);
        keys.extend(m.keb.iter().cloned());
        keys.extend(m.reb.iter().cloned());
        let mut own = BTreeSet::new();
        for key in &keys {
            if let Some(syns) = wn.lemma_synsets.get(key) {
                own.extend(syns.iter().cloned());
            }
        }
        let own: Vec<_> = own.into_iter().collect();
        let mut syn_set: BTreeSet<String> = m.syn.iter().cloned().collect();
        syn_set.extend(related(&wn, &syn_members, &m.word, &own, true));
        syn_set.retain(|s| !keys.contains(s));
        m.syn = syn_set.into_iter().take(REL_CAP).collect();
        m.hyp = related(&wn, &syn_members, &m.word, &own, false)
            .into_iter()
            .filter(|h| !keys.contains(h))
            .collect();
    }
    let mut lemmas: Vec<_> = wn.lemma_synsets.keys().cloned().collect();
    lemmas.sort();
    for lemma in lemmas {
        if headwords.contains(&lemma) {
            continue;
        }
        let syns: BTreeSet<_> = wn.lemma_synsets[&lemma].iter().collect();
        let mut senses = Vec::new();
        for sid in syns {
            let Some(syn) = wn.synsets.get(sid) else {
                continue;
            };
            if syn.definition.is_empty() {
                continue;
            }
            let entities = if syn.pos == "n" {
                vec![WN_POS_N.to_string()]
            } else {
                Vec::new()
            };
            senses.push((entities, vec![syn.definition.clone()]));
        }
        if senses.is_empty() {
            stats.wordnet_nodef += 1;
            continue;
        }
        let (keb, reb) = if is_kana(&lemma) {
            (Vec::new(), vec![lemma.clone()])
        } else {
            (vec![lemma.clone()], Vec::new())
        };
        let own: Vec<_> = wn.lemma_synsets[&lemma]
            .iter()
            .cloned()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let syn = related(&wn, &syn_members, &lemma, &own, true);
        let hyp = related(&wn, &syn_members, &lemma, &own, false);
        merged.push(Merged {
            word: lemma,
            keb,
            reb,
            senses,
            syn,
            hyp,
            source: "wordnet",
        });
        stats.backfilled += 1;
    }
    // Deterministic order; ent_seq assigned 1..N.
    merged.sort_by(|a, b| a.word.cmp(&b.word));
    let mut lines = Vec::with_capacity(merged.len());
    for (i, m) in merged.iter().enumerate() {
        // Self-checks: schema keys are constructed, senses and glosses
        // filtered non-empty above, ent_seq assigned 1..N here.
        assert!(!m.senses.is_empty());
        for (entities, glosses) in &m.senses {
            for p in entities {
                assert!(Pos::from_entity(p).is_some(), "unknown pos {p}");
            }
            assert!(glosses.iter().any(|g| !g.trim().is_empty()));
        }
        lines.push(emit_entry(i + 1, m));
    }
    stats.emitted = merged.len() as u64;
    assert_eq!(stats.emitted as usize, merged.len());

    println!(
        "entries={} backfilled={} emitted={}",
        stats.entries,
        stats.backfilled,
        merged.len()
    );
    println!(
        "skip pos={} glossless={} empty={} wordnet_nodef={}",
        stats.skip_pos, stats.skip_glossless, stats.skip_empty, stats.wordnet_nodef
    );
    let unmapped = stats.top("pos", 10);
    println!(
        "pos unmapped: {{{}}}",
        unmapped
            .iter()
            .map(|(k, c)| format!("'{k}': {c}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    println!(
        "verbs derived: {} bare: {}",
        stats.verb_derived, stats.verb_bare
    );
    let tagsets = stats.top("tag", 8);
    println!(
        "kana forms dropped by tagset: {{{}}}",
        tagsets
            .iter()
            .map(|(k, c)| format!("{k}: {c}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    println!(
        "wordnet lemmas={} synsets={}",
        stats.wordnet_lemmas, stats.wordnet_synsets
    );
    println!("check: schema + entity refs + gloss presence + ent_seq 1..N — OK");
    Ok(lines)
}
