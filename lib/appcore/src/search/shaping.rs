//! Sense shaping for the article pane (mirrors `gloss::display`
//! policy on native records).

use dict::gloss::misc::Misc;
use dict::gloss::{ArchivedDictIndex, EntryRecord};

use super::ref_text;

fn abbreviate(label: &str) -> &str {
    match label.strip_prefix('&') {
        Some(rest) => rest.strip_suffix(';').unwrap_or(label),
        None => label,
    }
}

/// One sense shaped for the article pane (zkanji-style runs).
pub struct ShapedSense {
    pub n: u32,
    pub pos: Vec<(String, String)>,
    pub field: Vec<(String, String)>,
    /// Raw misc labels + tips (`uk` arrives as `kana`, like the
    /// Widgets run — rendering decides the pen).
    pub misc: Vec<(String, String)>,
    pub glosses: String,
    pub xref: Vec<String>,
    pub ant: Vec<String>,
    pub info: Vec<String>,
    pub uk: bool,
    /// Staged restrictions (`stagk` + `stagr`, resolved).
    pub restrictions: Vec<String>,
    /// Loanword sources (`lang`, text), resolved.
    pub sources: Vec<(Option<String>, String)>,
}

fn push_tag(out: &mut Vec<(String, String)>, label: &str, tip: &str) {
    let badge = abbreviate(label);
    if badge.is_empty() || out.iter().any(|(l, _)| l == badge) {
        return;
    }
    out.push((badge.to_string(), tip.to_string()));
}

/// Every content sense (glosses or info), 1-based numbering.
pub fn shaped_senses(view: &ArchivedDictIndex, entry: &EntryRecord) -> Vec<ShapedSense> {
    use dict::gloss::record::SenseDetail;
    entry
        .senses
        .iter()
        .enumerate()
        .filter_map(|(n, sense)| {
            let gloss = sense
                .glosses
                .iter()
                .map(|g| ref_text(view, &g.text))
                .filter(|t| !t.is_empty())
                .collect::<Vec<_>>()
                .join("; ");
            let extras = sense.extras.as_deref();
            let info: Vec<String> = extras
                .map(|e| {
                    e.info
                        .iter()
                        .map(|r| ref_text(view, r).to_string())
                        .collect()
                })
                .unwrap_or_default();
            if gloss.is_empty() && info.is_empty() {
                return None;
            }
            let mut shaped = ShapedSense {
                n: n as u32 + 1,
                pos: Vec::new(),
                field: Vec::new(),
                misc: Vec::new(),
                glosses: gloss,
                xref: extras
                    .map(|e| {
                        e.xref
                            .iter()
                            .map(|r| ref_text(view, r).to_string())
                            .collect()
                    })
                    .unwrap_or_default(),
                ant: extras
                    .map(|e| {
                        e.ant
                            .iter()
                            .map(|r| ref_text(view, r).to_string())
                            .collect()
                    })
                    .unwrap_or_default(),
                info,
                uk: false,
                restrictions: sense
                    .stagk()
                    .iter()
                    .chain(sense.stagr().iter())
                    .map(|r| ref_text(view, r).to_string())
                    .collect(),
                sources: extras
                    .map(|e| {
                        e.sources
                            .iter()
                            .map(|s| {
                                (
                                    s.lang.map(|l| ref_text(view, &l).to_string()),
                                    ref_text(view, &s.text).to_string(),
                                )
                            })
                            .collect()
                    })
                    .unwrap_or_default(),
            };
            match sense.detail.as_deref() {
                Some(SenseDetail::Word { pos, field, misc }) => {
                    for tag in pos {
                        push_tag(&mut shaped.pos, tag.entity(), tag.description());
                    }
                    for tag in field {
                        push_tag(&mut shaped.field, tag.entity(), tag.description());
                    }
                    for tag in misc {
                        // `uk` reads as red `kana` downstream (Widgets
                        // run parity); every other tag keeps its raw
                        // label and the pen follows at render time.
                        if *tag == Misc::Uk {
                            shaped
                                .misc
                                .push((String::from("kana"), tag.description().to_string()));
                        } else {
                            push_tag(&mut shaped.misc, tag.entity(), tag.description());
                        }
                    }
                    shaped.uk = misc.contains(&Misc::Uk);
                }
                Some(SenseDetail::Name { name_types }) => {
                    for tag in name_types {
                        push_tag(&mut shaped.pos, tag.entity(), tag.description());
                    }
                }
                None => {}
            }
            Some(shaped)
        })
        .collect()
}

/// One article run (Widgets `RunLabel::Run` parity): text with an
/// ink name, style flags, an optional lookup query (empty = plain
/// text) and a hover tip (empty = no tip).
pub struct ArticleRun {
    pub text: String,
    pub ink: &'static str,
    pub bold: bool,
    pub small: bool,
    pub href: String,
    pub tip: String,
}

fn run(
    text: String,
    ink: &'static str,
    bold: bool,
    small: bool,
    href: String,
    tip: String,
) -> ArticleRun {
    ArticleRun {
        text,
        ink,
        bold,
        small,
        href,
        tip,
    }
}

fn push_runs(
    out: &mut Vec<ArticleRun>,
    pairs: &[(String, String)],
    ink: &'static str,
    trail: &str,
) {
    let last = pairs.len().saturating_sub(1);
    for (i, (label, tip)) in pairs.iter().enumerate() {
        let text = format!("{}{}", label, if i == last { trail } else { ", " });
        out.push(run(text, ink, false, true, String::new(), tip.clone()));
    }
}

/// One sense as zkanji-ordered runs (`ArticleRuns::senseRuns`
/// parity): number, tag runs with tips, gloss, field links, then
/// See also / Antonyms / Only meta lines, notes and sources.
pub fn sense_runs(sense: &ShapedSense) -> Vec<ArticleRun> {
    let mut out = vec![run(
        format!("{}. ", sense.n),
        "body",
        true,
        false,
        String::new(),
        String::new(),
    )];
    // One run per tag (concatenated text identical to the old
    // joined run); each run carries only its own description.
    push_runs(&mut out, &sense.pos, "green", " ");
    for (i, (label, tip)) in sense.misc.iter().enumerate() {
        let last = sense.misc.len() - 1;
        let ink = if label == "kana" { "red" } else { "dim" };
        out.push(run(
            format!("{}{}", label, if i == last { " " } else { ", " }),
            ink,
            false,
            true,
            String::new(),
            tip.clone(),
        ));
    }
    out.push(run(
        sense.glosses.clone(),
        "body",
        false,
        false,
        String::new(),
        String::new(),
    ));
    let field_at = out.len();
    push_runs(&mut out, &sense.field, "link", "");
    // Field tags follow the gloss: keep a space between them.
    if let Some(first) = out.get_mut(field_at).filter(|_| !sense.field.is_empty()) {
        first.text.insert(0, ' ');
    }
    let mut meta = |title: &str, terms: &[String]| {
        if terms.is_empty() {
            return;
        }
        out.push(run(
            format!("\n{title}: "),
            "dim",
            false,
            true,
            String::new(),
            String::new(),
        ));
        for (i, term) in terms.iter().enumerate() {
            if i > 0 {
                out.push(run(
                    String::from(", "),
                    "dim",
                    false,
                    true,
                    String::new(),
                    String::new(),
                ));
            }
            // Meta terms are always links (Widgets parity: the href
            // is the lookup query, display keeps the term verbatim).
            let query = dict::gloss::display::query_for(term);
            if query.is_empty() {
                out.push(run(
                    term.clone(),
                    "dim",
                    false,
                    true,
                    String::new(),
                    String::new(),
                ));
            } else {
                out.push(run(term.clone(), "link", false, true, query, String::new()));
            }
        }
    };
    meta("See also", &sense.xref);
    meta("Antonyms", &sense.ant);
    meta("Only", &sense.restrictions);
    for note in &sense.info {
        out.push(run(
            format!("\n{note}"),
            "dim",
            false,
            true,
            String::new(),
            String::new(),
        ));
    }
    for (lang, text) in &sense.sources {
        let from = match lang {
            Some(l) => format!("\nFrom {l}: {text}"),
            None => format!("\nFrom {text}"),
        };
        out.push(run(from, "dim", false, true, String::new(), String::new()));
    }
    out
}
