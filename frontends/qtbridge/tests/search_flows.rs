//! Search tiering flows (user-visible lookup behavior).
//!
//! Skips gracefully when packed data is absent; otherwise asserts
//! the tiers the dictionary view relies on: exact/prefix/deinflect
//! sharing one bucket, meaning mode, Words-tab middle search, and
//! decode + shaping of every returned hit.

use bakajiten_qtbridge::search::{
    SearchMode, decode, heading_of, is_kana_entry, meaning_of, prefer_keb, prefer_reb,
    search_japanese, search_meaning, search_middle, shaped_senses,
};
use bakajiten_qtbridge::store::data_dir;
use dict::gloss::{ArchivedDictIndex, GLOSS_JMDICT_MAGIC, GlossView, gloss_view};

fn load_views() -> Option<(&'static ArchivedDictIndex, &'static [u8])> {
    let dir = data_dir();
    let path = dir.join("jmdict.bin");
    if !path.is_file() {
        eprintln!("skipped: no packed data at {}", path.display());
        return None;
    }
    let bytes: &'static [u8] = Box::leak(std::fs::read(&path).ok()?.into_boxed_slice());
    let held: &'static GlossView<'static> =
        Box::leak(Box::new(gloss_view(bytes, GLOSS_JMDICT_MAGIC).ok()?));
    let view: &'static ArchivedDictIndex = held.index;
    Some((view, held.blob))
}

#[test]
fn exact_taberu_finds_taberu() {
    let Some((view, blob)) = load_views() else {
        return;
    };
    let hits = search_japanese(view, blob, "たべる", SearchMode::Exact, 10);
    assert!(!hits.is_empty());
    let head: Vec<String> = hits
        .iter()
        .filter_map(|h| decode(view, blob, h.idx).map(|e| heading_of(view, &e)))
        .collect();
    assert!(head.iter().any(|h| h == "食べる"), "{head:?}");
}

#[test]
fn prefix_has_at_least_as_many_as_exact() {
    let Some((view, blob)) = load_views() else {
        return;
    };
    let exact = search_japanese(view, blob, "たべ", SearchMode::Exact, 1000);
    let prefix = search_japanese(view, blob, "たべ", SearchMode::Prefix, 1000);
    assert!(prefix.len() >= exact.len());
    assert!(!prefix.is_empty());
}

#[test]
fn deinflected_tabeta_shares_bucket() {
    let Some((view, blob)) = load_views() else {
        return;
    };
    // Past form must resolve through the chain, not as a literal key.
    let hits = search_japanese(view, blob, "たべた", SearchMode::Prefix, 20);
    let deinflected: Vec<_> = hits.iter().filter(|h| !h.chain.is_empty()).collect();
    assert!(!deinflected.is_empty(), "たべた should deinflect");
    let first = &deinflected[0];
    assert!(!first.matched.is_empty());
    let entry = decode(view, blob, first.idx).expect("decodes");
    assert_eq!(heading_of(view, &entry), "食べる");
    assert!(first.chain.iter().any(|r| r.contains("past")));
}

#[test]
fn meaning_mode_finds_eat() {
    let Some((view, blob)) = load_views() else {
        return;
    };
    let hits = search_meaning(view, blob, "to eat", 20);
    assert!(!hits.is_empty());
    for h in &hits {
        assert!(h.chain.is_empty(), "meaning never deinflects");
        assert!(decode(view, blob, h.idx).is_some());
    }
}

#[test]
fn middle_search_powers_words_tab() {
    let Some((view, blob)) = load_views() else {
        return;
    };
    let rows = search_middle(view, blob, '食', 50);
    assert_eq!(rows.len(), 50, "words cap honored");
    for idx in &rows {
        let entry = decode(view, blob, *idx).expect("every word decodes");
        let text = format!("{}{}", heading_of(view, &entry), meaning_of(view, &entry));
        assert!(!text.is_empty());
    }
    // Empty cap short-circuits.
    assert!(search_middle(view, blob, '食', 0).is_empty());
}

#[test]
fn shaping_prefers_query_spelling() {
    let Some((view, blob)) = load_views() else {
        return;
    };
    let hits = search_japanese(view, blob, "たべる", SearchMode::Exact, 5);
    assert!(!hits.is_empty());
    let entry = decode(view, blob, hits[0].idx).unwrap();
    assert_eq!(
        prefer_keb(view, &entry, "たべる", SearchMode::Exact),
        "食べる"
    );
    assert!(!prefer_reb(view, &entry, "たべる", SearchMode::Exact).is_empty());
    assert!(!is_kana_entry(&entry), "食べる is not kana-only");
    let senses = shaped_senses(view, &entry);
    assert!(!senses.is_empty());
    assert!(senses.iter().any(|s| !s.glosses.is_empty()));
}

#[test]
fn empty_query_returns_nothing() {
    let Some((view, blob)) = load_views() else {
        return;
    };
    assert!(search_japanese(view, blob, "", SearchMode::Prefix, 10).is_empty());
    assert!(search_meaning(view, blob, "", 10).is_empty());
}
