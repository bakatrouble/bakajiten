//! Kanji window handling on the app state: open/close, tab, playback.

use iced::Task;

use super::{KanjiState, Tab};
use crate::app::{Msg, State};

impl State {
    pub fn kanji_tab(&mut self, t: Tab) {
        if let Some(k) = &mut self.kanji {
            k.tab = t;
        }
    }

    pub fn kanji_scrolled(&mut self, v: iced::widget::scrollable::Viewport) {
        if let Some(k) = &mut self.kanji {
            k.win.follow(v);
        }
    }

    pub fn kanji_player(&mut self, m: super::PlayerMsg) {
        if let Some(k) = &mut self.kanji {
            k.player.update(m, &k.strokes);
        }
    }

    pub fn close_kanji(&mut self) -> Task<Msg> {
        self.kanji = None;
        self.kanji_win.take().map_or_else(Task::none, iced::window::close)
    }

    pub fn open_kanji(&mut self, text: &str) -> Task<Msg> {
        let Some(k) = KanjiState::open(text, self.scope.index()) else {
            return Task::none();
        };
        self.kanji = Some(k);
        if self.kanji_win.is_some() {
            return Task::none();
        }
        let (id, task) = crate::window::open_kanji();
        self.kanji_win = Some(id);
        // The dialog belongs to the main window for the desktop.
        match self.main_win {
            Some(main) => Task::batch([task, task_after(crate::transient::child_of(id, main))]),
            None => task,
        }
    }

    /// The OS closed a window: forget the kanji window if it was that one.
    pub fn kanji_window_closed(&mut self, id: iced::window::Id) {
        if self.kanji_win == Some(id) {
            self.kanji_win = None;
            self.kanji = None;
        }
    }
}

/// Runs `task` once the windows exist (after the open task's first turn).
fn task_after(task: Task<()>) -> Task<Msg> {
    task.discard()
}
