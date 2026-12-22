use dict::gloss::deinflect_table::*;

#[test]
fn table_matches_doc_shape() {
    // §4: 382 rules, every rule in exactly the bucket keyed by
    // its `from` ending.
    assert_eq!(rule_count(), 382);
    for (last, rules) in BUCKETS.iter() {
        for rule in rules {
            assert_eq!(rule.from.chars().next_back(), Some(*last));
        }
        // Longest-`from`-first inside each bucket.
        let mut lens = rules.iter().map(|r| r.from.len());
        let mut prev = usize::MAX;
        for len in lens.by_ref() {
            assert!(len <= prev);
            prev = len;
        }
    }
}
