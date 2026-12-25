//! Keyboard navigation of the results table: Up / Down move the selected
//! row, the article follows, the table scrolls when the row leaves the view.

use iced::Task;
use iced::widget::operation::AbsoluteOffset;
use iced_cube::data::virtual_list::Event;

use crate::app::{Msg, State};
use crate::app::dialog::Dialog;
use crate::ui::virtual_table::STRIDE;

/// Id of the results table's scrollable.
pub const TABLE: &str = "results-table";

/// Moves the selection by `dir` rows (clamped); no-op over dialogs, in
/// other windows or in an empty list.
pub fn step(state: &mut State, id: iced::window::Id, dir: i32) -> Task<Msg> {
    if state.window.main != Some(id) || state.dialog != Dialog::None || state.results.list.is_empty() {
        return Task::none();
    }
    let last = state.results.list.len() - 1;
    let current = state.results.list.selected().first().copied().or_else(|| state.results.list.highlighted());
    let next = match current {
        Some(i) => (i as i64 + i64::from(dir)).clamp(0, last as i64) as usize,
        None if dir < 0 => last,
        None => 0,
    };
    let row = state.results.list.id(next);
    let before = state.results.list.selected();
    state.results.list.update(Event::Press(row, iced::keyboard::Modifiers::empty()));
    if state.results.list.selected() != before {
        state.refresh_article();
    }
    // Rows are `STRIDE` tall from the top of the scrolled content.
    let (top, bottom) = (next as f32 * STRIDE, (next + 1) as f32 * STRIDE);
    let (offset, height) = (state.results.win.offset, state.results.win.height);
    let target = if top < offset {
        top
    } else if bottom > offset + height {
        bottom - height
    } else {
        return Task::none();
    };
    iced::widget::operation::scroll_to(TABLE, AbsoluteOffset { x: 0.0, y: target.max(0.0) })
}

/// What identifies the displayed result set: it changes whenever a search
/// replaces the rows.
pub fn results_key(state: &State) -> (String, usize, usize, bool, bool, bool) {
    (state.search.query.clone(), state.search.scope.index(), state.results.list.len(), state.search.japanese, state.search.prefix, state.search.suffix)
}

/// Scrolls the table back to the top when the rows were replaced.
pub fn reset_on_new_results(state: &State, before: &(String, usize, usize, bool, bool, bool)) -> Task<Msg> {
    if results_key(state) == *before {
        return Task::none();
    }
    iced::widget::operation::scroll_to(TABLE, AbsoluteOffset { x: 0.0, y: 0.0 })
}
