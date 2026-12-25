//! Applying the settings dialog's edits as they happen.

use iced::Task;

use crate::app::{Msg as App, State};
use crate::ui::toast::{Kind, Toast};

use super::Msg;
use crate::features::settings::SettingsPage;

impl State {
    /// Look for newer dictionaries (when the page opens).
    pub fn check_dictionaries(&mut self) -> Task<App> {
        self.manager.update(super::dictionaries::Msg::Check).map(App::Data)
    }

    /// Copy the draft to the applied settings, persist and apply.
    pub fn apply_settings(&mut self) -> Task<App> {
        let font_changed = self.settings.font != self.settings_ui.draft.font;
        if self.settings.latin_font != self.settings_ui.draft.latin_font {
            crate::platform::fonts::cjk::apply_latin(&self.settings_ui.draft.latin_font);
        }
        self.settings = self.settings_ui.draft.clone();
        self.settings.save();
        self.apply_theme();
        if font_changed { crate::platform::fonts::cjk::apply(&self.settings.font) } else { Task::none() }
    }

    /// A settings edit: the draft changes, and when it now differs from
    /// the applied settings they are applied, saved and announced. The
    /// scale slider only changes the draft while dragged.
    pub fn settings_msg(&mut self, m: Msg) -> Task<App> {
        let dragging = matches!(m, Msg::Scale(_));
        let opens_dictionaries = matches!(m, Msg::Page(SettingsPage::Dictionaries)) && self.settings_ui.page != SettingsPage::Dictionaries;
        let mut task = self.settings_ui.update(m).map(App::Settings);
        if opens_dictionaries {
            task = Task::batch([task, self.check_dictionaries()]);
        }
        if dragging || self.settings_ui.draft == self.settings {
            return task;
        }
        let font = self.apply_settings();
        self.toasts.retain(|t| t.title != SAVED);
        self.toast_id += 1;
        let toast = Toast::new(self.toast_id, SAVED).kind(Kind::Success).timeout(std::time::Duration::from_secs(2));
        self.toasts.push(toast);
        Task::batch([task, font])
    }
}

const SAVED: &str = "Settings saved";
