//! bakajiten iced frontend (library: the binary only calls `run`): Elm-style state over `appcore`, widgets
//! from shadcn-iced. Rebuild of the Qt Quick UI, one slice at a time.

pub mod app;
pub mod cols;
pub mod cjk;
pub mod dialogs;
pub mod menu;
pub mod nav;
pub mod probe;
pub mod focus;
pub mod fallback;
pub mod recognizer;
pub mod theme;
pub mod transient;
pub mod window;
pub mod article;
pub mod required;
pub mod ui;
pub mod update_toast;
pub mod widgets;
pub use dialogs::update;
pub use widgets::icons;
pub mod lines;
pub mod results;
pub mod toolbar;
pub mod view;

use dialogs::kanji;
pub use dialogs::settings::dictionaries;
use shadcn_iced_core::ApplicationExt;

/// Run the application.
pub fn run() -> iced::Result {
    probe::install();
    cjk::apply_latin(&appcore::settings::Settings::load().latin_font);
    iced::daemon(app::State::boot, focus::update, view::window_view)
        .title(|s: &app::State, id| view::window_title(s, id))
        .theme(|s: &app::State, _| s.theme.clone())
        .subscription(|s: &app::State| {
            let drag = if s.recognizer.dragging() {
                recognizer::Recognizer::pointer().map(app::Msg::Recognizer)
            } else {
                iced::Subscription::none()
            };
            let drawer = if s.drawer.drag.is_some() {
                iced::event::listen_with(|e, _, _| match e {
                    iced::Event::Mouse(iced::mouse::Event::CursorMoved { position }) => Some(app::Msg::DrawerMoved(position.x)),
                    iced::Event::Mouse(iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left)) => Some(app::Msg::DrawerRelease),
                    _ => None,
                })
            } else {
                iced::Subscription::none()
            };
            let playing = if s.kanji.as_ref().is_some_and(|k| k.player.playing) {
                iced::window::frames().map(|t| app::Msg::Player(kanji::PlayerMsg::Tick(t)))
            } else {
                iced::Subscription::none()
            };
            let slide = if s.sliding() {
                iced::window::frames().map(app::Msg::Tick)
            } else {
                iced::Subscription::none()
            };
            // The silent update check, every hour (the first one is at launch).
            let updates = if s.settings.check_updates {
                iced::time::every(update::CHECK_EVERY).map(|_| app::Msg::Update(update::Msg::Check { manual: false }))
            } else {
                iced::Subscription::none()
            };
            iced::Subscription::batch([window::events(), drag, drawer, slide, playing, updates])
        })
        .scale_factor(|s: &app::State, _| s.settings.scale as f32 / 100.0)
        .font(icons::BYTES)
        .shadcn_iced()
        .default_font(iced::Font::DEFAULT)
        .run()
}
