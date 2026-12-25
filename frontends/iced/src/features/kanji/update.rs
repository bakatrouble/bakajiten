//! Kanji dialog messages and window handling on the app state: open/close,
//! tab, playback.

use iced::Task;

use super::{KanjiState, Msg, Tab};
use crate::app::{Msg as App, State};
use crate::features::search;

/// Handle one kanji message.
pub fn update(state: &mut State, msg: Msg) -> Task<App> {
    match msg {
        Msg::Tab(t) => state.kanji_tab(t),
        Msg::Strip(i, open) => state.kanji.strips_open[i] = open,
        Msg::Scrolled(v) => state.kanji_scrolled(v),
        Msg::Player(m) => state.kanji_player(m),
        Msg::Close => return state.close_kanji(),
        Msg::Open(text) => return state.open_kanji(&text),
        Msg::WordPick(word) => {
            let close = state.close_kanji();
            return Task::batch([close, search::update(state, search::Msg::Link(word))]);
        }
    }
    Task::none()
}

impl State {
    pub fn kanji_tab(&mut self, t: Tab) {
        if let Some(k) = &mut self.kanji.open {
            k.tab = t;
        }
    }

    pub fn kanji_scrolled(&mut self, v: iced::widget::scrollable::Viewport) {
        if let Some(k) = &mut self.kanji.open {
            k.win.follow(v);
        }
    }

    pub fn kanji_player(&mut self, m: super::PlayerMsg) {
        if let Some(k) = &mut self.kanji.open {
            k.player.update(m, &k.strokes);
        }
    }

    pub fn close_kanji(&mut self) -> Task<App> {
        self.kanji.open = None;
        self.kanji.window.take().map_or_else(Task::none, iced::window::close)
    }

    pub fn open_kanji(&mut self, text: &str) -> Task<App> {
        let Some(k) = KanjiState::open(text, self.search.scope.index()) else {
            return Task::none();
        };
        self.kanji.open = Some(k);
        if self.kanji.window.is_some() {
            return Task::none();
        }
        let (id, task) = crate::platform::window::open_kanji();
        self.kanji.window = Some(id);
        // The dialog belongs to the main window for the desktop.
        match self.window.main {
            Some(main) => Task::batch([task, task_after(crate::platform::transient::child_of(id, main))]),
            None => task,
        }
    }

    /// The OS closed a window: forget the kanji window if it was that one.
    pub fn kanji_window_closed(&mut self, id: iced::window::Id) {
        if self.kanji.window == Some(id) {
            self.kanji.window = None;
            self.kanji.open = None;
        }
    }
}

/// Runs `task` once the windows exist (after the open task's first turn).
fn task_after(task: Task<()>) -> Task<App> {
    task.discard()
}
