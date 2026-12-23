use std::collections::BTreeMap;
use std::string::String;

use crate::pack::error::Result;

pub fn parse_symbol_table(text: &str) -> Result<BTreeMap<u32, String>> {
    let mut symbols = BTreeMap::new();
    for line in text_lines(text) {
        let (symbol, id) = line
            .rsplit_once('\t')
            .ok_or_else(|| err!(Format, "FST symbol line has no tab: {line:?}"))?;
        let id = id
            .trim()
            .parse::<u32>()
            .map_err(|_| err!(Format, "invalid FST symbol id {id:?}"))?;
        ensure!(
            symbols.insert(id, String::from(symbol)).is_none(),
            Format,
            "duplicate FST symbol id {id}"
        );
    }
    Ok(symbols)
}

/// Python's splitlines also recognizes bare CR and Unicode line boundaries.
/// Keep empty interior lines and bare class names, but not a trailing line.
pub fn text_lines(mut text: &str) -> impl Iterator<Item = &str> {
    core::iter::from_fn(move || {
        if text.is_empty() {
            return None;
        }
        if let Some((index, separator)) = text.char_indices().find(|(_, c)| {
            matches!(
                c,
                '\n' | '\r' | '\x0b' | '\x0c' | '\x1c'
                    ..='\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}'
            )
        }) {
            let line = &text[..index];
            text = &text[index + separator.len_utf8()..];
            if separator == '\r' {
                text = text.strip_prefix('\n').unwrap_or(text);
            }
            Some(line)
        } else {
            let line = text;
            text = "";
            Some(line)
        }
    })
}
