use super::{is_kana, is_reading_tagset, pos_entity, verb_classes};
use std::collections::{BTreeSet, HashMap};
use std::io::{BufRead, BufReader};
use std::path::Path;

#[derive(Default)]
pub(super) struct Stats {
    pub(super) entries: u64,
    pub(super) skip_pos: u64,
    pub(super) skip_empty: u64,
    pub(super) skip_glossless: u64,
    pub(super) verb_derived: u64,
    pub(super) verb_bare: u64,
    pub(super) backfilled: u64,
    pub(super) emitted: u64,
    pub(super) wordnet_lemmas: u64,
    pub(super) wordnet_synsets: u64,
    pub(super) wordnet_nodef: u64,
    /// (count, first-seen) so ties print in encounter order, like
    /// `Counter.most_common`.
    pub(super) reading_tagsets: HashMap<String, (u64, usize)>,
    pub(super) pos_unmapped: HashMap<String, (u64, usize)>,
    pub(super) seen: usize,
}

impl Stats {
    pub(super) fn bump_map(&mut self, map: &str, key: String) {
        let target = if map == "tag" {
            &mut self.reading_tagsets
        } else {
            &mut self.pos_unmapped
        };
        if let Some(entry) = target.get_mut(&key) {
            entry.0 += 1;
        } else {
            let first = self.seen;
            self.seen += 1;
            target.insert(key, (1, first));
        }
    }

    pub(super) fn top(&self, map: &str, n: usize) -> Vec<(String, u64)> {
        let source = if map == "tag" {
            &self.reading_tagsets
        } else {
            &self.pos_unmapped
        };
        let mut items: Vec<_> = source
            .iter()
            .map(|(k, (c, f))| (k.clone(), *c, *f))
            .collect();
        items.sort_by(|a, b| b.1.cmp(&a.1).then(a.2.cmp(&b.2)));
        items.into_iter().take(n).map(|(k, c, _)| (k, c)).collect()
    }
}

pub(super) struct KaikkiEntry {
    pub(super) word: String,
    pub(super) keb: Vec<String>,
    pub(super) reb: Vec<String>,
    /// (entities, glosses) per sense.
    pub(super) senses: Vec<(Vec<String>, Vec<String>)>,
    pub(super) synonyms: Vec<String>,
}

fn str_list(value: &serde_json::Value) -> Vec<String> {
    match value {
        serde_json::Value::Array(items) => items
            .iter()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect(),
        _ => Vec::new(),
    }
}

#[allow(
    clippy::cognitive_complexity,
    reason = "single-pass extraction over the kaikki JSONL schema"
)]
pub(super) fn parse_kaikki(path: &Path, stats: &mut Stats) -> Result<Vec<KaikkiEntry>, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let reader: Box<dyn BufRead> = if path.extension().is_some_and(|e| e == "gz") {
        Box::new(BufReader::new(flate2::read::GzDecoder::new(
            BufReader::new(file),
        )))
    } else {
        Box::new(BufReader::new(file))
    };
    let mut entries = Vec::new();
    for line in reader.lines() {
        let line = line.map_err(|e| format!("{}: {e}", path.display()))?;
        if line.trim().is_empty() {
            continue;
        }
        let e: serde_json::Value =
            serde_json::from_str(&line).map_err(|e| format!("{}: {e}", path.display()))?;
        if e.get("lang_code").and_then(|v| v.as_str()) != Some("ja") {
            continue;
        }
        let pos = e.get("pos").and_then(|v| v.as_str()).unwrap_or("");
        if pos == "character" || pos == "name" {
            stats.skip_pos += 1;
            continue;
        }
        let word = e
            .get("word")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        if word.is_empty() {
            stats.skip_empty += 1;
            continue;
        }
        let mut keb = Vec::new();
        if !is_kana(&word) {
            keb.push(word.clone());
        }
        let mut reb = Vec::new();
        if is_kana(&word) {
            reb.push(word.clone());
        }
        let mut form_tags: Vec<Vec<String>> = Vec::new();
        if let Some(forms) = e.get("forms").and_then(|v| v.as_array()) {
            for fm in forms {
                let form = fm.get("form").and_then(|v| v.as_str()).unwrap_or("");
                let tags: BTreeSet<String> =
                    str_list(fm.get("tags").unwrap_or(&serde_json::Value::Null))
                        .into_iter()
                        .collect();
                form_tags.push(tags.iter().cloned().collect());
                if form.is_empty() {
                    continue;
                }
                if tags.contains("kanji") && !is_kana(form) {
                    if !keb.contains(&form.to_string()) {
                        keb.push(form.to_string());
                    }
                } else if is_kana(form)
                    && tags.contains("transliteration")
                    && is_reading_tagset(&tags)
                {
                    if !reb.contains(&form.to_string()) {
                        reb.push(form.to_string());
                    }
                } else if is_kana(form) && tags.contains("transliteration") {
                    let mut sorted: Vec<_> = tags.iter().cloned().collect();
                    sorted.sort();
                    let key = if sorted.len() == 1 {
                        format!("('{}',)", sorted[0])
                    } else {
                        format!(
                            "({})",
                            sorted
                                .iter()
                                .map(|t| format!("'{t}'"))
                                .collect::<Vec<_>>()
                                .join(", ")
                        )
                    };
                    stats.bump_map("tag", key);
                }
            }
        }
        let entities: Vec<String>;
        if pos == "verb" {
            let classes = verb_classes(&form_tags);
            if classes.is_empty() {
                stats.verb_bare += 1;
            } else {
                stats.verb_derived += 1;
            }
            entities = classes;
        } else {
            match pos_entity(pos) {
                Some(entity) => entities = vec![entity.to_string()],
                None => {
                    stats.bump_map("pos", if pos.is_empty() { "?" } else { pos }.to_string());
                    entities = Vec::new();
                }
            }
        }
        let mut senses = Vec::new();
        if let Some(list) = e.get("senses").and_then(|v| v.as_array()) {
            for s in list {
                let glosses: Vec<String> = s
                    .get("glosses")
                    .and_then(|v| v.as_array())
                    .map(|items| {
                        items
                            .iter()
                            .filter_map(|g| g.as_str())
                            .filter(|g| !g.trim().is_empty())
                            .map(str::to_string)
                            .collect()
                    })
                    .unwrap_or_default();
                if glosses.is_empty() {
                    continue;
                }
                senses.push((entities.clone(), glosses));
            }
        }
        if senses.is_empty() {
            stats.skip_glossless += 1;
            continue;
        }
        let mut syn_set = BTreeSet::new();
        if let Some(list) = e.get("synonyms").and_then(|v| v.as_array()) {
            for s in list {
                if let Some(w) = s.get("word").and_then(|v| v.as_str())
                    && !w.is_empty()
                    && *w != word
                    && !keb.iter().any(|k| k == w)
                    && !reb.iter().any(|r| r == w)
                {
                    syn_set.insert(w.to_string());
                }
            }
        }
        stats.entries += 1;
        entries.push(KaikkiEntry {
            word,
            keb,
            reb,
            senses,
            synonyms: syn_set.into_iter().collect(),
        });
    }
    Ok(entries)
}
