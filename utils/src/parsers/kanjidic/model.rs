//! Raw model structs captured by the kanjidic2 parser.

/// One kanjidic2 `<character>`.
#[derive(Debug, Clone, Default)]
pub struct Character {
    /// The kanji itself (`literal`).
    pub literal: String,
    /// Codepoints (`cp_value*` with `cp_type`, e.g. `ucs`, `jis208`).
    pub codepoints: Vec<Codepoint>,
    /// Radical indexes (`rad_value*` with `rad_type`).
    pub radicals: Vec<Radical>,
    /// School grade (`grade*`, usually one).
    pub grade: Option<u32>,
    /// Stroke counts (`stroke_count*`, first is canonical, rest are
    /// commonly-seen miscounts).
    pub strokes: Vec<u32>,
    /// Frequency rank (`freq*`, usually one).
    pub freq: Option<u32>,
    /// Former JLPT level (`jlpt*`, usually one).
    pub jlpt: Option<u32>,
    /// Variants (`variant*` with `var_type`).
    pub variants: Vec<Variant>,
    /// Radical names (`rad_name*`).
    pub rad_names: Vec<String>,
    /// Dictionary references (`dic_ref*`).
    pub dic_refs: Vec<DicRef>,
    /// Query codes (`q_code*`, e.g. SKIP, four-corner).
    pub query_codes: Vec<QueryCode>,
    /// Readings (`reading*` inside `rmgroup*`).
    pub readings: Vec<Reading>,
    /// Meanings (`meaning*` inside `rmgroup*`; no `m_lang` = English).
    pub meanings: Vec<Meaning>,
    /// Nanori readings (`nanori*`).
    pub nanori: Vec<String>,
}

/// One `cp_value`: codepoint in a given coding (`cp_type`).
#[derive(Debug, Clone, Default)]
pub struct Codepoint {
    /// Coding (`cp_type`, e.g. `ucs`, `jis208`, `jis212`, `jis213`).
    pub typ: String,
    /// Codepoint value text (hex for `ucs`, `kuten`-style for JIS).
    pub value: String,
}

/// One `rad_value`: radical index in a given scheme (`rad_type`).
#[derive(Debug, Clone, Default)]
pub struct Radical {
    /// Scheme (`rad_type`, e.g. `classical`, `nelson_c`).
    pub typ: String,
    /// Radical number.
    pub value: u32,
}

/// One `variant`: an alternate form plus its relation (`var_type`,
/// e.g. `jis208`, `nelson_c`, `sps`).
#[derive(Debug, Clone, Default)]
pub struct Variant {
    pub typ: String,
    pub text: String,
}

/// One `dic_ref`: index into a paper dictionary.
#[derive(Debug, Clone, Default)]
pub struct DicRef {
    /// Dictionary (`dr_type`, e.g. `nelson_c`, `halpern_njecd`).
    pub typ: String,
    /// Index text (may carry suffixes like `135P`).
    pub text: String,
    /// `m_vol` (Morohashi volume), when present.
    pub volume: Option<u32>,
    /// `m_page` (Morohashi page), when present.
    pub page: Option<u32>,
}

/// One `q_code`: lookup-system code (SKIP, four-corner, …).
#[derive(Debug, Clone, Default)]
pub struct QueryCode {
    /// System (`qc_type`, e.g. `skip`, `four_corner`, `deroo`).
    pub typ: String,
    /// Code text.
    pub text: String,
    /// `skip_misgrade="true"` (SKIP code is a known miscount).
    pub misgrade: bool,
}

/// One `reading`: kana reading of a given type.
#[derive(Debug, Clone, Default)]
pub struct Reading {
    /// `r_type` (`ja_on`, `ja_kun`, …; absent on malformed input).
    pub typ: Option<String>,
    /// Reading text (kana, `.` marks okurigana splits in kun).
    pub text: String,
}

/// One `meaning`: gloss in some language.
#[derive(Debug, Clone, Default)]
pub struct Meaning {
    /// `m_lang` (absent = English).
    pub lang: Option<String>,
    /// Meaning text.
    pub text: String,
}
