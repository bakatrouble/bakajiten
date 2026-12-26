//! bakajiten iced frontend (library: the binary only calls `run`): Elm-style state over `appcore`, widgets
//! from shadcn-iced.
//!
//! Layout: `app` (State, Msg, the routing update, dialogs, view), `features`
//! (one module per feature: its state, Msg, update and views), `platform`
//! (window, fonts, OS integration), `theme`, `ui` (vendored shadcn parts) and
//! `widgets` (our own plus `vendored/`).

pub mod app;
pub mod features;
pub mod platform;
pub mod theme;
pub mod ui;
pub mod widgets;

use features::{article, kana, kanji, recognizer, update};
use shadcn_iced_core::ApplicationExt;

/// Run the application.
pub fn run() -> iced::Result {
    platform::probe::install();
    platform::fonts::cjk::apply_latin(&appcore::settings::Settings::load().latin_font);
    iced::daemon(app::State::boot, app::focus::update, app::view::window_view)
        .title(|s: &app::State, id| app::view::window_title(s, id))
        .theme(|s: &app::State, _| s.theme.clone())
        .subscription(|s: &app::State| {
            let drag = if s.recognizer.dragging() {
                recognizer::Recognizer::pointer().map(app::Msg::Recognizer)
            } else {
                iced::Subscription::none()
            };
            let drawer = if s.pane.drawer.drag.is_some() {
                iced::event::listen_with(|e, _, _| match e {
                    iced::Event::Mouse(iced::mouse::Event::CursorMoved { position }) => Some(app::Msg::Article(article::Msg::DrawerMoved(position.x))),
                    iced::Event::Mouse(iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left)) => Some(app::Msg::Article(article::Msg::DrawerRelease)),
                    _ => None,
                })
            } else {
                iced::Subscription::none()
            };
            let playing = if s.kanji.open.as_ref().is_some_and(|k| k.player.playing) {
                iced::window::frames().map(|t| app::Msg::Kanji(kanji::Msg::Player(kanji::PlayerMsg::Tick(t))))
            } else {
                iced::Subscription::none()
            };
            let kana_playing = if s.dialog == app::dialog::Dialog::Kana && s.kana.player.as_ref().is_some_and(|p| p.playing) {
                iced::window::frames().map(|t| app::Msg::Kana(kana::Msg::Player(kanji::PlayerMsg::Tick(t))))
            } else {
                iced::Subscription::none()
            };
            let slide = if s.sliding() {
                iced::window::frames().map(|t| app::Msg::Article(article::Msg::Tick(t)))
            } else {
                iced::Subscription::none()
            };
            // The silent update check, every hour (the first one is at launch).
            let updates = if s.settings.check_updates {
                iced::time::every(update::CHECK_EVERY).map(|_| app::Msg::Update(update::Msg::Check { manual: false }))
            } else {
                iced::Subscription::none()
            };
            iced::Subscription::batch([platform::window::events(), drag, drawer, slide, playing, kana_playing, updates])
        })
        .scale_factor(|s: &app::State, _| s.settings.scale as f32 / 100.0)
        .font(widgets::icons::BYTES)
        .shadcn_iced()
        .default_font(iced::Font::DEFAULT)
        .run()
}
