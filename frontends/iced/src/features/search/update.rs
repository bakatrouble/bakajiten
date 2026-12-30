//! Search messages: the field with the kana IME step and 200 ms debounce,
//! mode/scope/affix options, and the query that fills the results.

use std::time::Duration;

use appcore::ime;
use appcore::query::{self, Row};
use appcore::store::store;
use iced::Task;

use super::Msg;
use crate::app::{Msg as App, State};

/// Handle one search message.
pub fn update(state: &mut State, msg: Msg) -> Task<App> {
    match msg {
        Msg::Edited(text) => return edited(state, text, None),
        Msg::Kana(text, cursor) => return edited(state, text, Some(cursor)),
        Msg::SearchDue(generation) => {
            let pending = state.search.japanese
                && ime::pending_at(&ime::u16s(&state.search.live.raw), state.search.live.cursor);
            if state.search.live.due(generation, pending).is_some() {
                state.submit();
            }
        }
        Msg::Submit => state.submit(),
        Msg::Mode(japanese) => {
            state.search.japanese = japanese;
            state.recognizer.open &= japanese;
            state.clear_search();
        }
        Msg::Scope(scope) => {
            state.search.scope = scope;
            state.clear_search();
        }
        Msg::Prefix(on) => {
            state.search.prefix = on;
            state.submit();
        }
        Msg::Suffix(on) => {
            state.search.suffix = on;
            state.submit();
        }
        Msg::Caret(at) => {
            state.search.caret = at;
            state.search.selection = None;
        }
        Msg::Selection(at, selection) => {
            state.search.caret = at;
            state.search.selection = selection;
        }
        Msg::Link(href) => {
            state.search.text = href.clone();
            state.search.selection = None;
            state.search.live.set(&href);
            state.submit();
        }
    }
    Task::none()
}

/// The field changed: store the text and start the debounce.
fn edited(state: &mut State, text: String, cursor: Option<usize>) -> Task<App> {
    state.search.text = text;
    state.search.selection = None;
    let cursor = cursor.unwrap_or_else(|| state.search.text.encode_utf16().count());
    let generation = state.search.live.edit(&state.search.text, cursor);
    Task::perform(
        async move {
            tokio::time::sleep(Duration::from_millis(200)).await;
            generation
        },
        |g| App::Search(Msg::SearchDue(g)),
    )
}

impl State {
    pub fn mode(&self) -> appcore::search::SearchMode {
        query::mode_of(self.search.prefix, self.search.suffix)
    }

    /// Run one search for `query` and rebuild the display lines.
    pub(crate) fn run(&mut self, query: &str) {
        let (rows, status): (Vec<Row>, String) = query::execute_search(
            self.search.scope.index() as i32,
            self.search.japanese,
            self.search.prefix,
            self.search.suffix,
            query,
        );
        self.results.dict = store()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .scope(self.search.scope.index());
        self.search.query = query.to_string();
        self.results.list.set_items(rows);
        self.search.status = status;
        self.set_article(None);
    }

    /// Empty the field and the results (mode and scope switches).
    fn clear_search(&mut self) {
        self.search.text.clear();
        self.search.caret = 0;
        self.search.selection = None;
        self.search.live.set("");
        self.run("");
    }

    pub(crate) fn submit(&mut self) {
        let raw = self.search.text.trim().to_string();
        if let Some(q) = query::search_query(&raw, self.search.japanese) {
            self.run(&q);
        }
    }
}
