//! Raw streaming parser for EDRDG `radkfile` (multi-radical lookup data).
//!
//! `radkfile` inverts `kradfile`: each section is headed by a `$`
//! line identifying one kanji element (radical), followed by its
//! stroke count and optionally either the JIS X 0212 code of the
//! kanji whose glyph better depicts the element or an image filename
//! (used by the WWWJDIC server). Every other line carrying kanji
//! belongs to the previously identified element:
//!
//! ```text
//! $ 一 1
//! 丁七三上下…
//! ```
//!
//! Each body character is one kanji containing the radical. The
//! optional 4th header field is kept literally.
//!
//! The file is EUC-JP; decoding happens up front (56 KB — no reason
//! to stream bytes). Raw means raw: no normalization, no validation
//! beyond structure. Entry points: [`parse_file`] (callback per
//! radical), [`parse_bytes`] (EUC-JP input, e.g. tests).

use std::path::Path;

use super::error::{Error, Result};

/// One radical section: the radical, its stroke count, and every
/// kanji listed under it, in file order.
#[derive(Debug, Clone)]
pub struct Radical {
    /// The radical itself (single char).
    pub radical: char,
    /// Stroke count from the `$` header.
    pub strokes: u32,
    /// Optional 4th header field: JIS X 0212 code or image filename,
    /// kept raw.
    pub code: Option<String>,
    /// Kanji containing this radical, in file order.
    pub kanji: Vec<char>,
}

/// Stream-parse a file, calling `emit` once per radical section.
/// Constant memory regardless of file size.
pub fn parse_file(path: &Path, emit: impl FnMut(Radical)) -> Result<()> {
    let bytes = std::fs::read(path)?;
    parse_bytes(&bytes, emit)
}

/// Decode EUC-JP bytes and stream-parse them, calling `emit` once per
/// radical section. undecodable bytes fail (no lossy fallback —
/// silent mojibake would poison the converter).
pub fn parse_bytes(bytes: &[u8], mut emit: impl FnMut(Radical)) -> Result<()> {
    let (text, _, had_errors) = encoding_rs::EUC_JP.decode(bytes);
    if had_errors {
        return Err(Error::Bad("radkfile is not valid EUC-JP".into()));
    }
    parse_inner(&text, &mut emit)
}

fn parse_inner(text: &str, emit: &mut dyn FnMut(Radical)) -> Result<()> {
    let mut current: Option<Radical> = None;
    for (n, raw) in text.lines().enumerate() {
        let line = raw.trim();
        // Blank lines (none in the wild, tolerated) and comments.
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(head) = line.strip_prefix('$') {
            if let Some(prev) = current.take() {
                emit(prev);
            }
            current = Some(parse_header(head, n + 1)?);
        } else {
            let Some(cur) = current.as_mut() else {
                return Err(Error::Bad(format!(
                    "line {}: kanji outside any radical",
                    n + 1
                )));
            };
            // One token per line in the wild; split defensively so
            // multi-run lines still parse, and every char is one kanji.
            for run in line.split_whitespace() {
                cur.kanji.extend(run.chars());
            }
        }
    }
    if let Some(prev) = current.take() {
        emit(prev);
    }
    Ok(())
}

/// One `$` header: `<radical> <strokes> [code?]`.
fn parse_header(head: &str, lineno: usize) -> Result<Radical> {
    let mut parts = head.split_whitespace();
    let err = |m: &str| Error::Bad(format!("line {lineno}: {m}"));
    let rad = parts.next().ok_or_else(|| err("empty radical header"))?;
    if rad.chars().count() != 1 {
        return Err(err(&format!("radical is not one char: {rad:?}")));
    }
    let strokes: u32 = parts
        .next()
        .ok_or_else(|| err("radical header lacks stroke count"))?
        .parse()
        .map_err(|_| err("radical stroke count is not a number"))?;
    let code = parts.next().map(str::to_string);
    if parts.next().is_some() {
        return Err(err("radical header has extra fields"));
    }
    let radical = rad
        .chars()
        .next()
        .ok_or_else(|| err("radical is not one char"))?;
    Ok(Radical {
        radical,
        strokes,
        code,
        kanji: Vec::new(),
    })
}
