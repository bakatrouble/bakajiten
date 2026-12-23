//! Artifact version provenance: KanjiVG release tags (`r20260714`
//! in `version.txt`), kanjidic2 creation dates, and the single date
//! version stamped per artifact. Dates are `YYYY-MM-DD` throughout;
//! comparisons are lexicographic over valid dates only — anything
//! else counts as unknown and loses.

/// KanjiVG release tag to ISO date (`r20260714` → `2026-07-14`).
/// Anything else (missing file markers, garbage) is `None`: pack
/// stamps `unknown` instead of a lie.
pub fn kanjivg_release_date(tag: &str) -> Option<String> {
    let digits = tag.trim().strip_prefix('r')?;
    if digits.len() != 8 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let (y, m, d) = (&digits[0..4], &digits[4..6], &digits[6..8]);
    let month: u32 = m.parse().ok()?;
    let day: u32 = d.parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    Some(format!("{y}-{m}-{d}"))
}

/// Valid stamped date: exactly `YYYY-MM-DD` digits.
fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && s[..4].bytes().all(|c| c.is_ascii_digit())
        && s[5..7].bytes().all(|c| c.is_ascii_digit())
        && s[8..].bytes().all(|c| c.is_ascii_digit())
}

/// Latest of two optional source dates (`YYYY-MM-DD` only —
/// anything else is ignored).
pub fn latest_date(a: Option<&str>, b: Option<&str>) -> Option<String> {
    [a, b]
        .into_iter()
        .flatten()
        .filter(|s| is_date(s))
        .max()
        .map(str::to_string)
}

/// Single kanji date version: the latest of the KanjiVG release and
/// kanjidic2 creation stamps. Unknown sides lose; both unknown
/// stays `unknown`.
pub fn kanji_version(kanjivg: &str, kanjidic2: &str) -> String {
    latest_date(Some(kanjivg), Some(kanjidic2)).unwrap_or_else(|| "unknown".to_string())
}
