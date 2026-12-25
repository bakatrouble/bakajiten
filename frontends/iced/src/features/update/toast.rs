//! The toast announcing a newer version found by a silent check: the
//! version, a checkbox to ignore it and a button to install it.

use crate::app::{Msg, State};
use crate::features::update::{Msg as U, current};
use crate::ui::checkbox::checkbox;
use crate::ui::toast::{Kind, Toast};
use iced::widget::{column, text};
use std::time::Duration;

const TITLE: &str = "Update available";

/// Runs an update message, then keeps the toast in step with it.
pub fn update(state: &mut State, msg: U) -> iced::Task<Msg> {
    // Silent checks, and what one found, are void while the setting is off.
    if !state.settings.check_updates && matches!(msg, U::Check { manual: false } | U::Checked { manual: false, .. }) {
        return iced::Task::none();
    }
    let install = matches!(msg, U::Install);
    let task = state.update.update(msg).map(Msg::Update);
    if install {
        dismiss(state);
    }
    sync(state);
    if std::mem::take(&mut state.update.up_to_date) {
        state.toast_id += 1;
        let toast = Toast::new(state.toast_id, "No updates")
            .kind(Kind::Success)
            .description(format!("bakajiten {} is the latest version.", current()));
        state.toasts.push(toast);
    }
    task
}

/// Shows or refreshes the toast when the update state asks for it.
fn sync(state: &mut State) {
    if !std::mem::take(&mut state.update.announce) {
        return;
    }
    let Some(found) = state.update.announced.clone() else { return };
    let ignore = state.update.ignore;
    let intro = format!("bakajiten {} is available (you have {}).", found.version, current());
    let mut toast = Toast::new(0, TITLE)
        .kind(Kind::Info)
        // Stays until it is dismissed or the update is installed.
        .timeout(Duration::from_secs(24 * 60 * 60))
        .content(move || {
            column![
                text(intro.clone()).size(14),
                checkbox(ignore).label("Ignore this version").on_toggle(|_| Msg::Update(U::ToggleIgnore)),
            ]
            .spacing(8)
            .into()
        });
    if found.asset.is_some() {
        toast = toast.action("Install", Msg::Update(U::Install));
    }
    match state.toasts.iter_mut().find(|t| t.title == TITLE) {
        // The same toast, so that it does not slide in again.
        Some(open) => {
            toast.id = open.id;
            *open = toast;
        }
        None => {
            state.toast_id += 1;
            toast.id = state.toast_id;
            state.toasts.push(toast);
        }
    }
}

/// Removes the toast (the install started).
fn dismiss(state: &mut State) {
    state.toasts.retain(|t| t.title != TITLE);
}
