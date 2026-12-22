//! Cursor-anchored IME step for the QML search field.
//!
//! Direct port of `KanaInput::eventFilter`'s convertible branch
//! (`frontends/qt/src/widgets/input/KanaInput.cpp`): the buffer
//! holds display-domain text and conversion touches only the
//! maximal trailing ASCII `[A-Za-z'-]` run ending at the cursor.
//! Offsets are UTF-16 units, matching QML string indexing and
//! `cursorPosition`. Total and infallible like the engine.

use dict::kana::convert::{display as kana_display, has_pending_tail};

pub fn u16s(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

fn from_u16(units: &[u16]) -> String {
    String::from_utf16_lossy(units)
}

/// Convertible keystroke (Qt gate): ASCII letters plus `-` and `/`.
/// `'` extends runs but is never convertible itself.
/// ASCII run character: letters, `-`, `'`.
fn is_run_unit(c: u16) -> bool {
    c < 128 && ((c as u8).is_ascii_alphabetic() || c == b'-' as u16 || c == b'\'' as u16)
}

/// Start of the maximal ASCII romaji run ending at `cursor`.
pub fn run_start(text: &[u16], cursor: usize) -> usize {
    let mut s = cursor.min(text.len());
    while s > 0 && is_run_unit(text[s - 1]) {
        s -= 1;
    }
    s
}

/// Live mora at `cursor` (the modal gate).
pub fn pending_at(text: &[u16], cursor: usize) -> bool {
    let c = cursor.min(text.len());
    let s = run_start(text, c);
    s < c && has_pending_tail(&from_u16(&text[s..c]))
}

/// Keystroke outcome: the new buffer, the new cursor, and whether
/// the field consumed the key (native handling otherwise).
/// Backspace always falls through: the native delete removes one
/// display character whole and the buffer re-syncs verbatim.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ImeEdit {
    pub text: String,
    pub cursor: usize,
    pub handled: bool,
}

fn untouched(text: &[u16], cursor: usize, handled: bool) -> ImeEdit {
    ImeEdit {
        text: from_u16(text),
        cursor: cursor.min(text.len()),
        handled,
    }
}

pub fn type_key(text: &str, cursor: usize, key: &str) -> ImeEdit {
    let t = u16s(text);
    let c = cursor.min(t.len());
    let mut chars = key.chars();
    let kc = match (chars.next(), chars.next()) {
        (Some(k), None) => k,
        _ => return untouched(&t, c, pending_at(&t, c)),
    };
    // Single ASCII convertible: extend the run at the cursor.
    if kc.is_ascii_alphabetic() || kc == '-' || kc == '/' {
        let s = run_start(&t, c);
        let mut run = from_u16(&t[s..c]);
        run.push(kc.to_ascii_lowercase());
        let conv = kana_display(&run);
        let conv_units: Vec<u16> = conv.encode_utf16().collect();
        let mut out = Vec::with_capacity(t.len() + conv_units.len());
        out.extend_from_slice(&t[..s]);
        out.extend_from_slice(&conv_units);
        out.extend_from_slice(&t[c..]);
        return ImeEdit {
            text: from_u16(&out),
            cursor: s + conv_units.len(),
            handled: true,
        };
    }
    // Anything else (arrows, space, return, `'`, kana): modal
    // while the run at the cursor is pending, native otherwise.
    untouched(&t, c, pending_at(&t, c))
}

/// Selection replacement entry (desktop parity): drop the range
/// first when the key is convertible, then type at the drop point;
/// Backspace deletes natively in QML, so the field only routes
/// convertible keys here. Pending at either end swallows the key
/// (buffer and cursor untouched).
pub fn replace_selection(
    text: &str,
    start: usize,
    end: usize,
    cursor: usize,
    key: &str,
) -> ImeEdit {
    let t = u16s(text);
    let len = t.len();
    let (mut s, mut e) = (start.min(len), end.min(len));
    if s > e {
        core::mem::swap(&mut s, &mut e);
    }
    let c = cursor.min(len);
    if pending_at(&t, s) || pending_at(&t, e) {
        return untouched(&t, c, true);
    }
    let mut chars = key.chars();
    match (chars.next(), chars.next()) {
        (Some(k), None) if k.is_ascii_alphabetic() || k == '-' || k == '/' => {
            let mut dropped = Vec::with_capacity(t.len());
            dropped.extend_from_slice(&t[..s]);
            dropped.extend_from_slice(&t[e..]);
            let mut step = type_key(&from_u16(&dropped), s, key);
            step.handled = true;
            step
        }
        _ => untouched(&t, c, false),
    }
}
