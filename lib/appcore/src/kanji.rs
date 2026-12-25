//! Kanji lookups as plain data: record by character, info card with
//! the compiled detail rows, strokes, and the "part of" strip.

use dict::kanji::{KanjiRecord, display::radical_glyph};

use crate::store::store;

#[derive(Clone, Debug, Default)]
pub struct KanjiInfo {
    pub character: String,
    pub on: Vec<String>,
    pub kun: Vec<String>,
    pub meanings: Vec<String>,
    pub strokes: i32,
    pub grade: i32,
    pub jlpt: i32,
    pub radical: i32,
    pub radical_glyph: String,
    pub parts: Vec<String>,
    /// `(key, value)` detail rows; key is the `DetailKey` debug name.
    pub details: Vec<(String, String)>,
}

impl KanjiInfo {
    pub fn from_record(r: &KanjiRecord) -> Self {
        let entry = dict::kanji::entry::KanjiEntry {
                character: r.character.to_string(),
                on: r.on.clone(),
                kun: r.kun.clone(),
                meanings: r.meanings_en.clone(),
                grade: r.grade,
                jlpt: r.jlpt,
                freq: r.freq,
                strokes: r.strokes.len() as u32,
                radical: r.radical,
                parts: r.parts.iter().map(|c| c.to_string()).collect(),
                jis208: r.jis208_code.map(|k| dict::kanji::entry::JisKuten {
                    ku: k[0],
                    ten: k[1],
                }),
                nanori: r.nanori.clone(),
                rad_names: r.rad_names.clone(),
                chinese: r.chinese.clone(),
                korean: r.korean.clone(),
                vietnamese: r.vietnamese.clone(),
                skip: r.skip.iter().map(|s| s.to_string()).collect(),
                skip_misgrade: r.skip_misgrade,
                four_corner: r.four_corner.iter().map(|c| c.to_string()).collect(),
                deroo: r.deroo.iter().map(|d| d.to_string()).collect(),
                sh_desc: r.sh_desc.iter().map(|d| d.to_string()).collect(),
                jis208_refs: r.jis208.iter().map(|k| k.to_string()).collect(),
                jis212: r.jis212.iter().map(|k| k.to_string()).collect(),
                jis213: r.jis213.iter().map(|k| k.to_string()).collect(),
                deroo_variant: r.deroo_variant.iter().map(|d| d.to_string()).collect(),
                nelson_c: r.nelson_c.iter().map(|n| n.to_string()).collect(),
                njecd: r.njecd.iter().map(|n| n.to_string()).collect(),
                oneill: r.oneill.iter().map(|o| o.to_string()).collect(),
                s_h: r.s_h.clone(),
            };
        let details = dict::kanji::display::kanji_details(&entry)
            .into_iter()
            .map(|row| (format!("{:?}", row.key), row.value))
            .collect();
        Self {
            character: r.character.to_string(),
            on: r.on.clone(),
            kun: r.kun.clone(),
            meanings: r.meanings_en.clone(),
            strokes: r.strokes.len() as i32,
            grade: r.grade.map(|g| g as i32).unwrap_or(-1),
            jlpt: r.jlpt.map(|j| j as i32).unwrap_or(-1),
            radical: r.radical.map(|n| n as i32).unwrap_or(-1),
            radical_glyph: radical_glyph(r.radical.unwrap_or(0)),
            parts: r.parts.iter().map(|c| c.to_string()).collect(),
            details,
        }
    }
}

/// Strokes in pen space (0..255): one point list per stroke.
pub fn strokes_of(r: &KanjiRecord) -> Vec<Vec<(f32, f32)>> {
    r.strokes.iter().map(|s| s.0.iter().map(|p| (p.x, p.y)).collect()).collect()
}

/// Single-character filter for hover cards: kana, latin and digits
/// never open a card.
pub fn is_kanji(text: &str) -> bool {
    let mut chars = text.chars();
    let (Some(_), None) = (chars.next(), chars.next()) else {
        return false;
    };
    !dict::romaji::is_kana(text)
}

pub fn single_char(s: &str) -> Option<char> {
    let mut chars = s.chars();
    let ch = chars.next()?;
    chars.next().is_none().then_some(ch)
}

/// First character outside the kana range that owns a record.
pub fn first_kanji(text: &str) -> Option<char> {
    text.chars().find(|c| (*c < '\u{3041}' || *c > '\u{30ff}') && find_record(*c).is_some())
}

pub fn find_record(ch: char) -> Option<KanjiRecord> {
    let kanji = store().lock().unwrap_or_else(|e| e.into_inner()).kanji.clone()?;
    kanji.file.records.iter().find(|r| r.character == ch).cloned()
}

/// Characters containing `part`, file order.
pub fn part_of(part: &str) -> Vec<String> {
    let Some(ch) = single_char(part) else {
        return Vec::new();
    };
    let kanji = store().lock().unwrap_or_else(|e| e.into_inner()).kanji.clone();
    kanji
        .map(|k| k.file.records.iter().filter(|r| r.parts.contains(&ch)).map(|r| r.character.to_string()).collect())
        .unwrap_or_default()
}

/// Words containing `ch` for the dialog's Words tab:
/// `(heading, reading, meaning)` per hit, `cap` at most.
pub fn words_with(ch: char, cap: usize, scope: usize) -> Vec<(String, String, String)> {
    use crate::search::{SearchMode, decode, display_reading, heading_of, meaning_of, prefer_reb, search_middle};
    let Some(dict) = store().lock().unwrap_or_else(|e| e.into_inner()).scope(scope.min(2)) else {
        return Vec::new();
    };
    let (view, blob) = (dict.view(), dict.blob());
    let pref = crate::settings::Settings::load().reading;
    search_middle(view, blob, ch, cap)
        .into_iter()
        .filter_map(|idx| decode(view, blob, idx))
        .map(|e| {
            (
                heading_of(view, &e).to_string(),
                display_reading(&prefer_reb(view, &e, "", SearchMode::Exact), &pref),
                meaning_of(view, &e),
            )
        })
        .collect()
}

/// Cached hover-card info for one character (`None` for non-kanji and
/// characters without a record); cheap enough to call per drawn glyph.
pub fn card_cached(ch: char) -> Option<std::sync::Arc<KanjiInfo>> {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<HashMap<char, Arc<KanjiInfo>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    if let Some(hit) = cache.lock().unwrap_or_else(|e| e.into_inner()).get(&ch) {
        return Some(hit.clone());
    }
    if !is_kanji(&ch.to_string()) {
        return None;
    }
    let info = Arc::new(KanjiInfo::from_record(&find_record(ch)?));
    cache.lock().unwrap_or_else(|e| e.into_inner()).insert(ch, info.clone());
    Some(info)
}
