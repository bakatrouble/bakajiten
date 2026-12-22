//! Rule table: compact `[a]/[i]/[u]/[e]/[o]` patterns expand
//! over the godan row map (§1) at first use, then bucket by final
//! kana of `from` for runtime lookup (§4). Buckets hold
//! longest-`from`-first rules; construction asserts the §4 shape
//! (382 rules, every rule in exactly its ending bucket). Display
//! `reason` names follow zkanji's `wordInflection` vocabulary;
//! connector-only hops keep engine-internal names (see the doc).

use std::collections::HashMap;
use std::sync::LazyLock;

use super::deinflect::{ClassSet, InflClass as Class};

mod patterns;

/// One compiled rule: hiragana suffix rewrite plus the class claims
/// it adds (empty = transparent connector, state unchanged) and its
/// display reason (`食べて → 食べる · conjunctive`). `expanded` marks
/// godan-row instances: on equal `from` length, literal rules win
/// (ichidan られる→る "potential / passive" beats row-5r られる→る
/// "passive" for たべられる).
pub struct Rule {
    pub from: String,
    pub to: String,
    pub out: ClassSet,
    pub reason: &'static str,
    pub expanded: bool,
}

/// Pattern output: the row class (`Row`, for `[vowel]` patterns),
/// row expansion with a fixed claim set (`RowSet` — when the
/// dictionary form's class doesn't follow the stem row), a fixed
/// claim set, or transparent (`Open` — state unchanged).
enum Out {
    Row,
    RowSet(&'static [Class]),
    Set(&'static [Class]),
    Open,
}

struct Pattern(&'static str, &'static str, Out, &'static str);

// Shared claim sets (see the doc for membership).
static OUT_V1: &[Class] = &[Class::V1];
static OUT_VK: &[Class] = &[Class::Vk];
static OUT_VS: &[Class] = &[Class::Vs];
static OUT_VZ: &[Class] = &[Class::Vz];
static OUT_5ARU: &[Class] = &[Class::V5aru];
static OUT_ADJI: &[Class] = &[Class::AdjI];
static OUT_V1K: &[Class] = &[Class::V1, Class::Vk];
static OUT_V1_5ARU: &[Class] = &[Class::V1, Class::V5aru];
static OUT_5K_5KS: &[Class] = &[Class::V5k, Class::V5kS];
/// All nine godan rows (まい→∅ volitional negative).
static OUT_GODAN: &[Class] = &[
    Class::V5k,
    Class::V5g,
    Class::V5s,
    Class::V5t,
    Class::V5n,
    Class::V5b,
    Class::V5m,
    Class::V5r,
    Class::V5u,
];
/// Prohibitive な→∅: every verb class but the specials.
static OUT_NA: &[Class] = &[
    Class::V1,
    Class::V5k,
    Class::V5g,
    Class::V5s,
    Class::V5t,
    Class::V5n,
    Class::V5b,
    Class::V5m,
    Class::V5r,
    Class::V5u,
    Class::Vk,
    Class::Vs,
];
/// Explanatory んです/んだ→∅: every verb class plus i-adjectives.
static OUT_VERBS_ADJI: &[Class] = &[
    Class::V1,
    Class::V5k,
    Class::V5g,
    Class::V5s,
    Class::V5t,
    Class::V5n,
    Class::V5b,
    Class::V5m,
    Class::V5r,
    Class::V5u,
    Class::V5kS,
    Class::V5aru,
    Class::Vk,
    Class::Vs,
    Class::AdjI,
    Class::Vz,
];

/// Godan row map (§1): class plus a/i/u/e/o kana.
const ROWS: [(Class, [char; 5]); 9] = [
    (Class::V5k, ['か', 'き', 'く', 'け', 'こ']),
    (Class::V5g, ['が', 'ぎ', 'ぐ', 'げ', 'ご']),
    (Class::V5s, ['さ', 'し', 'す', 'せ', 'そ']),
    (Class::V5t, ['た', 'ち', 'つ', 'て', 'と']),
    (Class::V5n, ['な', 'に', 'ぬ', 'ね', 'の']),
    (Class::V5b, ['ば', 'び', 'ぶ', 'べ', 'ぼ']),
    (Class::V5m, ['ま', 'み', 'む', 'め', 'も']),
    (Class::V5r, ['ら', 'り', 'る', 'れ', 'ろ']),
    (Class::V5u, ['わ', 'い', 'う', 'え', 'お']),
];

/// `from` ending → rules, longest-`from`-first (table order breaks
/// ties, so the doc's first-listed reason wins first discovery).
/// Construction asserts the §4 shape: 382 rules (372 tabled plus
/// the ならない obligation strip §5 needs and the short-causative
/// す peel — now expanded over its godan row — its かかされる
/// chain needs), non-empty `from`
/// suffixes, every rule in exactly its ending bucket.
pub static BUCKETS: LazyLock<HashMap<char, Vec<Rule>>> = LazyLock::new(|| {
    let mut buckets: HashMap<char, Vec<Rule>> = HashMap::new();
    let mut total = 0;
    let mut push =
        |from: String, to: String, out: ClassSet, reason: &'static str, expanded: bool| {
            assert!(
                !from.is_empty(),
                "deinflect: empty `from` would match everything"
            );
            let Some(last) = from.chars().next_back() else {
                return;
            };
            buckets.entry(last).or_default().push(Rule {
                from,
                to,
                out,
                reason,
                expanded,
            });
            total += 1;
        };
    for Pattern(from, to, out, reason) in patterns::PATTERNS {
        match out {
            Out::Open => push(
                from.to_string(),
                to.to_string(),
                ClassSet::empty(),
                reason,
                false,
            ),
            Out::Set(classes) => push(
                from.to_string(),
                to.to_string(),
                ClassSet::of(classes),
                reason,
                false,
            ),
            Out::Row => {
                for (class, row) in ROWS {
                    let (f, t) = expand_row(from, to, row);
                    push(f, t, ClassSet::of(&[class]), reason, true);
                }
            }
            Out::RowSet(classes) => {
                for (_, row) in ROWS {
                    let (f, t) = expand_row(from, to, row);
                    push(f, t, ClassSet::of(classes), reason, true);
                }
            }
        }
    }
    assert_eq!(total, 382, "deinflect: rule count drifted from the doc");
    for rules in buckets.values_mut() {
        rules.sort_by(|a, b| {
            b.from
                .len()
                .cmp(&a.from.len())
                .then_with(|| a.expanded.cmp(&b.expanded))
        });
    }
    buckets
});

/// Expand one `[a]/[i]/[u]/[e]/[o]` pattern over a godan row.
fn expand_row(from: &str, to: &str, row: [char; 5]) -> (String, String) {
    let mut f = from.to_string();
    let mut t = to.to_string();
    for (vowel, kana) in ["a", "i", "u", "e", "o"].iter().zip(row.iter()) {
        let hole = format!("[{vowel}]");
        f = f.replace(hole.as_str(), &kana.to_string());
        t = t.replace(hole.as_str(), &kana.to_string());
    }
    (f, t)
}

/// Rules whose `from` ends in `last` (the surface's final kana),
/// longest-`from`-first. Empty when no rule ends that way (fast
/// path: most queries skip the BFS after one lookup).
pub fn rules_for(last: char) -> &'static [Rule] {
    static EMPTY: &[Rule] = &[];
    BUCKETS.get(&last).map(Vec::as_slice).unwrap_or(EMPTY)
}

/// Total rule count (bucket-shape test below).
pub fn rule_count() -> usize {
    BUCKETS.values().map(Vec::len).sum()
}
