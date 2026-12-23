//! Raw model structs captured by the JMdict/JMnedict parser.

use dict::gloss::search::normalize_jap;

/// One dictionary entry (JMdict, JMnedict, or either).
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct Entry {
    /// Stable entry id (`ent_seq`), the cross-release join key.
    pub ent_seq: u32,
    /// Kanji forms (`k_ele*`).
    pub kanji: Vec<KanjiElement>,
    /// Readings (`r_ele*`).
    pub readings: Vec<ReadingElement>,
    /// Word senses (`sense*`, JMdict).
    pub senses: Vec<Sense>,
    /// Name translations (`trans*`, JMnedict).
    pub translations: Vec<Translation>,
}

impl Entry {
    pub fn jap_keys(&self) -> Vec<String> {
        let mut keys = Vec::new();
        for kanji in &self.kanji {
            keys.push(&kanji.keb);
        }
        for reading in &self.readings {
            keys.push(&reading.reb);
        }
        keys.iter().map(|k| normalize_jap(k)).collect()
    }
}

/// One `k_ele`: kanji form plus priority/info tags.
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct KanjiElement {
    /// Kanji form (`keb`).
    pub keb: String,
    /// Kanji info tags (`ke_inf*`, e.g. `&ateji;`).
    pub info: Vec<String>,
    /// Priority tags (`ke_pri*`, e.g. `ichi1`, `nf01`).
    pub priorities: Vec<String>,
}

/// One `r_ele`: reading plus its restrictions and tags.
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct ReadingElement {
    /// Reading (`reb`, kana).
    pub reb: String,
    /// True when `re_nokanji` is present (kana-only reading).
    pub nokanji: bool,
    /// Readings restricted to these kanji forms (`re_restr*`).
    pub restricted_to: Vec<String>,
    /// Reading info tags (`re_inf*`, e.g. `&sk;`).
    pub info: Vec<String>,
    /// Priority tags (`re_pri*`).
    pub priorities: Vec<String>,
}

/// One JMdict `sense`.
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct Sense {
    /// Senses restricted to these kanji forms (`stagk*`).
    pub stagk: Vec<String>,
    /// Senses restricted to these readings (`stagr*`).
    pub stagr: Vec<String>,
    /// Parts of speech (`pos*`, entity refs kept raw, e.g. `&n;`).
    pub pos: Vec<String>,
    /// Cross-references (`xref*`, e.g. `見る・1`).
    pub xref: Vec<String>,
    /// Antonyms (`ant*`).
    pub ant: Vec<String>,
    /// Field-of-application tags (`field*`, e.g. `&comp;`).
    pub field: Vec<String>,
    /// Misc tags (`misc*`, e.g. `&uk;`).
    pub misc: Vec<String>,
    /// Sense notes (`s_inf*`).
    pub info: Vec<String>,
    /// Source languages (`lsource*`).
    pub sources: Vec<LangSource>,
    /// Glosses (`gloss*`).
    pub glosses: Vec<Gloss>,
}

/// One `lsource`: source-language attribution of a gloss.
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct LangSource {
    /// `xml:lang` (absent = English source).
    pub lang: Option<String>,
    /// Source text (may be empty: `<lsource xml:lang="dut"/>`).
    pub text: String,
}

/// One `gloss`: a single translation string plus its language.
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct Gloss {
    /// `xml:lang` (absent = English).
    pub lang: Option<String>,
    /// `g_gend` attribute, when present.
    pub gender: Option<String>,
    /// `g_type` attribute (`lit`, `fig`, `expl`), when present.
    pub typ: Option<String>,
    /// Gloss text.
    pub text: String,
}

/// One JMnedict `trans`: name types plus transliterations.
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct Translation {
    /// Name-type tags (`name_type*`, entity refs kept raw,
    /// e.g. `&surname;`, `&place;`).
    pub name_types: Vec<String>,
    /// Transliterations (`trans_det*`).
    pub details: Vec<TransDetail>,
}

/// One `trans_det`: a single transliteration plus its language.
#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct TransDetail {
    /// `xml:lang` (absent = English).
    pub lang: Option<String>,
    /// Transliteration text.
    pub text: String,
}
