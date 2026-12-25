//! Full article for one entry as plain data: heading, reading,
//! badges data, ruby spans and shaped senses with their runs. No
//! toolkit types; frontends map it onto their own widgets.

use dict::gloss::{ArchivedDictIndex, EntryRecord};

use crate::search::{
    SearchMode, display_reading, pool_str, prefer_keb, prefer_reb, sense_runs, shaped_senses,
};
use crate::settings::Settings;

/// One sense run (number/tag/gloss/field/link).
#[derive(Clone, Debug)]
pub struct Run {
    pub text: String,
    pub ink: String,
    pub bold: bool,
    pub small: bool,
    pub href: String,
    pub tip: String,
}

#[derive(Clone, Debug)]
pub struct Sense {
    pub n: i32,
    pub glosses: String,
    pub runs: Vec<Run>,
}

/// Heading segment with its furigana (already in the display script).
#[derive(Clone, Debug)]
pub struct RubySpan {
    pub text: String,
    pub ruby: String,
}

#[derive(Clone, Debug, Default)]
pub struct Article {
    pub heading: String,
    pub reading: String,
    pub jlpt: i32,
    pub common: bool,
    pub kanji: Vec<String>,
    pub readings: Vec<String>,
    pub ruby: Vec<RubySpan>,
    pub senses: Vec<Sense>,
}

/// Article for one decoded entry. Reading display (Romaji setting
/// parity): segment in kana space, then transliterate the display
/// strings.
pub fn build(
    view: &ArchivedDictIndex,
    entry: &EntryRecord,
    query: &str,
    mode: SearchMode,
) -> Article {
    let reading_pref = Settings::load().reading;
    let head_raw = prefer_keb(view, entry, query, mode);
    let read_raw = prefer_reb(view, entry, query, mode);
    let senses = shaped_senses(view, entry)
        .iter()
        .map(|s| Sense {
            n: s.n as i32,
            glosses: s.glosses.clone(),
            runs: sense_runs(s)
                .iter()
                .map(|r| Run {
                    text: r.text.clone(),
                    ink: r.ink.to_string(),
                    bold: r.bold,
                    small: r.small,
                    href: r.href.clone(),
                    tip: r.tip.clone(),
                })
                .collect(),
        })
        .collect();
    let ruby = dict::furigana::segment(&head_raw, &read_raw)
        .map(|spans| {
            spans
                .iter()
                .map(|s| RubySpan {
                    text: s.text.clone(),
                    ruby: display_reading(&s.ruby, &reading_pref),
                })
                .collect()
        })
        .unwrap_or_default();
    Article {
        reading: display_reading(&read_raw, &reading_pref),
        heading: head_raw,
        jlpt: entry.jlpt as i32,
        common: is_common(entry),
        kanji: entry.kanji.iter().map(|k| pool_str(view, k.keb).to_string()).collect(),
        readings: entry.readings.iter().map(|r| pool_str(view, r.reb).to_string()).collect(),
        ruby,
        senses,
    }
}

/// Common-word badge (ArticleRuns::isCommonWord parity:
/// news1/news2/ichi1/ichi2 on any kanji/reading element).
fn is_common(entry: &EntryRecord) -> bool {
    use dict::gloss::priority::Priority;
    entry
        .kanji
        .iter()
        .flat_map(|k| k.priorities.iter())
        .chain(entry.readings.iter().flat_map(|r| r.priorities.iter()))
        .any(|p| matches!(p, Priority::News1 | Priority::News2 | Priority::Ichi1 | Priority::Ichi2))
}
