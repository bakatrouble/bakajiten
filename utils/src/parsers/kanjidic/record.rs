//! Conversion from a parsed [`Character`] to a [`KanjiRecord`].

use super::model::Character;
use dict::kanji::{
    Deroo, FourCorner, KanjiRecord, Kuten, Nelson, Njecd, Oneill, ShDesc, Skip, Stroke,
};

/// Build a [`KanjiRecord`] from a parsed character plus its SVG
/// strokes. Malformed variant-tagged values are skipped (the pack
/// tool counts schema drift separately); unparseable readings and
/// codes never enter the record.
#[allow(
    clippy::cognitive_complexity,
    reason = "field-by-field record conversion over the kanjidic2 schema"
)]
pub fn to_record(character: &Character, strokes: Vec<Stroke>, parts: &[char]) -> KanjiRecord {
    let mut record = KanjiRecord::bare(
        character.literal.chars().next().unwrap_or('\u{FFFD}'),
        strokes,
    );
    for r in &character.readings {
        let slot = match r.typ.as_deref() {
            Some("ja_kun") => &mut record.kun,
            Some("ja_on") => &mut record.on,
            Some("pinyin") => &mut record.chinese,
            Some("korean_r") | Some("korean_h") => &mut record.korean,
            Some("vietnam") => &mut record.vietnamese,
            _ => continue,
        };
        slot.push(r.text.clone());
    }
    for m in &character.meanings {
        if m.lang.is_none() {
            record.meanings_en.push(m.text.clone());
        }
    }
    for q in &character.query_codes {
        match q.typ.as_str() {
            "skip" => {
                if let Some(code) = Skip::parse(&q.text) {
                    record.skip.push(code);
                }
                if q.misgrade {
                    record.skip_misgrade = true;
                }
            }
            "four_corner" => {
                if let Some(code) = FourCorner::parse(&q.text) {
                    record.four_corner.push(code);
                }
            }
            "deroo" => {
                if let Some(code) = Deroo::parse(&q.text) {
                    record.deroo.push(code);
                }
            }
            "sh_desc" => {
                if let Some(code) = ShDesc::parse(&q.text) {
                    record.sh_desc.push(code);
                }
            }
            _ => {}
        }
    }
    for v in &character.variants {
        match v.typ.as_str() {
            "jis208" => {
                if let Some(code) = Kuten::parse(&v.text) {
                    record.jis208.push(code);
                }
            }
            "jis212" => {
                if let Some(code) = Kuten::parse(&v.text) {
                    record.jis212.push(code);
                }
            }
            "jis213" => {
                if let Some(code) = Kuten::parse(&v.text) {
                    record.jis213.push(code);
                }
            }
            "deroo" => {
                if let Some(code) = Deroo::parse(&v.text) {
                    record.deroo_variant.push(code);
                }
            }
            "nelson_c" => {
                if let Some(code) = Nelson::parse(&v.text) {
                    record.nelson_c.push(code);
                }
            }
            "njecd" => {
                if let Some(code) = Njecd::parse(&v.text) {
                    record.njecd.push(code);
                }
            }
            "oneill" => {
                if let Some(code) = Oneill::parse(&v.text) {
                    record.oneill.push(code);
                }
            }
            "s_h" => record.s_h.push(v.text.clone()),
            _ => {}
        }
    }
    record.grade = character.grade;
    record.jlpt = character.jlpt;
    record.freq = character.freq;
    record.parts = parts.to_vec();
    // Own JIS X 0208 codepoint (`plane-ku-ten`, e.g. `1-24-62`):
    // the first well-formed plane-1 one wins, like
    // strokes/freq/jlpt. Anything else is a different coding and
    // must not render as X 0208.
    record.jis208_code = character
        .codepoints
        .iter()
        .filter(|c| c.typ == "jis208")
        .filter_map(|c| {
            let mut it = c.value.split('-');
            let plane: u8 = it.next()?.parse().ok()?;
            let ku: u8 = it.next()?.parse().ok()?;
            let ten: u8 = it.next()?.parse().ok()?;
            (plane == 1 && it.next().is_none()).then_some([ku, ten])
        })
        .next();
    // Classical Kangxi number only (nelson_c is a different
    // scheme); first wins, like strokes/freq/jlpt.
    record.radical = character
        .radicals
        .iter()
        .find(|r| r.typ == "classical")
        .map(|r| r.value);
    record
}
