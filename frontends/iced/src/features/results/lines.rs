//! Display line for one result row, decoded when the row is drawn
//! (the virtual list only draws the rows in view).

use std::sync::Arc;

use appcore::query::Row;
use appcore::search::{SearchMode, decode, heading_of, prefer_reb, shaped_senses};
use appcore::store::NativeDict;

/// One piece of the meaning cell: tags carry their hover tip.
#[derive(Clone, Debug)]
pub struct Piece {
    pub text: String,
    pub ink: &'static str,
    pub small: bool,
    pub tip: String,
}

pub struct Line {
    pub heading: String,
    pub reading: String,
    pub meaning: Vec<Piece>,
    pub inflection: String,
    /// Byte range of the first occurrence of the query in each cell.
    pub heading_match: Option<(usize, usize)>,
    pub reading_match: Option<(usize, usize)>,
}

pub fn decode_line(dict: &Arc<NativeDict>, row: &Row, query: &str, mode: SearchMode) -> Option<Line> {
    let (view, blob) = (dict.view(), dict.blob());
    let entry = decode(view, blob, row.idx)?;
    let heading = heading_of(view, &entry);
    let reading = prefer_reb(view, &entry, query, mode);
    // Deinflected rows highlight the surface that matched, not the query.
    let needle = if row.inflection.is_empty() { query } else { row.matched.as_str() };
    Some(Line {
        heading_match: find(&heading, needle),
        reading_match: find(&reading, needle),
        heading,
        reading,
        meaning: pieces(view, &entry),
        inflection: row.inflection.clone(),
    })
}

/// First occurrence of `needle` in `text` (empty needle: none).
fn find(text: &str, needle: &str) -> Option<(usize, usize)> {
    if needle.is_empty() {
        return None;
    }
    text.find(needle).map(|at| (at, at + needle.len()))
}

fn piece(text: String, ink: &'static str, small: bool, tip: String) -> Piece {
    Piece { text, ink, small, tip }
}

/// Meaning runs in zkanji order (`1. pos misc gloss`), tags small with
/// their descriptions as tips.
fn pieces(view: &dict::gloss::ArchivedDictIndex, entry: &dict::gloss::EntryRecord) -> Vec<Piece> {
    let mut out = Vec::new();
    for s in shaped_senses(view, entry) {
        out.push(piece(format!("{}. ", s.n), "body", false, String::new()));
        for (label, tip) in &s.pos {
            out.push(piece(format!("{label} "), "green", true, tip.clone()));
        }
        for (label, tip) in &s.misc {
            let ink = if label == "kana" { "red" } else { "dim" };
            out.push(piece(format!("{label} "), ink, true, tip.clone()));
        }
        out.push(piece(format!("{}  ", s.glosses), "body", false, String::new()));
    }
    out
}
