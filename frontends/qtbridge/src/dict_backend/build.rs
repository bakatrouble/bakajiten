//! Pure helpers behind the dictionary backend slots: search
//! execution, per-cell text, article shaping, and IME glue.
//! Split out of the `#[qobject]` backend so slot bodies stay thin
//! wrappers over the store lock + decode.

use std::cell::RefCell;
use std::rc::Rc;

use dict::gloss::{ArchivedDictIndex, EntryRecord};

use crate::search::{
    SearchMode, display_reading, meaning_of, pool_str, prefer_keb, prefer_reb, search_japanese,
    search_meaning, sense_runs, shaped_senses,
};
use crate::settings::Settings as Stored;
use crate::store::store;

use super::ResultRow;
use super::article::Article;
use super::ime_result::ImeResult;
use super::ruby_span::RubySpan;
use super::run::Run;
use super::sense::Sense;

pub(super) fn scope_name(index: i32) -> &'static str {
    match index.clamp(0, 2) {
        0 => "English",
        1 => "Names",
        _ => "Kokugo",
    }
}

pub(super) fn mode_of(prefix_on: bool, suffix_on: bool) -> SearchMode {
    match (prefix_on, suffix_on) {
        (true, true) => SearchMode::Middle,
        (false, true) => SearchMode::Suffix,
        (true, false) => SearchMode::Prefix,
        (false, false) => SearchMode::Exact,
    }
}

/// One search run: hit rows plus the status line for them (empty
/// query reports the loaded scope size, a missing dictionary the
/// fetch prompt). The timer covers the search calls only, like
/// the slot it was split from.
pub(super) fn execute_search(
    scope_index: i32,
    japanese: bool,
    prefix_on: bool,
    suffix_on: bool,
    query: &str,
) -> (Vec<ResultRow>, String) {
    let dict = store()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .scope(scope_index.clamp(0, 2) as usize);
    let Some(dict) = dict else {
        return (
            Vec::new(),
            "Dictionary not loaded — open Dictionaries… to fetch it.".to_string(),
        );
    };
    if query.is_empty() {
        let n = dict.count();
        return (
            Vec::new(),
            format!("{n} entries · {}", scope_name(scope_index)),
        );
    }
    let started = std::time::Instant::now();
    let rows = search_rows(
        dict.view(),
        dict.blob(),
        query,
        japanese,
        mode_of(prefix_on, suffix_on),
    );
    let ms = started.elapsed().as_secs_f64() * 1000.0;
    let n = rows.len();
    let status = if n == 1 {
        format!("1 hit · {ms:.1} ms")
    } else {
        format!("{n} hits · {ms:.1} ms")
    };
    (rows, status)
}

fn search_rows(
    view: &ArchivedDictIndex,
    blob: &[u8],
    query: &str,
    japanese: bool,
    mode: SearchMode,
) -> Vec<ResultRow> {
    if japanese {
        search_japanese(view, blob, query, mode, u32::MAX as usize)
            .into_iter()
            .map(|hit| ResultRow {
                idx: hit.idx as i32,
                deinflected: !hit.chain.is_empty(),
                inflection: hit.chain.join(", "),
                matched: hit.matched.clone(),
            })
            .collect()
    } else {
        search_meaning(view, blob, query, u32::MAX as usize)
            .into_iter()
            .map(|hit| ResultRow {
                idx: hit.idx as i32,
                deinflected: false,
                inflection: String::new(),
                matched: String::new(),
            })
            .collect()
    }
}

/// Query text for one submit: `None` while a romaji tail is still
/// pending in Japanese mode (the settling keystroke resubmits),
/// the kana conversion in Japanese mode, verbatim otherwise.
pub(super) fn search_query(raw: &str, japanese: bool) -> Option<String> {
    if japanese && dict::kana::convert::has_pending_tail(raw) {
        return None;
    }
    Some(if japanese {
        dict::kana::convert::to_kana(raw)
    } else {
        raw.to_string()
    })
}

/// Plain cell text for window-level kanji hover: heading, reading,
/// or joined glosses. Heading/reading follow the display script
/// option like the article.
pub(super) fn cell_text(
    view: &ArchivedDictIndex,
    entry: &EntryRecord,
    query: &str,
    mode: SearchMode,
    col: i32,
) -> String {
    let pref = Stored::load().reading;
    match col {
        1 => display_reading(&prefer_reb(view, entry, query, mode), &pref),
        2 => meaning_of(view, entry),
        _ => prefer_keb(view, entry, query, mode).to_string(),
    }
}

/// Full article QObject for one decoded entry (right pane renders
/// it). Reading display (Romaji setting parity): segment in kana
/// space, then transliterate the display strings.
pub(super) fn article_rc(
    view: &ArchivedDictIndex,
    entry: &EntryRecord,
    query: &str,
    mode: SearchMode,
) -> Rc<RefCell<Article>> {
    let reading_pref = Stored::load().reading;
    let head_raw = prefer_keb(view, entry, query, mode);
    let read_raw = prefer_reb(view, entry, query, mode);
    let senses: Vec<Rc<RefCell<Sense>>> = shaped_senses(view, entry)
        .iter()
        .map(|s| {
            let runs = sense_runs(s)
                .iter()
                .map(|r| {
                    Rc::new(RefCell::new(Run::new(
                        r.text.clone(),
                        r.ink.to_string(),
                        r.bold,
                        r.small,
                        r.href.clone(),
                        r.tip.clone(),
                    )))
                })
                .collect();
            Rc::new(RefCell::new(Sense::new(
                s.n as i32,
                s.glosses.clone(),
                runs,
            )))
        })
        .collect();
    let ruby: Vec<Rc<RefCell<RubySpan>>> = dict::furigana::segment(&head_raw, &read_raw)
        .map(|spans| {
            spans
                .iter()
                .map(|s| {
                    Rc::new(RefCell::new(RubySpan::new(
                        s.text.clone(),
                        display_reading(&s.ruby, &reading_pref),
                    )))
                })
                .collect()
        })
        .unwrap_or_default();
    let kanji: Vec<String> = entry
        .kanji
        .iter()
        .map(|k| pool_str(view, k.keb).to_string())
        .collect();
    let readings: Vec<String> = entry
        .readings
        .iter()
        .map(|r| pool_str(view, r.reb).to_string())
        .collect();
    // Common-word badge (ArticleRuns::isCommonWord parity:
    // news1/news2/ichi1/ichi2 on any kanji/reading element).
    let common = entry
        .kanji
        .iter()
        .flat_map(|k| k.priorities.iter())
        .chain(entry.readings.iter().flat_map(|r| r.priorities.iter()))
        .any(|p| {
            matches!(
                p,
                dict::gloss::priority::Priority::News1
                    | dict::gloss::priority::Priority::News2
                    | dict::gloss::priority::Priority::Ichi1
                    | dict::gloss::priority::Priority::Ichi2
            )
        });
    Rc::new(RefCell::new(Article::new(
        head_raw.clone(),
        display_reading(&read_raw, &reading_pref),
        entry.jlpt as i32,
        common,
        kanji,
        readings,
        ruby,
        senses,
    )))
}

pub(super) fn ime_key_rc(text: &str, cursor: usize, key: &str) -> Rc<RefCell<ImeResult>> {
    Rc::new(RefCell::new(ImeResult::new(&crate::ime::type_key(
        text, cursor, key,
    ))))
}

pub(super) fn ime_replace_rc(
    text: &str,
    start: usize,
    end: usize,
    cursor: usize,
    key: &str,
) -> Rc<RefCell<ImeResult>> {
    Rc::new(RefCell::new(ImeResult::new(
        &crate::ime::replace_selection(text, start, end, cursor, key),
    )))
}

pub(super) fn pending_at(text: &str, cursor: usize) -> bool {
    let units: Vec<u16> = text.encode_utf16().collect();
    crate::ime::pending_at(&units, cursor)
}
