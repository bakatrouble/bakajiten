//! Inline meaning-run HTML rendering for shaped rows.

use crate::search::shaped_senses;
use dict::gloss::{ArchivedDictIndex, EntryRecord};

use super::{RowTheme, esc, inks};

/// Inline meaning runs (`1. pos gloss field  2. …`, zkanji order:
/// number, pos green, misc dim (`uk` → red `kana`), gloss, field
/// blue, inflection lead green).
///
/// Tag runs render one step smaller than the main text (RunLabel
/// parity — the article paints tags at 8pt against a 10pt body).
/// Returns the HTML plus plain-text tag spans `(start, end, tip)`
/// so the table can tooltip the tag under the cursor (`TextEdit`
/// rich text carries no per-run tips of its own).
pub fn meaning_runs_html(
    view: &ArchivedDictIndex,
    entry: &EntryRecord,
    inflection: &str,
    theme: &RowTheme,
) -> (String, Vec<(u32, u32, String)>) {
    let (green, blue, red, dim) = inks(theme);
    let mut out = String::new();
    let mut plain_len: u32 = 0;
    let mut spans: Vec<(u32, u32, String)> = Vec::new();
    // Plain-text append kept in lockstep with the HTML so span
    // offsets index the rendered text `positionAt` resolves.
    let push = |out: &mut String, plain_len: &mut u32, html: String, plain: &str| {
        out.push_str(&html);
        *plain_len += plain.encode_utf16().count() as u32;
    };
    if !inflection.is_empty() {
        let lead = format!("<font color=\"{green}\">{}</font> ", esc(inflection));
        push(&mut out, &mut plain_len, lead, &format!("{inflection} "));
    }
    // One small run per tag label; each label maps its own tip.
    let tags = |out: &mut String,
                plain_len: &mut u32,
                spans: &mut Vec<(u32, u32, String)>,
                pairs: &[(String, String)],
                color: &String| {
        if pairs.is_empty() {
            return;
        }
        let mut html = String::new();
        let mut plain = String::new();
        for (i, (label, tip)) in pairs.iter().enumerate() {
            let start = *plain_len + plain.encode_utf16().count() as u32;
            let end = start + label.encode_utf16().count() as u32;
            spans.push((start, end, tip.clone()));
            html.push_str(&format!(
                "<font size=\"-1\" color=\"{color}\">{}</font>",
                esc(label)
            ));
            plain.push_str(label);
            if i + 1 < pairs.len() {
                html.push_str(", ");
                plain.push_str(", ");
            }
        }
        html.push(' ');
        plain.push(' ');
        push(out, plain_len, html, &plain);
    };
    for sense in shaped_senses(view, entry) {
        let head = format!("{}. ", sense.n);
        push(&mut out, &mut plain_len, head.clone(), &head);
        tags(&mut out, &mut plain_len, &mut spans, &sense.pos, &green);
        if !sense.misc.is_empty() {
            let mut html = String::new();
            let mut plain = String::new();
            for (i, (label, tip)) in sense.misc.iter().enumerate() {
                let start = plain_len + plain.encode_utf16().count() as u32;
                let end = start + label.encode_utf16().count() as u32;
                spans.push((start, end, tip.clone()));
                // `uk` reads red downstream (Widgets run parity).
                let color = if label == "kana" { &red } else { &dim };
                html.push_str(&format!(
                    "<font size=\"-1\" color=\"{color}\">{}</font>",
                    esc(label)
                ));
                plain.push_str(label);
                if i + 1 < sense.misc.len() {
                    html.push_str(", ");
                    plain.push_str(", ");
                }
            }
            html.push(' ');
            plain.push(' ');
            push(&mut out, &mut plain_len, html, &plain);
        }
        push(
            &mut out,
            &mut plain_len,
            esc(&sense.glosses),
            &sense.glosses,
        );
        if !sense.field.is_empty() {
            push(&mut out, &mut plain_len, String::from(" "), " ");
            tags(&mut out, &mut plain_len, &mut spans, &sense.field, &blue);
        }
        push(&mut out, &mut plain_len, String::from("  "), "  ");
    }
    (out.trim_end().to_string(), spans)
}
