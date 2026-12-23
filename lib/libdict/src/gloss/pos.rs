//! Part-of-speech tags as byte indices: one `u8` per JMdict
//! `<pos>` entity (83 fit easily), stored as a plain `Vec<u8>` per
//! sense. No bitmask, no variable-length codec — the distribution
//! (62.6% empty, 29.7% single) makes the 8-byte empty vec the whole
//! story, and indices stay readable in dumps. Discriminants are
//! declaration order, guaranteed sequential from 0 by the language;
//! `TABLE` (`pos/table.rs`) must stay in the same order (pinned by test).

use serde::{Deserialize, Serialize};

mod names;
mod table;

pub use table::TABLE;

/// All `&...;` entities observed in JMdict `<pos>`, discriminant
/// order. Unknown tags at pack time fail loudly (see `from_strs`) —
/// this enum only grows on DTD revisions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Pos {
    /// `&adj-f;` — noun or verb acting prenominally
    AdjF,
    /// `&adj-i;` — adjective (keiyoushi)
    AdjI,
    /// `&adj-ix;` — adjective (keiyoushi) - yoi/ii class
    AdjIx,
    /// `&adj-ku;` — 'ku' adjective (archaic)
    AdjKu,
    /// `&adj-na;` — adjectival nouns or quasi-adjectives (keiyodoshi)
    AdjNa,
    /// `&adj-nari;` — archaic/formal form of na-adjective
    AdjNari,
    /// `&adj-no;` — nouns which may take the genitive case particle 'no'
    AdjNo,
    /// `&adj-pn;` — pre-noun adjectival (rentaishi)
    AdjPn,
    /// `&adj-shiku;` — 'shiku' adjective (archaic)
    AdjShiku,
    /// `&adj-t;` — 'taru' adjective
    AdjT,
    /// `&adv-to;` — adverb taking the 'to' particle
    AdvTo,
    /// `&adv;` — adverb (fukushi)
    Adv,
    /// `&aux-adj;` — auxiliary adjective
    AuxAdj,
    /// `&aux-v;` — auxiliary verb
    AuxV,
    /// `&aux;` — auxiliary
    Aux,
    /// `&conj;` — conjunction
    Conj,
    /// `&cop;` — copula
    Cop,
    /// `&ctr;` — counter
    Ctr,
    /// `&exp;` — expressions (phrases, clauses, etc.)
    Exp,
    /// `&int;` — interjection (kandoushi)
    Int,
    /// `&n-pref;` — noun, used as a prefix
    NPref,
    /// `&n-suf;` — noun, used as a suffix
    NSuf,
    /// `&n;` — noun (common) (futsuumeishi)
    N,
    /// `&num;` — numeric
    Num,
    /// `&pn;` — pronoun
    Pn,
    /// `&pref;` — prefix
    Pref,
    /// `&prt;` — particle
    Prt,
    /// `&suf;` — suffix
    Suf,
    /// `&unc;` — unclassified
    Unc,
    /// `&v-unspec;` — verb unspecified
    VUnspec,
    /// `&v1-s;` — Ichidan verb - kureru special class
    V1S,
    /// `&v1;` — Ichidan verb
    V1,
    /// `&v2a-s;` — Nidan verb with 'u' ending (archaic)
    V2aS,
    /// `&v2b-k;` — Nidan verb (upper class) with 'bu' ending (archaic)
    V2bK,
    /// `&v2d-s;` — Nidan verb (lower class) with 'dzu' ending (archaic)
    V2dS,
    /// `&v2g-k;` — Nidan verb (upper class) with 'gu' ending (archaic)
    V2gK,
    /// `&v2g-s;` — Nidan verb (lower class) with 'gu' ending (archaic)
    V2gS,
    /// `&v2h-k;` — Nidan verb (upper class) with 'hu/fu' ending (archaic)
    V2hK,
    /// `&v2h-s;` — Nidan verb (lower class) with 'hu/fu' ending (archaic)
    V2hS,
    /// `&v2k-k;` — Nidan verb (upper class) with 'ku' ending (archaic)
    V2kK,
    /// `&v2k-s;` — Nidan verb (lower class) with 'ku' ending (archaic)
    V2kS,
    /// `&v2m-s;` — Nidan verb (lower class) with 'mu' ending (archaic)
    V2mS,
    /// `&v2n-s;` — Nidan verb (lower class) with 'nu' ending (archaic)
    V2nS,
    /// `&v2r-k;` — Nidan verb (upper class) with 'ru' ending (archaic)
    V2rK,
    /// `&v2r-s;` — Nidan verb (lower class) with 'ru' ending (archaic)
    V2rS,
    /// `&v2s-s;` — Nidan verb (lower class) with 'su' ending (archaic)
    V2sS,
    /// `&v2t-k;` — Nidan verb (upper class) with 'tsu' ending (archaic)
    V2tK,
    /// `&v2t-s;` — Nidan verb (lower class) with 'tsu' ending (archaic)
    V2tS,
    /// `&v2w-s;` — Nidan verb (lower class) with 'u' ending and 'we' conjugation (archaic)
    V2wS,
    /// `&v2y-k;` — Nidan verb (upper class) with 'yu' ending (archaic)
    V2yK,
    /// `&v2y-s;` — Nidan verb (lower class) with 'yu' ending (archaic)
    V2yS,
    /// `&v2z-s;` — Nidan verb (lower class) with 'zu' ending (archaic)
    V2zS,
    /// `&v4b;` — Yodan verb with 'bu' ending (archaic)
    V4b,
    /// `&v4g;` — Yodan verb with 'gu' ending (archaic)
    V4g,
    /// `&v4h;` — Yodan verb with 'hu/fu' ending (archaic)
    V4h,
    /// `&v4k;` — Yodan verb with 'ku' ending (archaic)
    V4k,
    /// `&v4m;` — Yodan verb with 'mu' ending (archaic)
    V4m,
    /// `&v4r;` — Yodan verb with 'ru' ending (archaic)
    V4r,
    /// `&v4s;` — Yodan verb with 'su' ending (archaic)
    V4s,
    /// `&v4t;` — Yodan verb with 'tsu' ending (archaic)
    V4t,
    /// `&v5aru;` — Godan verb - -aru special class
    V5aru,
    /// `&v5b;` — Godan verb with 'bu' ending
    V5b,
    /// `&v5g;` — Godan verb with 'gu' ending
    V5g,
    /// `&v5k-s;` — Godan verb - Iku/Yuku special class
    V5kS,
    /// `&v5k;` — Godan verb with 'ku' ending
    V5k,
    /// `&v5m;` — Godan verb with 'mu' ending
    V5m,
    /// `&v5n;` — Godan verb with 'nu' ending
    V5n,
    /// `&v5r-i;` — Godan verb with 'ru' ending (irregular verb)
    V5rI,
    /// `&v5r;` — Godan verb with 'ru' ending
    V5r,
    /// `&v5s;` — Godan verb with 'su' ending
    V5s,
    /// `&v5t;` — Godan verb with 'tsu' ending
    V5t,
    /// `&v5u-s;` — Godan verb with 'u' ending (special class)
    V5uS,
    /// `&v5u;` — Godan verb with 'u' ending
    V5u,
    /// `&vi;` — intransitive verb
    Vi,
    /// `&vk;` — Kuru verb - special class
    Vk,
    /// `&vn;` — irregular nu verb
    Vn,
    /// `&vr;` — irregular ru verb, plain form ends with -ri
    Vr,
    /// `&vs-c;` — su verb - precursor to the modern suru
    VsC,
    /// `&vs-i;` — suru verb - included
    VsI,
    /// `&vs-s;` — suru verb - special class
    VsS,
    /// `&vs;` — noun or participle which takes the aux. verb suru
    Vs,
    /// `&vt;` — transitive verb
    Vt,
    /// `&vz;` — Ichidan verb - zuru verb (alternative form of -jiru verbs)
    Vz,
}

impl Pos {
    /// Entity to variant, via the table.
    pub fn from_entity(tag: &str) -> Option<Self> {
        TABLE
            .iter()
            .position(|&e| e == tag)
            .and_then(|i| u8::try_from(i).ok())
            .and_then(Self::from_index)
    }

    /// Discriminant to variant. Single place where table order meets
    /// discriminant order.
    pub fn from_index(i: u8) -> Option<Self> {
        Some(match i {
            0 => Self::AdjF,
            1 => Self::AdjI,
            2 => Self::AdjIx,
            3 => Self::AdjKu,
            4 => Self::AdjNa,
            5 => Self::AdjNari,
            6 => Self::AdjNo,
            7 => Self::AdjPn,
            8 => Self::AdjShiku,
            9 => Self::AdjT,
            10 => Self::AdvTo,
            11 => Self::Adv,
            12 => Self::AuxAdj,
            13 => Self::AuxV,
            14 => Self::Aux,
            15 => Self::Conj,
            16 => Self::Cop,
            17 => Self::Ctr,
            18 => Self::Exp,
            19 => Self::Int,
            20 => Self::NPref,
            21 => Self::NSuf,
            22 => Self::N,
            23 => Self::Num,
            24 => Self::Pn,
            25 => Self::Pref,
            26 => Self::Prt,
            27 => Self::Suf,
            28 => Self::Unc,
            29 => Self::VUnspec,
            30 => Self::V1S,
            31 => Self::V1,
            32 => Self::V2aS,
            33 => Self::V2bK,
            34 => Self::V2dS,
            35 => Self::V2gK,
            36 => Self::V2gS,
            37 => Self::V2hK,
            38 => Self::V2hS,
            39 => Self::V2kK,
            40 => Self::V2kS,
            41 => Self::V2mS,
            42 => Self::V2nS,
            43 => Self::V2rK,
            44 => Self::V2rS,
            45 => Self::V2sS,
            46 => Self::V2tK,
            47 => Self::V2tS,
            48 => Self::V2wS,
            49 => Self::V2yK,
            50 => Self::V2yS,
            51 => Self::V2zS,
            52 => Self::V4b,
            53 => Self::V4g,
            54 => Self::V4h,
            55 => Self::V4k,
            56 => Self::V4m,
            57 => Self::V4r,
            58 => Self::V4s,
            59 => Self::V4t,
            60 => Self::V5aru,
            61 => Self::V5b,
            62 => Self::V5g,
            63 => Self::V5kS,
            64 => Self::V5k,
            65 => Self::V5m,
            66 => Self::V5n,
            67 => Self::V5rI,
            68 => Self::V5r,
            69 => Self::V5s,
            70 => Self::V5t,
            71 => Self::V5uS,
            72 => Self::V5u,
            73 => Self::Vi,
            74 => Self::Vk,
            75 => Self::Vn,
            76 => Self::Vr,
            77 => Self::VsC,
            78 => Self::VsI,
            79 => Self::VsS,
            80 => Self::Vs,
            81 => Self::Vt,
            82 => Self::Vz,
            _ => return None,
        })
    }

    /// Variant to entity.
    pub fn entity(self) -> &'static str {
        TABLE[self as usize]
    }

    /// Fold raw entity strings into index bytes. Takes an iterator
    /// so callers never allocate a `Vec<String>` just to convert
    /// (borrow parser output or string literals directly). Returns
    /// the bytes plus the unknown tags (borrowed — pack fails loudly
    /// on these).
    pub fn from_strs<'a>(tags: impl IntoIterator<Item = &'a str>) -> (Vec<Self>, Vec<&'a str>) {
        let mut out = Vec::new();
        let mut unknown = Vec::new();
        for tag in tags {
            match Self::from_entity(tag) {
                Some(pos) => out.push(pos),
                None => unknown.push(tag),
            }
        }
        (out, unknown)
    }
}
