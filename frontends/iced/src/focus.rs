//! The search field keeps the focus: after every message it takes it back
//! when something else (a table row, a button, the empty window) had it,
//! unless a dialog is open.

use iced::Task;
use iced::widget::operation::{focus, is_focused};

use crate::app::{Msg, State};
use crate::dialogs::Dialog;
use crate::toolbar::SEARCH_ID;

/// Messages that arrive many times a second and never move the focus.
fn noisy(msg: &Msg) -> bool {
    matches!(
        msg,
        Msg::Tick(_) | Msg::Caret(_) | Msg::DrawerMoved(_) | Msg::Scrolled(_) | Msg::KanjiScrolled(_) | Msg::Player(_) | Msg::Recognizer(_) | Msg::Resized(..) | Msg::DrawerHot(_)
    )
}

/// `probe::update`, then the focus back on the search field.
pub fn update(state: &mut State, msg: Msg) -> Task<Msg> {
    let skip = noisy(&msg);
    let before = crate::nav::results_key(state);
    let task = crate::probe::update(state, msg);
    let task = Task::batch([task, crate::nav::reset_on_new_results(state, &before)]);
    if skip || state.dialog != Dialog::None {
        return task;
    }
    // `focus` moves the caret to the end, so only when the field lost it.
    let back = is_focused(SEARCH_ID).then(|focused| if focused { Task::none() } else { focus(SEARCH_ID) });
    Task::batch([task, back])
}
