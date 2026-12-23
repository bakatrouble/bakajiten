use dict::romaji::*;

fn hepburn(s: &str) -> String {
    to_romaji(s, RomajiStyle::Hepburn)
}

fn kunrei(s: &str) -> String {
    to_romaji(s, RomajiStyle::Kunrei)
}

#[test]
fn converts_both_schools() {
    // Hepburn core (macrons, shi/chi/tsu/fu/ji).
    assert_eq!(hepburn("たべる"), "taberu");
    assert_eq!(hepburn("すし"), "sushi");
    assert_eq!(hepburn("ちず"), "chizu");
    assert_eq!(hepburn("ふじ"), "fuji");
    assert_eq!(hepburn("せんせい"), "sensei");
    assert_eq!(hepburn("とうきょう"), "tōkyō");
    assert_eq!(hepburn("おおさか"), "ōsaka");
    assert_eq!(hepburn("がくせい"), "gakusei");
    // Kunrei core (si/ti/tu/hu/zi, circumflexes, ei merged).
    assert_eq!(kunrei("すし"), "susi");
    assert_eq!(kunrei("ちず"), "tizu");
    assert_eq!(kunrei("ふじ"), "huzi");
    assert_eq!(kunrei("せんせい"), "sensê");
    assert_eq!(kunrei("とうきょう"), "tôkyô");
    // Geminates, ん rules, digraphs, katakana, long mark.
    assert_eq!(hepburn("きって"), "kitte");
    assert_eq!(hepburn("さっか"), "sakka");
    assert_eq!(hepburn("ほん"), "hon");
    assert_eq!(hepburn("さんぽ"), "sampo");
    assert_eq!(hepburn("ほんやく"), "hon'yaku");
    assert_eq!(hepburn("きょう"), "kyō");
    assert_eq!(hepburn("ラーメン"), "rāmen");
    assert_eq!(hepburn("テラスハウス"), "terasuhausu");
    // Verb endings stay split; noun よう is the exception.
    assert_eq!(hepburn("よう"), "you");
    assert_eq!(hepburn("かう"), "kau");
    assert_eq!(hepburn("おもう"), "omou");
}

#[test]
fn kana_detection() {
    assert!(is_kana("たべる"));
    assert!(is_kana("ア"));
    assert!(!is_kana("食べる"));
    assert!(!is_kana(""));
    assert!(!is_kana("日本語"));
}
