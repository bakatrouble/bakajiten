//! Text edits at the search field's caret, which the recognizer panel's
//! cursor buttons and candidate picks use. The caret counts characters.

use iced::Task;

use super::{Key, Msg as R};
use crate::app::{Msg, State};

/// Byte offset of the `caret`-th character.
fn byte_at(text: &str, caret: usize) -> usize {
    text.char_indices().nth(caret).map_or(text.len(), |(i, _)| i)
}

/// `text` with `insert` at `caret`, and the caret after it.
pub fn insert(text: &str, caret: usize, insert: &str) -> (String, usize) {
    let at = byte_at(text, caret);
    let mut out = String::with_capacity(text.len() + insert.len());
    out.push_str(&text[..at]);
    out.push_str(insert);
    out.push_str(&text[at..]);
    (out, caret.min(text.chars().count()) + insert.chars().count())
}

/// `text` without the character before `caret`, and the caret after it.
pub fn backspace(text: &str, caret: usize) -> (String, usize) {
    let caret = caret.min(text.chars().count());
    let Some(before) = caret.checked_sub(1) else {
        return (text.to_owned(), 0);
    };
    let (from, to) = (byte_at(text, before), byte_at(text, caret));
    (format!("{}{}", &text[..from], &text[to..]), before)
}

/// The caret moved by `delta` characters, kept inside the text.
pub fn step(text: &str, caret: usize, delta: isize) -> usize {
    caret.saturating_add_signed(delta).min(text.chars().count())
}

/// UTF-16 offset of the `caret`-th character (what `LiveSearch` keeps).
pub fn utf16(text: &str, caret: usize) -> usize {
    text.chars().take(caret).map(char::len_utf16).sum()
}

/// Replaces the field's text and puts the caret at `at`; `search` runs
/// the search at once (a pick or a deletion).
fn edit_text(state: &mut State, text: String, at: usize, search: bool) -> Task<Msg> {
    state.search.text = text;
    state.search.caret = at;
    state.search.selection = None;
    let cursor = utf16(&state.search.text, at);
    let t = state.search.text.clone();
    state.search.live.edit(&t, cursor);
    if search {
        state.submit();
    }
    let prefix = &state.search.text[..byte_at(&state.search.text, at)];
    let graphemes = iced::widget::text_input::Value::new(prefix).len();
    iced::widget::operation::move_cursor_to(crate::features::search::toolbar::SEARCH_ID, graphemes)
}

/// A candidate pick or a cursor button.
pub fn update(state: &mut State, msg: R) -> Task<Msg> {
    match msg {
        R::Pick(c) => {
            let (text, at) = if let Some((start, end)) = state.search.selection {
                let from = byte_at(&state.search.text, start.min(end));
                let to = byte_at(&state.search.text, start.max(end));
                (format!("{}{}{}", &state.search.text[..from], c, &state.search.text[to..]),
                    start.min(end).min(state.search.text.chars().count()) + c.chars().count())
            } else {
                insert(&state.search.text, state.search.caret, &c)
            };
            edit_text(state, text, at, true)
        }
        R::Caret(key) => {
            let (text, at) = match key {
                Key::Backspace => backspace(&state.search.text, state.search.caret),
                Key::Left => (state.search.text.clone(), step(&state.search.text, state.search.caret, -1)),
                Key::Right => (state.search.text.clone(), step(&state.search.text, state.search.caret, 1)),
            };
            edit_text(state, text, at, key == Key::Backspace)
        }
        _ => Task::none(),
    }
}
