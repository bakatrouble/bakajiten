//! Search execution shared by the frontends: scope names, the
//! prefix/suffix mode, the query text for one submit and one search
//! run (hit rows plus the status line). No toolkit types.

use dict::gloss::ArchivedDictIndex;

use crate::search::{SearchMode, search_japanese, search_meaning};
use crate::store::store;

/// One hit row: record index, the deinflection chain text and the
/// matched surface (empty for direct hits).
#[derive(Clone, Debug, Default)]
pub struct Row {
    pub idx: usize,
    pub deinflected: bool,
    pub inflection: String,
    pub matched: String,
}

pub fn scope_name(index: i32) -> &'static str {
    match index.clamp(0, 2) {
        0 => "English",
        1 => "Names",
        _ => "Kokugo",
    }
}

pub fn mode_of(prefix_on: bool, suffix_on: bool) -> SearchMode {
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
pub fn execute_search(
    scope_index: i32,
    japanese: bool,
    prefix_on: bool,
    suffix_on: bool,
    query: &str,
) -> (Vec<Row>, String) {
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
) -> Vec<Row> {
    if japanese {
        search_japanese(view, blob, query, mode, u32::MAX as usize)
            .into_iter()
            .map(|hit| Row {
                idx: hit.idx,
                deinflected: !hit.chain.is_empty(),
                inflection: hit.chain.join(", "),
                matched: hit.matched.clone(),
            })
            .collect()
    } else {
        search_meaning(view, blob, query, u32::MAX as usize)
            .into_iter()
            .map(|hit| Row {
                idx: hit.idx,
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
pub fn search_query(raw: &str, japanese: bool) -> Option<String> {
    if japanese && dict::kana::convert::has_pending_tail(raw) {
        return None;
    }
    Some(if japanese {
        dict::kana::convert::to_kana(raw)
    } else {
        raw.to_string()
    })
}

