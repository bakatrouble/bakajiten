//! Results table messages: row selection, column widths, scrolling and
//! the keyboard steps.

use iced::Task;
use iced_cube::data::virtual_list::Event;

use super::Msg;
use crate::app::{Msg as App, State};
use crate::features::search::nav;

/// Handle one results message.
pub fn update(state: &mut State, msg: Msg) -> Task<App> {
    match msg {
        Msg::List(event) => {
            let before = state.results.list.selected();
            if matches!(event, Event::Press(..)) {
                state.recognizer.open = false;
            }
            state.results.list.update(event);
            if state.results.list.selected() != before {
                state.refresh_article();
            }
        }
        Msg::Cols(m) => state.results.cols.update(m),
        Msg::Scrolled(v) => state.results.win.follow(v),
        Msg::Step(id, dir) => return nav::step(state, id, dir),
    }
    Task::none()
}
