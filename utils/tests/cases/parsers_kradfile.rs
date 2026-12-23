use utils::parsers::kradfile::*;

/// EUC-JP bytes of the UTF-8 sample (mirrors real input encoding).
fn euc(s: &str) -> Vec<u8> {
    let (bytes, _, _) = encoding_rs::EUC_JP.encode(s);
    bytes.into_owned()
}

const SAMPLE: &str = "# comment line
亜 : ｜ 一 口

五 : 一 口
";

#[test]
fn lines_comments_and_blanks() {
    let mut out = Vec::new();
    parse_bytes(&euc(SAMPLE), &mut |d| out.push(d)).unwrap();
    assert_eq!(out.len(), 2);
    assert_eq!(out[0].kanji, '亜');
    assert_eq!(out[0].parts, vec!['｜', '一', '口']);
    assert_eq!(out[1].kanji, '五');
    assert_eq!(out[1].parts, vec!['一', '口']);
}

#[test]
fn rejects_garbage() {
    // Invalid EUC-JP (lone 0xFF): no lossy fallback.
    assert!(parse_bytes(b"\xff\xff", &mut |_| {}).is_err());
    // Missing separator.
    assert!(parse_bytes(&euc("亜 ｜ 一\n"), &mut |_| {}).is_err());
    // Multi-char kanji head.
    assert!(parse_bytes(&euc("亜亜 : 一\n"), &mut |_| {}).is_err());
    // Multi-char part.
    assert!(parse_bytes(&euc("亜 : 一口\n"), &mut |_| {}).is_err());
    // Empty parts.
    assert!(parse_bytes(&euc("亜 :\n"), &mut |_| {}).is_err());
    // Empty file is fine (zero entries).
    let mut n = 0;
    parse_bytes(&euc("# only comments\n"), &mut |_| n += 1).unwrap();
    assert_eq!(n, 0);
}
