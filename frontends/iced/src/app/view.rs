//! Window composition: toolbar, results with the article pane over them,
//! status line, dialogs and the recognizer overlay.

use crate::ui::dialog::dialog;
use iced::widget::{column, container, text};
use iced::{Element, Fill};

use crate::app::{Msg, State};
use crate::app::dialog::Dialog;
use crate::features::results::results;
use crate::features::search::toolbar::toolbar;

/// The one open dialog (built only when open) over `base`.
fn dialogs<'a>(state: &'a State, base: Element<'a, Msg>) -> Element<'a, Msg> {
    let (title, width, content, close): (String, f32, Element<'a, Msg>, Msg) = match state.dialog {
        Dialog::About => ("About bakajiten".into(), 440.0, crate::app::dialog::about(&state.theme), Msg::CloseDialog),
        Dialog::Settings => ("Settings".into(), crate::features::settings::MAX_WIDTH, crate::features::settings::settings(&state.settings_ui, &state.manager, state.window.height), Msg::CloseDialog),
        Dialog::Kana => ("Kana tables".into(), 1400.0, crate::features::kana::view(&state.kana, state.window.height), Msg::CloseDialog),
        Dialog::None if state.update.visible() => (
            crate::features::update::title(&state.update).into(),
            440.0,
            crate::features::update::view(&state.update),
            Msg::Update(if state.update.installing() { crate::features::update::Msg::Noop } else { crate::features::update::Msg::Later }),
        ),
        // Always wrapped, so opening a dialog keeps the base's widget state
        // (the article drawer must not slide in again).
        Dialog::None => return dialog(base, false).into(),
    };
    let closable = !state.update.installing();
    let dialog = dialog(base, true).width(width).title(title).content(content).on_close(close).close_button(closable);
    let dialog = if state.locked() { dialog.locked("Required dictionaries are missing") } else { dialog };
    dialog.into()
}

/// Per-window view: the kanji window shows its own content, any
/// other window is the main one.
pub fn window_view(state: &State, id: iced::window::Id) -> Element<'_, Msg> {
    match (&state.kanji.open, state.kanji.window) {
        (Some(k), Some(w)) if w == id => crate::features::kanji::standalone(k, state.kanji.strips_open, &state.theme),
        _ => view(state),
    }
}

pub fn window_title(state: &State, id: iced::window::Id) -> String {
    match (&state.kanji.open, state.kanji.window) {
        (Some(k), Some(w)) if w == id => crate::features::kanji::title(k),
        _ => "bakajiten".into(),
    }
}

/// Main window content.
pub fn view(state: &State) -> Element<'_, Msg> {
    let body = crate::features::article::drawer(state, results(state));
    let body = iced::widget::container(body).height(Fill);
    let main = column![
        crate::app::menu::bar(),
        column![toolbar(state), body, text(&state.search.status).size(12)].spacing(10).padding(12)
    ];
    let main = Element::from(main);
    let main = dialogs(state, main);
    crate::ui::toast::toaster(recog_overlay(state, main), &state.toasts, Msg::CloseToast).into()
}

/// Floating handwriting panel over the window, under the pen button
/// by default; the rest of the app stays interactive.
fn recog_overlay<'a>(state: &'a State, base: Element<'a, Msg>) -> Element<'a, Msg> {
    // Always a stack, so opening the panel keeps the base's widget state
    // (the table's scroll position).
    if !state.recognizer.open {
        return iced::widget::stack![base, iced::widget::space()].into();
    }
    let (x, y) = state.recognizer.pos.unwrap_or(crate::features::recognizer::DEFAULT_POS);
    // The panel takes every pointer event over it: nothing reaches the page
    // beneath (no hover, tooltips, clicks or scrolling).
    let noop = || Msg::Update(crate::features::update::Msg::Noop);
    let card = iced::widget::mouse_area(crate::features::recognizer::view::panel(&state.recognizer, state.manager.present(crate::features::settings::dictionaries::HANDWRITING)))
        .interaction(iced::mouse::Interaction::Idle)
        .on_press(noop())
        .on_release(noop())
        .on_right_press(noop())
        .on_middle_press(noop())
        .on_double_click(noop())
        .on_scroll(move |_| noop());
    let panel = container(card)
        .width(Fill)
        .height(Fill)
        .padding(iced::Padding { top: y.max(0.0), left: x.max(0.0), right: 0.0, bottom: 0.0 });
    iced::widget::stack![base, panel].into()
}
