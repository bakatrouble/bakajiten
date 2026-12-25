use bakajiten_iced::app::{Msg, update};
use bakajiten_iced::app::dialog::Dialog;
use bakajiten_iced::features::settings::dictionaries::Row;

use crate::support::boot;

fn row(present: bool) -> Row {
    Row { file: "jmdict.bin".into(), label: "JMdict".into(), present, optional: false, version: String::new(), update: String::new() }
}

#[test]
fn settings_cannot_be_closed_while_required_data_is_missing() {
    let mut state = boot();
    state.manager.rows = vec![row(false)];
    state.dialog = Dialog::Settings;
    assert!(state.locked());
    let id = iced::window::Id::unique();
    let _ = update(&mut state, Msg::Escape(id));
    assert_eq!(state.dialog, Dialog::Settings, "Escape is ignored");
    let _ = update(&mut state, Msg::CloseDialog);
    assert_eq!(state.dialog, Dialog::Settings, "close is ignored");

    state.manager.rows = vec![row(true)];
    assert!(!state.locked());
    let _ = update(&mut state, Msg::CloseDialog);
    assert_eq!(state.dialog, Dialog::None);
}

#[test]
fn a_check_does_not_claim_up_to_date_with_missing_data() {
    use bakajiten_iced::features::settings::dictionaries::{Msg as D, Status};
    let mut state = boot();
    state.manager.refresh();
    let missing = state.manager.missing_required();
    let manifest = r#"{"files":{"jmdict.bin":{"version":"1"}}}"#.to_string();
    let _ = state.manager.update(D::Checked(Ok(manifest)));
    if missing {
        assert!(matches!(state.manager.status, Status::Missing(_)), "{:?}", state.manager.status);
    } else {
        assert_ne!(state.manager.status, Status::Missing(0));
    }
}
