use super::REL_CAP;
use super::kaikki::Stats;
use std::collections::{BTreeSet, HashMap};
use std::io::BufReader;
use std::path::Path;

pub(super) struct WordNet {
    /// lemma -> synset ids (document order, duplicates kept).
    pub(super) lemma_synsets: HashMap<String, Vec<String>>,
    /// synset id -> record.
    pub(super) synsets: HashMap<String, Synset>,
    /// sense id -> lemma (only when the Lemma precedes the Sense).
    pub(super) sense_lemma: HashMap<String, String>,
}

pub(super) struct Synset {
    pub(super) pos: String,
    pub(super) definition: String,
    pub(super) hypernyms: Vec<String>,
    pub(super) members: String,
}

fn attr(e: &quick_xml::events::BytesStart<'_>, key: &str) -> String {
    e.attributes()
        .flatten()
        .find_map(|a| {
            if a.key.as_ref() == key {
                a.normalized_value(quick_xml::XmlVersion::Explicit1_0)
                    .ok()
                    .map(|s| s.into_owned())
            } else {
                None
            }
        })
        .unwrap_or_default()
}

/// Entity refs (`&amp;`, …) expand like the reference importer —
/// predefined XML entities resolve, anything else stays literal
/// (the reference would crash; these fields never carry custom
/// entities in practice).
fn push_ref(out: &mut String, e: &quick_xml::events::BytesRef) {
    let name: &str = e;
    let full = if name.starts_with('&') {
        name.to_string()
    } else {
        format!("&{name};")
    };
    match quick_xml::escape::unescape(&full) {
        Ok(s) => out.push_str(&s),
        Err(_) => out.push_str(&full),
    }
}

#[allow(
    clippy::cognitive_complexity,
    reason = "single-pass XML walk over the WordNet dump schema"
)]
pub(super) fn parse_wordnet(path: &Path, stats: &mut Stats) -> Result<WordNet, String> {
    use quick_xml::events::Event;
    let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut reader = quick_xml::Reader::from_reader(BufReader::new(file));
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();
    let mut wn = WordNet {
        lemma_synsets: HashMap::new(),
        synsets: HashMap::new(),
        sense_lemma: HashMap::new(),
    };
    let mut lex_lemma: Option<String> = None;
    let mut lex_syns: Vec<String> = Vec::new();
    let mut in_lex = false;
    let mut lex_depth = 0usize;
    let mut depth = 0usize;
    let mut syn_id = String::new();
    let mut syn_pos = String::new();
    let mut syn_def = String::new();
    let mut syn_hypers: Vec<String> = Vec::new();
    let mut syn_members = String::new();
    let mut in_syn = false;
    let mut syn_depth = 0usize;
    let mut in_definition = false;
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                depth += 1;
                match e.name().as_ref() {
                    "LexicalEntry" => {
                        in_lex = true;
                        lex_depth = depth;
                        lex_lemma = None;
                        lex_syns.clear();
                    }
                    "Lemma" if in_lex && depth == lex_depth + 1 => {
                        // Later siblings overwrite, even with an empty
                        // form (document order, like the reference).
                        lex_lemma = Some(attr(&e, "writtenForm"));
                    }
                    "Sense" if in_lex && depth == lex_depth + 1 => {
                        let sid = attr(&e, "id");
                        let syn = attr(&e, "synset");
                        if let Some(lemma) = lex_lemma.as_ref()
                            && !lemma.is_empty()
                            && !sid.is_empty()
                        {
                            wn.sense_lemma.insert(sid.clone(), lemma.clone());
                        }
                        if !syn.is_empty() {
                            lex_syns.push(syn);
                        }
                    }
                    "Synset" => {
                        in_syn = true;
                        syn_depth = depth;
                        syn_id = attr(&e, "id");
                        syn_pos = attr(&e, "partOfSpeech");
                        syn_def.clear();
                        syn_hypers.clear();
                        syn_members = attr(&e, "members");
                    }
                    "Definition" if in_syn && depth == syn_depth + 1 && syn_def.is_empty() => {
                        in_definition = true;
                    }
                    "SynsetRelation"
                        if in_syn
                            && depth == syn_depth + 1
                            && attr(&e, "relType") == "hypernym" =>
                    {
                        let target = attr(&e, "target");
                        if !target.is_empty() {
                            syn_hypers.push(target);
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::Empty(e)) => {
                match e.name().as_ref() {
                    "Lemma" if in_lex && depth == lex_depth => {
                        lex_lemma = Some(attr(&e, "writtenForm"));
                    }
                    "Sense" if in_lex && depth == lex_depth => {
                        let sid = attr(&e, "id");
                        let syn = attr(&e, "synset");
                        if let Some(lemma) = lex_lemma.as_ref()
                            && !lemma.is_empty()
                            && !sid.is_empty()
                        {
                            wn.sense_lemma.insert(sid.clone(), lemma.clone());
                        }
                        if !syn.is_empty() {
                            lex_syns.push(syn);
                        }
                    }
                    "SynsetRelation" if in_syn && depth == syn_depth => {
                        if attr(&e, "relType") == "hypernym" {
                            let target = attr(&e, "target");
                            if !target.is_empty() {
                                syn_hypers.push(target);
                            }
                        }
                    }
                    "Synset" => {
                        // Empty-element synsets still count: record
                        // the bare attrs.
                        wn.synsets.insert(
                            attr(&e, "id"),
                            Synset {
                                pos: attr(&e, "partOfSpeech"),
                                definition: String::new(),
                                hypernyms: Vec::new(),
                                members: attr(&e, "members"),
                            },
                        );
                    }
                    _ => {}
                }
            }
            Ok(Event::Text(e)) => {
                if in_definition {
                    syn_def.push_str(e.as_ref());
                }
            }
            Ok(Event::GeneralRef(e)) => {
                if in_definition {
                    push_ref(&mut syn_def, &e);
                }
            }
            Ok(Event::End(e)) => {
                match e.name().as_ref() {
                    "Definition" => in_definition = false,
                    "LexicalEntry" if in_lex && depth == lex_depth => {
                        if let Some(lemma) = lex_lemma.take()
                            && !lemma.is_empty()
                        {
                            for syn in lex_syns.drain(..) {
                                wn.lemma_synsets.entry(lemma.clone()).or_default().push(syn);
                            }
                        }
                        lex_syns.clear();
                        in_lex = false;
                    }
                    "Synset" if in_syn && depth == syn_depth => {
                        wn.synsets.insert(
                            std::mem::take(&mut syn_id),
                            Synset {
                                pos: std::mem::take(&mut syn_pos),
                                definition: std::mem::take(&mut syn_def),
                                hypernyms: std::mem::take(&mut syn_hypers),
                                members: std::mem::take(&mut syn_members),
                            },
                        );
                        in_syn = false;
                    }
                    _ => {}
                }
                depth = depth.saturating_sub(1);
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(format!("{}: {e}", path.display())),
            _ => {}
        }
        buf.clear();
    }
    stats.wordnet_lemmas = wn.lemma_synsets.len() as u64;
    stats.wordnet_synsets = wn.synsets.len() as u64;
    Ok(wn)
}

pub(super) fn related(
    wn: &WordNet,
    syn_members: &HashMap<String, Vec<String>>,
    headword: &str,
    own: &[String],
    synonym: bool,
) -> Vec<String> {
    let mut out = BTreeSet::new();
    for sid in own {
        if synonym {
            if let Some(members) = syn_members.get(sid) {
                out.extend(members.iter().cloned());
            }
        } else if let Some(syn) = wn.synsets.get(sid) {
            for target in &syn.hypernyms {
                if let Some(members) = syn_members.get(target) {
                    out.extend(members.iter().cloned());
                }
            }
        }
    }
    out.remove(headword);
    out.into_iter().take(REL_CAP).collect()
}
