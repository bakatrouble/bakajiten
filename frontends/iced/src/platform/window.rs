//! Window state: restore the remembered size/maximized flag and keep
//! it current from resize events (tracking lives in `appcore`).

use appcore::settings::Memorized;
use appcore::window_track::{Vis, WindowTrack};
use iced::{Size, Subscription, Task, window};

use crate::app::Msg;

/// Smallest the main window can be resized to (logical px).
pub const MIN_WIDTH: f32 = 800.0;
pub const MIN_HEIGHT: f32 = 600.0;

/// The main window: its id, the size/maximized tracking and its live height.
pub struct Main {
    pub main: Option<window::Id>,
    pub track: WindowTrack,
    /// Live height (the track only commits on save).
    pub height: f32,
}

impl Main {
    pub fn remembered() -> Self {
        let (size, track) = remembered();
        Self { main: None, track, height: size.height }
    }
}

pub fn remembered() -> (Size, WindowTrack) {
    let mem = Memorized::load();
    let track = WindowTrack::new(mem.win_w as i32, mem.win_h as i32, mem.win_max);
    (Size::new(mem.win_w as f32, mem.win_h as f32), track)
}

/// The application icon (`src/assets/logo.svg`, rasterised by build.rs).
pub fn icon() -> Option<window::Icon> {
    window::icon::from_rgba(include_bytes!(concat!(env!("OUT_DIR"), "/logo.rgba")).to_vec(), 256, 256).ok()
}

/// Open the main window (remembered size, maximized flag); returns its id.
pub fn open_main(maximized: bool) -> (window::Id, Task<Msg>) {
    let (id, open) = window::open(window::Settings {
        size: remembered().0,
        min_size: Some(Size::new(MIN_WIDTH, MIN_HEIGHT)),
        exit_on_close_request: false,
        icon: icon(),
        #[cfg(target_os = "linux")]
        platform_specific: window::settings::PlatformSpecific {
            application_id: "bakajiten".into(),
            ..Default::default()
        },
        ..Default::default()
    });
    let task = if maximized {
        open.then(|id| window::maximize(id, true))
    } else {
        open.discard()
    };
    (id, task)
}

/// Open the standalone kanji window.
pub fn open_kanji() -> (window::Id, Task<Msg>) {
    let (id, open) = window::open(window::Settings {
        size: Size::new(760.0, 680.0),
        min_size: Some(Size::new(420.0, 320.0)),
        icon: icon(),
        #[cfg(target_os = "linux")]
        platform_specific: window::settings::PlatformSpecific {
            application_id: "bakajiten".into(),
            ..Default::default()
        },
        ..Default::default()
    });
    (id, open.discard())
}

pub fn events() -> Subscription<Msg> {
    Subscription::batch([
        window::resize_events().map(|(id, size)| Msg::Resized(id, size)),
        window::close_requests().map(Msg::CloseRequested),
        window::close_events().map(Msg::WindowClosed),
        iced::event::listen_with(|e, status, id| match e {
            iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
                ..
            }) if status == iced::event::Status::Ignored => Some(Msg::Escape(id)),
            iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                key: iced::keyboard::Key::Named(k @ (iced::keyboard::key::Named::ArrowUp | iced::keyboard::key::Named::ArrowDown)),
                modifiers,
                ..
            }) if status == iced::event::Status::Ignored && modifiers.is_empty() => {
                Some(Msg::Results(crate::features::results::Msg::Step(id, if k == iced::keyboard::key::Named::ArrowUp { -1 } else { 1 })))
            }
            iced::Event::Mouse(iced::mouse::Event::ButtonPressed(_) | iced::mouse::Event::ButtonReleased(_)) => Some(Msg::KeepFocus),
            _ => None,
        }),
        iced::system::theme_changes().map(Msg::OsTheme),
    ])
}

pub fn probe_maximized(id: window::Id) -> Task<Msg> {
    window::is_maximized(id).map(Msg::Maximized)
}

pub fn resized(track: &mut WindowTrack, size: Size) {
    track.resized(size.width as i32, size.height as i32, Vis::Windowed);
}

pub fn maximized(track: &mut WindowTrack, on: bool) {
    track.visibility(if on { Vis::Maximized } else { Vis::Windowed });
}

pub fn save(track: &mut WindowTrack) {
    track.commit();
    Memorized::save_window(track.width.max(0) as u32, track.height.max(0) as u32, track.maximized);
}
