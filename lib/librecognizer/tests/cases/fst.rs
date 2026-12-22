use std::collections::HashMap;

use recognizer::decode::LmScorer;
use recognizer::fst::*;

fn tiny() -> (TextFst, HashMap<String, u32>) {
    let syms: HashMap<String, u32> = [("<eps>", 0), ("a", 1), ("b", 2)]
        .iter()
        .map(|(a, b)| (a.to_string(), *b))
        .collect();
    let fst = TextFst::parse("0 1 a 0.5\n1 2 b 0.25\n1 1 <eps> 1.0\n2 0.1\n", &syms).unwrap();
    (fst, syms)
}
#[test]
fn parse_and_walk() {
    let (fst, _) = tiny();
    assert_eq!(fst.start, 0);
    assert_eq!(fst.arcs[&0].len(), 1);
    let lm = FstLm {
        fst,
        max_backoff: 4,
    };
    assert!((lm.score(&[], 1) - 0.5).abs() < 1e-6);
    // label 2 from state 0: no direct arc, no epsilon -> 0.0 fallback
    assert_eq!(lm.score(&[], 2), 0.0);
    // after [1]: state 1, direct arc b costs 0.25
    assert!((lm.score(&[1], 2) - 0.25).abs() < 1e-6);
    assert!((lm.final_cost(&[1, 2]) - 0.1).abs() < 1e-6);
}
