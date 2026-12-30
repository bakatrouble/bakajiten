//! The search field and its options: toolbar and result-row navigation.

pub mod nav;
pub mod scope;
pub mod toolbar;
mod update;

pub use scope::Scope;
pub use update::update;

use appcore::live_search::LiveSearch;

/// The search field, its options and the last query that ran.
pub struct Search {
    pub text: String,
    pub live: LiveSearch,
    pub japanese: bool,
    /// Caret of the search field, in characters.
    pub caret: usize,
    /// Selected character range, if any.
    pub selection: Option<(usize, usize)>,
    pub scope: Scope,
    pub prefix: bool,
    pub suffix: bool,
    /// The query the results belong to.
    pub query: String,
    pub status: String,
}

impl Default for Search {
    fn default() -> Self {
        Self {
            text: String::new(),
            live: LiveSearch::default(),
            japanese: true,
            caret: 0,
            selection: None,
            scope: Scope::English,
            prefix: true,
            suffix: false,
            query: String::new(),
            status: String::new(),
        }
    }
}

/// Messages of the search field and its options.
#[derive(Clone, Debug)]
pub enum Msg {
    Edited(String),
    /// The kana field's text and caret (in characters).
    Kana(String, usize),
    /// The debounce of the given edit generation elapsed.
    SearchDue(u64),
    Submit,
    Mode(bool),
    Scope(Scope),
    Prefix(bool),
    Suffix(bool),
    /// The search field's caret moved.
    Caret(usize),
    /// Active caret and selected range reported by the search field.
    Selection(usize, Option<(usize, usize)>),
    /// A link of an article: search its target.
    Link(String),
}
