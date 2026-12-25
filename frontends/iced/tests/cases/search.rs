use iced::keyboard;

use crate::support::{apply, boot, data, messages, ui, type_into_search};

#[test]
fn kana_field_converts_romaji() {
    let mut state = boot();
    type_into_search(&mut state, "tabe");
    assert_eq!(state.search.text, "たべ");
}

#[test]
fn kana_field_keeps_pending_mora() {
    let mut state = boot();
    type_into_search(&mut state, "ta");
    type_into_search(&mut state, "k");
    assert_eq!(state.search.text, "たk");
}

#[test]
fn enter_runs_the_search() {
    if !data() {
        return;
    }
    let mut state = boot();
    type_into_search(&mut state, "taberu");
    let mut sim = ui(&state);
    sim.click("たべる").expect("field with text");
    sim.tap_key(keyboard::key::Named::Enter);
    let out = messages(sim);
    apply(&mut state, out);
    assert!(state.search.status.contains("hits"), "status: {}", state.search.status);
    assert!(state.results.list.iter().count() >= 1);
}

#[test]
fn typing_over_a_selection_replaces_it() {
    let mut state = boot();
    type_into_search(&mut state, "tabe");
    assert_eq!(state.search.text, "たべ");
    let mut sim = ui(&state);
    sim.click("たべ").expect("field with text");
    let select = keyboard::Key::Named(keyboard::key::Named::Home);
    sim.simulate([
        iced::Event::Keyboard(keyboard::Event::ModifiersChanged(keyboard::Modifiers::SHIFT)),
        iced::Event::Keyboard(keyboard::Event::KeyPressed {
        key: select.clone(),
        modified_key: select,
        physical_key: keyboard::key::Physical::Unidentified(keyboard::key::NativeCode::Unidentified),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::SHIFT,
        repeat: false,
        text: None,
        }),
        iced::Event::Keyboard(keyboard::Event::ModifiersChanged(keyboard::Modifiers::default())),
    ]);
    sim.typewrite("k");
    let out = messages(sim);
    apply(&mut state, out);
    assert_eq!(state.search.text, "k");
}
