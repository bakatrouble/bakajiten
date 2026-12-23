use utils::parsers::radkfile::*;

/// EUC-JP bytes of the UTF-8 sample (mirrors real input encoding).
fn euc(s: &str) -> Vec<u8> {
    let (bytes, _, _) = encoding_rs::EUC_JP.encode(s);
    bytes.into_owned()
}

const SAMPLE: &str = "# comment line
$ 一 1
丁七三
$ 化 2 js01

$ 刈 4 3331
foobar
";

#[test]
fn sections_comments_blanks_and_codes() {
    let mut out = Vec::new();
    parse_bytes(&euc(SAMPLE), &mut |r| out.push(r)).unwrap();
    assert_eq!(out.len(), 3);
    assert_eq!(out[0].radical, '一');
    assert_eq!(out[0].strokes, 1);
    assert_eq!(out[0].code, None);
    assert_eq!(out[0].kanji, vec!['丁', '七', '三']);
    assert_eq!(out[1].radical, '化');
    assert_eq!(out[1].code.as_deref(), Some("js01"));
    assert!(out[1].kanji.is_empty());
    assert_eq!(out[2].radical, '刈');
    // ASCII body runs parse as chars like anything else.
    assert_eq!(out[2].kanji, vec!['f', 'o', 'o', 'b', 'a', 'r']);
}

#[test]
fn rejects_garbage() {
    // Invalid EUC-JP (lone 0xFF): no lossy fallback.
    assert!(parse_bytes(b"\xff\xff", &mut |_| {}).is_err());
    // Kanji before any header.
    assert!(parse_bytes(&euc("丁丂\n"), &mut |_| {}).is_err());
    // Non-numeric stroke count.
    assert!(parse_bytes(&euc("$ 一 x\n"), &mut |_| {}).is_err());
    // Empty file is fine (zero sections).
    let mut n = 0;
    parse_bytes(&euc("# only comments\n"), &mut |_| n += 1).unwrap();
    assert_eq!(n, 0);
}
