use appcore::self_update::Asset;
use appcore::update_check::Found;
use bakajiten_iced::app::{Msg, update};
use bakajiten_iced::features::update::{Msg as U, Status};

use crate::support::boot;

fn found(asset: bool) -> Found {
    let asset = asset.then(|| Asset { name: "a".into(), url: "http://127.0.0.1:9/a".into(), size: 1, sha256: None });
    Found { version: "99.0.0".into(), notes: String::new(), asset }
}

#[test]
fn a_silent_check_announces_with_a_toast_and_no_dialog() {
    let mut state = boot();
    let _ = update(&mut state, Msg::Update(U::Checked { manual: false, result: Ok(Some(found(true))) }));
    assert_eq!(state.toasts.len(), 1, "one toast");
    assert!(state.toasts[0].action.is_some(), "with the install button");
    assert!(matches!(state.update.status, Status::Idle), "no dialog");
    // A second announcement refreshes the toast.
    let _ = update(&mut state, Msg::Update(U::Checked { manual: false, result: Ok(Some(found(true))) }));
    assert_eq!(state.toasts.len(), 1);
}

#[test]
fn without_a_build_the_toast_has_no_install_button() {
    let mut state = boot();
    let _ = update(&mut state, Msg::Update(U::Checked { manual: false, result: Ok(Some(found(false))) }));
    assert!(state.toasts[0].action.is_none());
}

#[test]
fn installing_closes_the_toast_and_locks_the_dialog() {
    let mut state = boot();
    let _ = update(&mut state, Msg::Update(U::Checked { manual: false, result: Ok(Some(found(true))) }));
    let _ = update(&mut state, Msg::Update(U::Install));
    assert!(state.toasts.is_empty());
    assert!(state.update.installing() && state.update.visible());
    let _ = update(&mut state, Msg::Update(U::Progress(50, 100)));
    assert!(matches!(state.update.status, Status::Installing(_, p) if (p - 50.0).abs() < 0.01));
    // A silent check does not disturb a running install.
    let _ = update(&mut state, Msg::Update(U::Check { manual: false }));
    assert!(state.update.installing());
}

#[test]
fn silent_checks_are_void_when_disabled() {
    let mut state = boot();
    state.settings.check_updates = false;
    state.update.status = Status::Idle;
    let _ = update(&mut state, Msg::Update(U::Check { manual: false }));
    assert!(matches!(state.update.status, Status::Idle), "no check started");
    let _ = update(&mut state, Msg::Update(U::Checked { manual: false, result: Ok(Some(found(true))) }));
    assert!(state.toasts.is_empty(), "nothing announced");
    // A manual check still works.
    let _ = update(&mut state, Msg::Update(U::Check { manual: true }));
    assert!(matches!(state.update.status, Status::Checking));
}

#[test]
fn a_manual_check_without_news_shows_a_toast() {
    let mut state = boot();
    let _ = update(&mut state, Msg::Update(U::Checked { manual: true, result: Ok(None) }));
    assert!(matches!(state.update.status, Status::Idle), "no dialog");
    assert_eq!(state.toasts.len(), 1);
    assert_eq!(state.toasts[0].title, "No updates");
    // A silent check says nothing.
    let mut state = boot();
    let _ = update(&mut state, Msg::Update(U::Checked { manual: false, result: Ok(None) }));
    assert!(state.toasts.is_empty());
}
