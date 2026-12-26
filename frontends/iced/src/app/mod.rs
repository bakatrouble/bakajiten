//! Application state and the top-level update: `State` groups one sub-state
//! per feature (search, results, article pane, kanji, recognizer, settings,
//! update), `Msg` wraps the feature messages, and `update` routes them.

pub mod dialog;
pub mod focus;
pub mod menu;
pub mod view;

use appcore::settings::Settings;
use iced::Task;

use crate::app::dialog::Dialog;
use crate::features::{article, kana, kanji, recognizer, results, search, settings, update as updates};
use crate::features::recognizer::caret;
use crate::features::{article::Pane, kanji::Kanji, results::Results, search::Search};
use crate::platform;

#[derive(Clone, Debug)]
pub enum Msg {
    Search(search::Msg),
    Results(results::Msg),
    Article(article::Msg),
    Kanji(kanji::Msg),
    Kana(kana::Msg),
    Settings(settings::Msg),
    Data(settings::dictionaries::Msg),
    Update(updates::Msg),
    Recognizer(recognizer::Msg),
    OpenUrl(String),
    OpenDialog(Dialog),
    /// Settings, on the Dictionaries page.
    OpenDictionaries,
    CloseDialog,
    Quit,
    Resized(iced::window::Id, iced::Size),
    Maximized(bool),
    CloseRequested(iced::window::Id),
    WindowClosed(iced::window::Id),
    Copy(String),
    Escape(iced::window::Id),
    CloseToast(u64),
    KeepFocus,
    OsTheme(iced::theme::Mode),
}

pub struct State {
    pub search: Search,
    pub results: Results,
    pub pane: Pane,
    pub kanji: Kanji,
    pub kana: kana::State,
    pub window: platform::window::Main,
    pub theme: iced::Theme,
    pub settings: Settings,
    pub dialog: Dialog,
    pub manager: crate::features::settings::dictionaries::Manager,
    pub update: crate::features::update::Update,
    /// Settings dialog draft: edits land here, Apply copies to `settings`.
    pub settings_ui: crate::features::settings::Ui,
    pub recognizer: crate::features::recognizer::Recognizer,
    pub toasts: Vec<crate::ui::toast::Toast<Msg>>,
    pub toast_id: u64,
    pub os_light: bool,
}

impl State {
    pub fn boot() -> (Self, Task<Msg>) {
        let mut state = Self {
            search: Search::default(),
            results: Results::default(),
            pane: Pane::default(),
            kanji: Kanji::default(),
            kana: kana::State::default(),
            window: platform::window::Main::remembered(),
            theme: shadcn_iced_core::theme::dark().build(),
            settings: Settings::load(),
            dialog: Dialog::None,
            manager: crate::features::settings::dictionaries::Manager::new(),
            update: crate::features::update::Update::default(),
            recognizer: crate::features::recognizer::Recognizer::default(),
            toasts: Vec::new(),
            toast_id: 0,
            os_light: false,
            settings_ui: Default::default(),
        };
        state.apply_theme();
        state.run("");
        let (main, restore) = platform::window::open_main(state.window.track.maximized);
        state.window.main = Some(main);
        let forced = state.force_dictionaries();
        let startup = if state.settings.check_updates {
            state.update.update(updates::Msg::Check { manual: false }).map(Msg::Update)
        } else {
            Task::none()
        };
        let font = crate::platform::fonts::cjk::apply(&state.settings.font);
        (state, Task::batch([restore, startup, forced, font, iced::system::theme().map(Msg::OsTheme)]))
    }

    /// Theme from the setting (System follows the OS mode).
    pub fn apply_theme(&mut self) {
        self.theme = crate::theme::build(self.settings.theme, self.os_light);
    }
}


/// Route one message to its feature (or handle the application-level ones).
pub fn update(state: &mut State, msg: Msg) -> Task<Msg> {
    match msg {
        Msg::Search(m) => return search::update(state, m),
        Msg::Results(m) => return results::update(state, m),
        Msg::Article(m) => return article::update(state, m),
        Msg::Kanji(m) => return kanji::update(state, m),
        Msg::Kana(m) => return kana::update(state, m),
        Msg::Settings(m) => return state.settings_msg(m),
        Msg::Update(m) => return updates::toast::update(state, m),
        Msg::Data(m) => {
            let reloaded = matches!(m, settings::dictionaries::Msg::Reloaded);
            let installed = matches!(&m, settings::dictionaries::Msg::Done(f, Ok(())) if f == settings::dictionaries::HANDWRITING);
            let mut task = state.manager.update(m).map(Msg::Data);
            if installed {
                task = Task::batch([task, state.recognizer.model_installed().map(Msg::Recognizer)]);
            }
            if reloaded {
                let q = state.search.query.clone();
                state.run(&q);
            }
            return task;
        }
        Msg::Recognizer(m @ (recognizer::Msg::Pick(_) | recognizer::Msg::Caret(_))) => return caret::update(state, m),
        Msg::Recognizer(m) => return state.recognizer.update(m).map(Msg::Recognizer),
        Msg::OpenUrl(url) => dialog::open_url(&url),
        Msg::OsTheme(mode) => {
            state.os_light = mode == iced::theme::Mode::Light;
            state.apply_theme();
        }
        Msg::Copy(t) => return iced::clipboard::write(t),
        Msg::Escape(id) => {
            if state.kanji.window == Some(id) {
                return state.close_kanji();
            }
            state.close_dialog();
        }
        Msg::WindowClosed(id) => state.kanji_window_closed(id),
        Msg::OpenDialog(d) => return open_dialog(state, d, false),
        Msg::OpenDictionaries => return open_dialog(state, Dialog::Settings, true),
        Msg::CloseDialog => state.close_dialog(),
        Msg::Quit => {
            platform::window::save(&mut state.window.track);
            return iced::exit();
        }
        Msg::Resized(id, size) => {
            if state.window.main != Some(id) {
                return Task::none();
            }
            state.window.height = size.height;
            state.recognizer.fit((size.width, size.height));
            platform::window::resized(&mut state.window.track, size);
            return platform::window::probe_maximized(id);
        }
        Msg::Maximized(on) => platform::window::maximized(&mut state.window.track, on),
        Msg::CloseRequested(id) => {
            if state.kanji.window == Some(id) {
                return state.close_kanji();
            }
            platform::window::save(&mut state.window.track);
            return iced::exit();
        }
        Msg::CloseToast(id) => state.toasts.retain(|t| t.id != id),
        Msg::KeepFocus => {}
    }
    Task::none()
}

/// Show a dialog; Settings refreshes its draft and the dictionary list.
fn open_dialog(state: &mut State, d: Dialog, dictionaries: bool) -> Task<Msg> {
    use crate::features::settings::SettingsPage;
    if d == Dialog::Settings {
        state.settings_ui.open(&state.settings);
        state.manager.refresh();
        if dictionaries || state.manager.missing_required() {
            state.settings_ui.page = SettingsPage::Dictionaries;
        }
    }
    if d == Dialog::Kana {
        state.recognizer.open = false;
    }
    state.dialog = d;
    if d == Dialog::Settings && state.settings_ui.page == SettingsPage::Dictionaries {
        return state.check_dictionaries();
    }
    Task::none()
}
