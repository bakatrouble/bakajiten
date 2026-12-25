use bakajiten_iced::app::Msg;
use bakajiten_iced::app::dialog::Dialog;

use crate::support::{apply, boot, messages, ui};

#[test]
fn view_shows_toolbar() {
    let state = boot();
    let mut sim = ui(&state);
    assert!(sim.find("File").is_ok());
}

#[test]
fn file_menu_opens_settings() {
    let mut state = boot();
    let mut sim = ui(&state);
    sim.click("File").expect("File trigger");
    sim.click("Settings…").expect("Settings item");
    let out = messages(sim);
    apply(&mut state, out);
    assert_eq!(state.dialog, Dialog::Settings);
    assert!(ui(&state).find("Interface scale").is_ok());
}

#[test]
fn help_menu_opens_about() {
    let mut state = boot();
    let mut sim = ui(&state);
    sim.click("Help").expect("Help trigger");
    sim.click("About bakajiten").expect("About item");
    let out = messages(sim);
    apply(&mut state, out);
    assert_eq!(state.dialog, Dialog::About);
}

#[test]
fn system_theme_follows_the_os_mode() {
    let mut state = boot();
    state.settings.theme = appcore::settings::Theme::System;
    let _ = bakajiten_iced::app::update(&mut state, Msg::OsTheme(iced::theme::Mode::Light));
    let light = state.theme.clone();
    let _ = bakajiten_iced::app::update(&mut state, Msg::OsTheme(iced::theme::Mode::Dark));
    assert_ne!(format!("{light:?}"), format!("{:?}", state.theme));
}

#[test]
fn escape_closes_dialogs() {
    let mut state = boot();
    let _ = bakajiten_iced::app::update(&mut state, Msg::OpenDialog(Dialog::About));
    let id = iced::window::Id::unique();
    let _ = bakajiten_iced::app::update(&mut state, Msg::Escape(id));
    assert_eq!(state.dialog, Dialog::None);
}
