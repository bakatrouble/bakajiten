use recognizer::decode::*;
use recognizer::vocab::Vocab;

fn tiny_vocab() -> Vocab {
    // class 0 = " " (space), matching the one_hot test below.
    let mut cps = vec![String::from(" "), String::from("!")];
    cps.resize(recognizer::vocab::BLANK, String::from("x"));
    Vocab::new(cps).expect("test vocab")
}

fn one_hot(t: usize, class: usize, n: usize) -> Vec<Vec<f32>> {
    let mut rows = vec![vec![-10.0f32; n]; t];
    for (i, r) in rows.iter_mut().enumerate() {
        r[if i % 2 == 0 {
            class
        } else {
            recognizer::vocab::BLANK
        }] = 10.0;
    }
    rows
}

#[test]
fn greedy_collapses_repeats_and_blanks() {
    // class 0 = " " (space), frames alternate space/blank -> three spaces.
    let (text, conf) = greedy(
        &one_hot(5, 0, recognizer::vocab::NUM_CLASSES),
        &tiny_vocab(),
    );
    assert_eq!(text, "   ");
    assert!(conf > 0.99);
}

#[test]
fn beam_matches_greedy_on_clear_input() {
    let logits = one_hot(5, 0, recognizer::vocab::NUM_CLASSES);
    let cands = beam_search(&logits, 5, &NoLm, &tiny_vocab());
    assert!(!cands.is_empty());
    assert_eq!(cands[0].text, "   ");
}
