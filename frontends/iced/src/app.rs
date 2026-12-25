//! Application state and update (the store): search buffer with the
//! kana IME step and 200 ms debounce, mode/scope/affix options, the
//! result lines and the selected row.

use std::time::Duration;

use crate::dialogs::Dialog;
use crate::window;
use appcore::ime;
use appcore::live_search::LiveSearch;
use appcore::query::{self, Row};
use appcore::settings::Settings;
use appcore::store::{NativeDict, store};
use appcore::window_track::WindowTrack;
use crate::recognizer::caret;
use iced::Task;
use iced_cube::data::virtual_list::{self, Event, Mode};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub enum Msg {
    Edited(String),
    Kana(String, usize),
    SearchDue(u64),
    Submit,
    Mode(bool),
    Scope(Scope),
    Prefix(bool),
    Suffix(bool),
    List(Event<Row>),
    Link(String),
    OpenUrl(String),
    Close,
    OpenDialog(Dialog),
    CloseDialog,
    Quit,
    Resized(iced::window::Id, iced::Size),
    Maximized(bool),
    CloseRequested(iced::window::Id),
    WindowClosed(iced::window::Id),
    Settings(crate::dialogs::settings::Msg),
    Cols(crate::cols::Msg),
    Copy(String),
    KanjiTab(crate::kanji::Tab),
    KanjiStrip(usize, bool),
    WordPick(String),
    Scrolled(iced::widget::scrollable::Viewport),
    KanjiScrolled(iced::widget::scrollable::Viewport),
    Escape(iced::window::Id),
    /// Up (-1) / Down (1) in the main window: moves the selected row.
    Step(iced::window::Id, i32),
    CloseToast(u64),
    KeepFocus,
    /// The search field's caret moved.
    Caret(usize),
    Player(crate::kanji::PlayerMsg),
    Tick(std::time::Instant),
    Data(crate::dictionaries::Msg),
    Update(crate::update::Msg),
    OpenKanji(String),
    CloseKanji,
    Recognizer(crate::recognizer::Msg),
    DrawerGrab,
    DrawerMoved(f32),
    DrawerRelease,
    DrawerHot(bool),
    OsTheme(iced::theme::Mode),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    English,
    Names,
    Kokugo,
}

impl Scope {
    pub const ALL: [Scope; 3] = [Scope::English, Scope::Names, Scope::Kokugo];

    pub fn index(self) -> usize {
        self as usize
    }
}

impl std::fmt::Display for Scope {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(query::scope_name(self.index() as i32))
    }
}

pub struct State {
    pub text: String,
    pub live: LiveSearch,
    pub japanese: bool,
    /// Caret of the search field, in characters.
    pub caret: usize,
    pub scope: Scope,
    pub prefix: bool,
    pub suffix: bool,
    pub list: virtual_list::State<Row>,
    pub dict: Option<Arc<NativeDict>>,
    pub query: String,
    pub status: String,
    pub article: Option<appcore::article::Article>,
    /// Last article while the pane slides out.
    pub ghost: Option<appcore::article::Article>,
    pub slide: f32,
    last_tick: Option<std::time::Instant>,
    pub theme: iced::Theme,
    pub settings: Settings,
    pub dialog: Dialog,
    pub manager: crate::dictionaries::Manager,
    pub update: crate::update::Update,
    pub kanji: Option<crate::kanji::KanjiState>,
    /// Settings dialog draft: edits land here, Apply copies to `settings`.
    pub settings_ui: crate::dialogs::settings::Ui,
    pub win: crate::ui::virtual_table::Window,
    pub cols: crate::cols::Cols,
    pub main_win: Option<iced::window::Id>,
    pub kanji_win: Option<iced::window::Id>,
    /// Parts / Part of accordion flags, kept across kanji and windows.
    pub strips_open: [bool; 2],
    pub recognizer: crate::recognizer::Recognizer,
    pub drawer: crate::article::DrawerUi,
    pub toasts: Vec<crate::ui::toast::Toast<Msg>>,
    pub toast_id: u64,
    pub os_light: bool,
    pub track: WindowTrack,
    /// Live height of the main window (the track only commits on save).
    pub win_h: f32,
}

impl State {
    pub fn boot() -> (Self, Task<Msg>) {
        let mut state = Self {
            text: String::new(),
            live: LiveSearch::default(),
            japanese: true,
            caret: 0,
            scope: Scope::English,
            prefix: true,
            suffix: false,
            list: virtual_list::State::default().with_mode(Mode::Single),
            dict: None,
            query: String::new(),
            status: String::new(),
            article: None,
            ghost: None,
            slide: 0.0,
            last_tick: None,
            theme: shadcn_iced_core::theme::dark().build(),
            settings: Settings::load(),
            dialog: Dialog::None,
            manager: crate::dictionaries::Manager::new(),
            update: crate::update::Update::default(),
            kanji: None,
            recognizer: crate::recognizer::Recognizer::default(),
            drawer: Default::default(),
            toasts: Vec::new(),
            toast_id: 0,
            os_light: false,
            track: window::remembered().1,
            win_h: window::remembered().0.height,
            settings_ui: Default::default(),
            win: Default::default(),
            cols: Default::default(),
            main_win: None,
            kanji_win: None,
            strips_open: [false; 2],
        };
        state.apply_theme();
        state.run("");
        let (main, restore) = window::open_main(state.track.maximized);
        state.main_win = Some(main);
        let forced = state.force_dictionaries();
        let startup = if state.settings.check_updates {
            state.update.update(crate::update::Msg::Check { manual: false }).map(Msg::Update)
        } else {
            Task::none()
        };
        let font = crate::cjk::apply(&state.settings.font);
        (state, Task::batch([restore, startup, forced, font, iced::system::theme().map(Msg::OsTheme)]))
    }

    /// Theme from the setting (System follows the OS mode).
    pub fn apply_theme(&mut self) {
        self.theme = crate::theme::build(self.settings.theme, self.os_light);
    }

    pub fn mode(&self) -> appcore::search::SearchMode {
        query::mode_of(self.prefix, self.suffix)
    }

    /// Run one search for `query` and rebuild the display lines.
    fn run(&mut self, query: &str) {
        let (rows, status): (Vec<Row>, String) = query::execute_search(
            self.scope.index() as i32,
            self.japanese,
            self.prefix,
            self.suffix,
            query,
        );
        self.dict = store()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .scope(self.scope.index());
        self.query = query.to_string();
        self.list.set_items(rows);
        self.status = status;
        self.set_article(None);
    }

    /// Rebuild the article for the selected row.
    pub fn refresh_article(&mut self) {
        let mode = self.mode();
        let next = self.list.selected().first().and_then(|&i| {
            let row = self.list.get(i)?;
            let dict = self.dict.as_ref()?;
            let entry = appcore::search::decode(dict.view(), dict.blob(), row.idx)?;
            Some(appcore::article::build(dict.view(), &entry, &self.query, mode))
        });
        self.set_article(next);
    }

    /// Set or clear the article; a cleared one stays as a ghost while
    /// the pane slides out.
    fn set_article(&mut self, next: Option<appcore::article::Article>) {
        if next.is_none() && self.article.is_some() {
            self.ghost = self.article.take();
        } else {
            self.article = next;
            if self.article.is_some() {
                self.ghost = None;
            }
        }
    }

    /// Slide target: 1 open, 0 closed.
    pub fn slide_target(&self) -> f32 {
        if self.article.is_some() { 1.0 } else { 0.0 }
    }

    pub fn sliding(&self) -> bool {
        (self.slide - self.slide_target()).abs() > f32::EPSILON
    }

    pub(crate) fn submit(&mut self) {
        let raw = self.text.trim().to_string();
        if let Some(q) = query::search_query(&raw, self.japanese) {
            self.run(&q);
        }
    }
}

pub fn update(state: &mut State, msg: Msg) -> Task<Msg> {
    match msg {
        Msg::Edited(_) | Msg::Kana(..) => {
            let (text, at) = match msg {
                Msg::Edited(t) => (t, None),
                Msg::Kana(t, c) => (t, Some(c)),
                _ => unreachable!(),
            };
            state.text = text;
            let cursor = at.unwrap_or_else(|| state.text.encode_utf16().count());
            let generation = state.live.edit(&state.text, cursor);
            return Task::perform(
                async move {
                    tokio::time::sleep(Duration::from_millis(200)).await;
                    generation
                },
                Msg::SearchDue,
            );
        }
        Msg::SearchDue(generation) => {
            let pending = state.japanese
                && ime::pending_at(&ime::u16s(&state.live.raw), state.live.cursor);
            if state.live.due(generation, pending).is_some() {
                state.submit();
            }
        }
        Msg::Submit => state.submit(),
        Msg::Mode(japanese) => {
            state.japanese = japanese;
            state.recognizer.open &= japanese;
            state.text.clear();
            state.live.set("");
            state.run("");
        }
        Msg::Scope(scope) => {
            state.scope = scope;
            state.text.clear();
            state.live.set("");
            state.run("");
        }
        Msg::Prefix(on) => {
            state.prefix = on;
            state.submit();
        }
        Msg::Suffix(on) => {
            state.suffix = on;
            state.submit();
        }
        Msg::List(event) => {
            let before = state.list.selected();
            if matches!(event, Event::Press(..)) {
                state.recognizer.open = false;
            }
            state.list.update(event);
            if state.list.selected() != before {
                state.refresh_article();
            }
        }
        Msg::OpenUrl(url) => crate::dialogs::open_url(&url),
        Msg::Link(href) => {
            state.text = href.clone();
            state.live.set(&href);
            state.submit();
        }
        Msg::Recognizer(m @ (crate::recognizer::Msg::Pick(_) | crate::recognizer::Msg::Caret(_))) => return caret::update(state, m),
        Msg::Recognizer(m) => return state.recognizer.update(m).map(Msg::Recognizer),
        Msg::OsTheme(mode) => {
            state.os_light = mode == iced::theme::Mode::Light;
            state.apply_theme();
        }
        Msg::WordPick(w) => {
            let close = update(state, Msg::CloseKanji);
            return Task::batch([close, update(state, Msg::Link(w))]);
        }
        Msg::KanjiTab(t) => state.kanji_tab(t),
        Msg::KanjiStrip(i, open) => state.strips_open[i] = open,
        Msg::Cols(m) => state.cols.update(m),
        Msg::Scrolled(v) => state.win.follow(v),
        Msg::KanjiScrolled(v) => state.kanji_scrolled(v),
        Msg::Copy(t) => return iced::clipboard::write(t),
        Msg::Step(id, d) => return crate::nav::step(state, id, d),
        Msg::Escape(id) => {
            if state.kanji_win == Some(id) {
                return update(state, Msg::CloseKanji);
            }
            state.close_dialog();
        }
        Msg::Player(m) => state.kanji_player(m),
        Msg::CloseKanji => return state.close_kanji(),
        Msg::OpenKanji(text) => return state.open_kanji(&text),
        Msg::WindowClosed(id) => state.kanji_window_closed(id),
        Msg::Update(m) => return crate::update_toast::update(state, m),
        Msg::Data(m) => {
            let reloaded = matches!(m, crate::dictionaries::Msg::Reloaded);
            let task = state.manager.update(m).map(Msg::Data);
            if reloaded {
                let q = state.query.clone();
                state.run(&q);
            }
            return task;
        }
        Msg::OpenDialog(d) => {
            if d == Dialog::Settings {
                state.settings_ui.open(&state.settings);
            }
            if d == Dialog::Settings {
                state.manager.refresh();
                if state.manager.missing_required() {
                    state.settings_ui.page = crate::dialogs::SettingsPage::Dictionaries;
                }
            }
            state.dialog = d;
            if d == Dialog::Settings && state.settings_ui.page == crate::dialogs::SettingsPage::Dictionaries {
                return state.check_dictionaries();
            }
        }
        Msg::CloseDialog => state.close_dialog(),
        Msg::Quit => {
            window::save(&mut state.track);
            return iced::exit();
        }
        Msg::Resized(id, size) => {
            if state.main_win != Some(id) {
                return Task::none();
            }
            state.win_h = size.height;
            state.recognizer.fit((size.width, size.height));
            window::resized(&mut state.track, size);
            return window::probe_maximized(id);
        }
        Msg::Maximized(on) => window::maximized(&mut state.track, on),
        Msg::CloseRequested(id) => {
            if state.kanji_win == Some(id) {
                return update(state, Msg::CloseKanji);
            }
            window::save(&mut state.track);
            return iced::exit();
        }
        Msg::Settings(m) => return state.settings_msg(m),
        Msg::CloseToast(id) => state.toasts.retain(|t| t.id != id),
        Msg::KeepFocus => {}
        Msg::Caret(at) => state.caret = at,
        m @ (Msg::DrawerGrab | Msg::DrawerMoved(_) | Msg::DrawerRelease | Msg::DrawerHot(_)) => state.drawer.update(&m),
        Msg::Close => {
            let rows: Vec<Row> = state.list.iter().cloned().collect();
            state.list.set_items(rows);
            state.set_article(None);
        }
        Msg::Tick(now) => {
            let dt = state.last_tick.map_or(0.016, |l| now.saturating_duration_since(l).as_secs_f32());
            state.last_tick = Some(now);
            let t = state.slide_target();
            state.slide += (t - state.slide) * (1.0 - (-dt / 0.06).exp());
            if (t - state.slide).abs() < 0.005 {
                state.slide = t;
                state.last_tick = None;
                if t == 0.0 {
                    state.ghost = None;
                }
            }
        }
    }
    Task::none()
}
