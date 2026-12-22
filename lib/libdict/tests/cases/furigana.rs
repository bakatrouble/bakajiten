use dict::furigana::*;

fn texts(head: &str, reading: &str) -> Option<Vec<String>> {
    segment(head, reading).map(|spans| {
        spans
            .iter()
            .map(|s| format!("{}/{}", s.text, s.ruby))
            .collect()
    })
}

#[test]
fn segment_traces() {
    assert_eq!(
        texts("食べる", "たべる"),
        Some(vec!["食/た".into(), "べる/".into()])
    );
    assert_eq!(
        texts("お母さん", "おかあさん"),
        Some(vec!["お/".into(), "母/かあ".into(), "さん/".into()])
    );
    assert_eq!(texts("今日", "きょう"), Some(vec!["今日/きょう".into()]));
    assert_eq!(
        texts("限り限り", "ぎりぎり"),
        Some(vec![
            "限/ぎ".into(),
            "り/".into(),
            "限/ぎ".into(),
            "り/".into()
        ])
    );
    assert_eq!(
        texts("ガリ勉", "がりべん"),
        Some(vec!["ガリ/".into(), "勉/べん".into()])
    );
    assert_eq!(
        texts("掻っ攫う", "かっさらう"),
        Some(vec![
            "掻/か".into(),
            "っ/".into(),
            "攫/さら".into(),
            "う/".into()
        ])
    );
    assert_eq!(
        texts("窺う", "うかがう"),
        Some(vec!["窺/うかが".into(), "う/".into()])
    );
    // Kana-only: nothing to annotate.
    assert_eq!(texts("たべる", "たべる"), None);
    assert_eq!(texts("テーブル", "テーブル"), None);
    // Mismatched pairs: fallback.
    assert_eq!(texts("たべる", "のむ"), None);
    assert_eq!(texts("食べる", "のむ"), None);
    assert_eq!(texts("", "たべる"), None);
    assert_eq!(texts("食べる", ""), None);
    // Punctuation aligns literally, per part.
    assert_eq!(
        texts("合うも不思議、合わぬも不思議", "あうもふしぎ、あわぬもふしぎ"),
        Some(vec![
            "合/あ".into(),
            "うも/".into(),
            "不思議/ふしぎ".into(),
            "、/".into(),
            "合/あ".into(),
            "わぬも/".into(),
            "不思議/ふしぎ".into()
        ])
    );
    // Misaligned punctuation still fails.
    assert_eq!(texts("食べる、", "たべる"), None);
    assert_eq!(texts("食べる", "たべる、"), None);
    assert_eq!(texts("食べる。", "たべる、"), None);
}
