use bakajiten_qtbridge::search::*;
use dict::gloss::{GLOSS_JMDICT_MAGIC, gloss_view};

#[test]
fn taberu_prefix() {
    let dir = std::env::var("BAKAJITEN_DATA_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from("/home/user/dev/japdic/data"));
    if !dir.join("jmdict.bin").is_file() {
        eprintln!("skipped: no packed data");
        return;
    }
    let bytes = std::fs::read(dir.join("jmdict.bin")).unwrap();
    let held = gloss_view(&bytes, GLOSS_JMDICT_MAGIC).unwrap();
    let view = held.index;
    let blob = held.blob;
    let hits = search_japanese(view, blob, "たべる", SearchMode::Prefix, 10);
    assert_eq!(hits.len(), 2, "hit count {}", hits.len());
    let entry = decode(view, blob, hits[0].idx).unwrap();
    assert_eq!(heading_of(view, &entry), "食べる");
    let html = meaning_of(view, &entry);
    assert!(html.contains("to eat"), "html: {html}");
}

#[test]
fn display_reading_follows_setting() {
    use bakajiten_qtbridge::settings::Reading;
    assert_eq!(display_reading("たべる", &Reading::Kana), "たべる");
    let hep = display_reading("たべる", &Reading::Hepburn);
    assert!(hep.chars().all(|c| c.is_ascii_alphabetic()), "{hep}");
    // Pure kanji passes through untouched.
    assert_eq!(display_reading("漢字", &Reading::Hepburn), "漢字");
}

#[test]
fn sense_runs_follow_widget_order() {
    let dir = std::env::var("BAKAJITEN_DATA_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from("/home/user/dev/japdic/data"));
    if !dir.join("jmdict.bin").is_file() {
        eprintln!("skipped: no packed data");
        return;
    }
    let bytes = std::fs::read(dir.join("jmdict.bin")).unwrap();
    let held = gloss_view(&bytes, GLOSS_JMDICT_MAGIC).unwrap();
    let (view, blob) = (held.index, held.blob);
    let hits = search_japanese(view, blob, "たべる", SearchMode::Exact, 5);
    assert!(!hits.is_empty());
    let entry = decode(view, blob, hits[0].idx).unwrap();
    let shaped = shaped_senses(view, &entry);
    assert!(!shaped.is_empty());
    let runs = sense_runs(&shaped[0]);
    // Number lead, bold body.
    assert_eq!(runs[0].text, "1. ");
    assert_eq!(runs[0].ink, "body");
    assert!(runs[0].bold);
    // At least one green pos tag with a tip, then the gloss.
    let pos = runs.iter().find(|r| r.ink == "green").expect("pos run");
    assert!(!pos.tip.is_empty(), "tag tip");
    assert!(pos.small);
    let gloss = runs
        .iter()
        .find(|r| r.text.contains("to eat"))
        .expect("gloss run");
    assert_eq!(gloss.ink, "body");
    assert!(gloss.href.is_empty());
    // Meta links carry lookup queries, display keeps the term.
    for r in &runs {
        if !r.href.is_empty() {
            assert_eq!(r.ink, "link");
        }
    }
}
