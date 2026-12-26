//! Required dictionaries: without them the app is useless, so the settings
//! open on launch and cannot be closed until they are installed.

use crate::app::{Msg, State};
use crate::app::dialog::Dialog;
use iced::Task;

impl State {
    /// The settings dialog is open and cannot be closed: required data is
    /// missing.
    pub fn locked(&self) -> bool {
        self.dialog == Dialog::Settings && self.manager.missing_required()
    }

    /// Closes the dialog, unless it is locked.
    pub fn close_dialog(&mut self) {
        if !self.locked() {
            if self.dialog == Dialog::Kana && let Some(player) = &mut self.kana.player {
                player.playing = false;
            }
            self.dialog = Dialog::None;
        }
    }

    /// At launch: opens the settings (on the dictionaries page) when
    /// required data is missing.
    pub fn force_dictionaries(&mut self) -> Task<Msg> {
        self.manager.refresh();
        if self.manager.missing_required() {
            Task::done(Msg::OpenDialog(Dialog::Settings))
        } else {
            Task::none()
        }
    }
}
