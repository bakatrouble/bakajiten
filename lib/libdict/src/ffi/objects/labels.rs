//! Free labelling and display-shaping functions exported at
//! the FFI boundary (tag labels/descriptions, kana/romaji
//! conversion, sense shaping).

use crate::ffi::records::{DictEntry, MatchRange, SearchMode, ShapedSense};
use crate::furigana::FuriganaSpan;
use crate::gloss::field::Field;
use crate::gloss::inf::Inf;
use crate::gloss::misc::Misc;
use crate::gloss::name_type::NameType;
use crate::gloss::pos::Pos;

/// Entity label for a word-hit tag index (`DictSense.pos` when
/// `is_name` is false). Out-of-range indices (only possible in
/// hand-crafted files) yield an empty string, never a panic.
#[uniffi::export]
pub fn pos_label(idx: u8) -> String {
    Pos::from_index(idx)
        .map(|p| p.entity().to_string())
        .unwrap_or_default()
}

/// Human-readable description for a word-hit tag index (tooltip
/// text for the abbreviated table tags). Same empty-on-invalid
/// contract as [`pos_label`].
#[uniffi::export]
pub fn pos_description(idx: u8) -> String {
    Pos::from_index(idx)
        .map(|p| p.description().to_string())
        .unwrap_or_default()
}

/// Entity label for a name-hit tag index (`DictSense.pos` when
/// `is_name` is true). Same empty-on-invalid contract as
/// [`pos_label`].
#[uniffi::export]
pub fn name_type_label(idx: u8) -> String {
    NameType::from_index(idx)
        .map(|n| n.entity().to_string())
        .unwrap_or_default()
}

/// Human-readable description for a name-hit tag index. Same
/// empty-on-invalid contract as [`pos_label`].
#[uniffi::export]
pub fn name_type_description(idx: u8) -> String {
    NameType::from_index(idx)
        .map(|n| n.description().to_string())
        .unwrap_or_default()
}

/// Entity label for a field-of-application tag index
/// (`DictSense.field`, words only). Same empty-on-invalid contract
/// as [`pos_label`].
#[uniffi::export]
pub fn field_label(idx: u8) -> String {
    Field::from_index(idx)
        .map(|f| f.entity().to_string())
        .unwrap_or_default()
}

/// Human-readable description for a field-of-application tag
/// index. Same empty-on-invalid contract as [`pos_label`].
#[uniffi::export]
pub fn field_description(idx: u8) -> String {
    Field::from_index(idx)
        .map(|f| f.description().to_string())
        .unwrap_or_default()
}

/// Entity label for a misc-info tag index (`DictSense.misc`, words
/// only). Same empty-on-invalid contract as [`pos_label`].
#[uniffi::export]
pub fn misc_label(idx: u8) -> String {
    Misc::from_index(idx)
        .map(|m| m.entity().to_string())
        .unwrap_or_default()
}

/// Classical Kangxi radical glyph for a 1–214 number (empty when
/// out of range).
#[uniffi::export]
pub fn radical_glyph(number: u32) -> String {
    crate::kanji::display::radical_glyph(number)
}

/// JIS X 0208 code for kuten (`0x385e` form).
#[uniffi::export]
pub fn jis_hex(ku: u8, ten: u8) -> String {
    crate::kanji::display::jis_hex(ku, ten)
}

/// Grade category for display (translations stay trackside behind
/// the kind).
#[uniffi::export]
pub fn grade_kind(grade: u32) -> crate::kanji::display::GradeKind {
    crate::kanji::display::grade_kind(grade)
}

/// Kana → romaji for reading display:
/// Hepburn macrons or Kunrei circumflexes, same long-vowel rules.
#[uniffi::export]
pub fn kana_to_romaji(kana: String, style: crate::romaji::RomajiStyle) -> String {
    crate::romaji::to_romaji(&kana, style)
}

/// True when the string holds no kanji (a reading in effect).
#[uniffi::export]
pub fn is_kana(text: String) -> bool {
    crate::romaji::is_kana(&text)
}

/// Segments a headword against its reading (`None` when unalignable
/// or ruby-free — both render as the plain heading).
#[uniffi::export]
pub fn furigana_segment(head: String, reading: String) -> Option<Vec<FuriganaSpan>> {
    crate::furigana::segment(&head, &reading)
}

/// Human-readable description for a misc-info tag index. Same
/// empty-on-invalid contract as [`pos_label`].
#[uniffi::export]
pub fn misc_description(idx: u8) -> String {
    Misc::from_index(idx)
        .map(|m| m.description().to_string())
        .unwrap_or_default()
}

/// Entity label for a kanji/reading info-code index
/// (`DictKanjiElement.info`, words only). Same empty-on-invalid
/// contract as [`pos_label`].
#[uniffi::export]
pub fn inf_label(idx: u8) -> String {
    Inf::from_index(idx)
        .map(|i| i.entity().to_string())
        .unwrap_or_default()
}

/// Romaji → hiragana batch conversion for the query edge:
/// ASCII runs convert, kana/kanji pass
/// through, so mixed queries convert character-class by
/// character-class. Total and infallible — unknown input falls
/// through untouched.
#[uniffi::export]
pub fn romaji_to_kana(text: String) -> String {
    crate::kana::convert::to_kana(&text)
}

/// IME display for a raw romaji buffer:
/// settled kana plus the pending live tail shown raw (`shin` → しn).
/// Same total contract as [`romaji_to_kana`].
#[uniffi::export]
pub fn romaji_display(raw: String) -> String {
    crate::kana::convert::display(&raw)
}

/// True while the buffer ends mid-mora (same scan as
/// [`romaji_display`]: `shin` pending, `shi` settled). The
/// trackside input gates composition behind this: only
/// backspace and conversion keystrokes land while set.
#[uniffi::export]
pub fn romaji_has_pending(raw: String) -> bool {
    crate::kana::convert::has_pending_tail(&raw)
}

/// Numbered pinyin (`ding1`, `nu:3`) → tone-marked (`dīng`, `nǚ`).
/// Neutral `5` strips to bare text, missing digits pass through.
/// Total and infallible, like the kana converters.
#[uniffi::export]
pub fn pinyin_marked(text: String) -> String {
    crate::pinyin::to_marked(&text)
}

/// Display shaping, unified from the Android (`domain/Labels.kt`),
/// web (`labels.ts`), and Qt (`DictionaryModel::displaySenses`)
/// copies: entity labels abbreviated with description tips, `uk`
/// as a `kana` badge, groups kept separate (pos/field/misc) —
/// trackside code keeps its row order.
#[uniffi::export]
pub fn display_senses(entry: DictEntry) -> Vec<ShapedSense> {
    crate::gloss::display::shaped_senses(&entry)
}

/// Entry is usually written in kana alone (first content sense's
/// `uk` tag).
#[uniffi::export]
pub fn is_kana_entry(entry: DictEntry) -> bool {
    crate::gloss::display::is_kana_entry(&entry)
}

/// Common-word badge: news/ichi priorities on any form.
#[uniffi::export]
pub fn is_common_word(entry: DictEntry) -> bool {
    crate::gloss::display::is_common_word(&entry)
}

/// Heading preferring the kanji spelling for the matched edge:
/// exact match, then edge-anchored, then first containing, else
/// the first form.
#[uniffi::export]
pub fn prefer_keb(entry: DictEntry, query: String, mode: SearchMode) -> String {
    crate::gloss::display::prefer_keb(&entry, &query, mode.into())
}

/// Reading preferring the spelling for the matched edge:
/// exact match, then edge-anchored, then first containing, else
/// the first reading.
#[uniffi::export]
pub fn prefer_reb(entry: DictEntry, query: String, mode: SearchMode) -> String {
    crate::gloss::display::prefer_reb(&entry, &query, mode.into())
}

/// First index of the query in the text as UTF-16 start+length
/// (`None` for empty/missing queries).
#[uniffi::export]
pub fn match_range(text: String, query: String) -> Option<MatchRange> {
    crate::gloss::display::match_range(&text, &query)
}

/// Drop a numeric ・n tail from cross-reference queries.
#[uniffi::export]
pub fn query_for(term: String) -> String {
    crate::gloss::display::query_for(&term)
}

/// First gloss of the first sense (row preview).
#[uniffi::export]
pub fn preview_gloss(entry: DictEntry) -> String {
    crate::gloss::display::preview_gloss(&entry)
}
