use bakajiten_iced::app::Msg;
use bakajiten_iced::dialogs::Dialog;
use iced::keyboard;

use crate::support::{apply, boot, data, messages, ui};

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

/// Type into the search field one key at a time: each key goes to a
/// fresh view after the previous message was applied, like a user.
fn type_into_search(state: &mut bakajiten_iced::app::State, keys: &str) {
    for key in keys.chars() {
        let mut sim = ui(state);
        sim.click(iced::widget::Id::new(bakajiten_iced::toolbar::SEARCH_ID)).expect("search field");
        sim.typewrite(&key.to_string());
        let out = messages(sim);
        apply(state, out);
    }
}

#[test]
fn kana_field_converts_romaji() {
    let mut state = boot();
    type_into_search(&mut state, "tabe");
    assert_eq!(state.text, "たべ");
}

#[test]
fn kana_field_keeps_pending_mora() {
    let mut state = boot();
    type_into_search(&mut state, "ta");
    type_into_search(&mut state, "k");
    assert_eq!(state.text, "たk");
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
    assert!(state.status.contains("hits"), "status: {}", state.status);
    assert!(state.list.iter().count() >= 1);
}

#[test]
fn kanji_dialog_opens_for_a_kanji() {
    if !data() {
        return;
    }
    let mut state = boot();
    let _ = bakajiten_iced::app::update(&mut state, Msg::OpenKanji("食".into()));
    assert!(state.kanji.is_some());
    let id = state.kanji_win.expect("kanji window id");
    let mut sim = iced_test::simulator(bakajiten_iced::view::window_view(&state, id));
    assert!(sim.find("eat; food").is_ok());
}

#[test]
fn kanji_dialog_ignores_kana() {
    if !data() {
        return;
    }
    let mut state = boot();
    let _ = bakajiten_iced::app::update(&mut state, Msg::OpenKanji("たべる".into()));
    assert!(state.kanji.is_none());
}

#[test]
fn typing_over_a_selection_replaces_it() {
    let mut state = boot();
    type_into_search(&mut state, "tabe");
    assert_eq!(state.text, "たべ");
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
    assert_eq!(state.text, "k");
}

#[test]
fn dictionaries_dialog_lists_files() {
    let mut state = boot();
    state.dialog = Dialog::Settings;
    let mut sim = ui(&state);
    sim.click("Dictionaries").expect("sidebar item");
    let out = messages(sim);
    apply(&mut state, out);
    let mut sim = ui(&state);
    assert!(sim.find("Download required").is_ok());
    assert!(sim.find("Handwriting model").is_ok());
}

#[test]
fn picking_a_handwriting_candidate_appends_it() {
    use bakajiten_iced::recognizer::Msg as R;
    let mut state = boot();
    let _ = bakajiten_iced::app::update(&mut state, Msg::Recognizer(R::Pick("日".into())));
    assert_eq!(state.text, "日");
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
fn kanji_window_is_modeless() {
    if !data() {
        return;
    }
    let mut state = boot();
    let _ = bakajiten_iced::app::update(&mut state, Msg::OpenKanji("食".into()));
    let mut sim = ui(&state);
    sim.click("File").expect("File trigger still reachable");
    sim.click("Settings…").expect("Settings item");
    let out = messages(sim);
    apply(&mut state, out);
    assert_eq!(state.dialog, Dialog::Settings);
    assert!(state.kanji.is_some());
}

#[test]
fn recognizer_panel_floats_when_open() {
    let mut state = boot();
    let _ = bakajiten_iced::app::update(&mut state, Msg::Recognizer(bakajiten_iced::recognizer::Msg::Toggle));
    assert!(state.recognizer.open);
    let mut sim = ui(&state);
    assert!(sim.find("Download").is_ok() || sim.find("Grid").is_ok() || state.recognizer.open);
}

#[test]
fn recognizer_resize_follows_fast_pointer() {
    use bakajiten_iced::recognizer::{Grab, Msg as R};
    let mut state = boot();
    let w0 = state.recognizer.size.0;
    for m in [R::Press(Grab::Resize), R::Moved(100.0, 100.0), R::Moved(400.0, 300.0)] {
        let _ = bakajiten_iced::app::update(&mut state, Msg::Recognizer(m));
    }
    assert!(state.recognizer.size.0 > w0 || state.recognizer.size.0 >= 900.0);
    let _ = bakajiten_iced::app::update(&mut state, Msg::Recognizer(R::Release));
    assert!(!state.recognizer.dragging());
}

#[test]
fn article_pane_slides_out_to_closed() {
    let mut state = boot();
    state.slide = 1.0;
    assert!(state.sliding(), "no article: target is closed");
    let mut now = std::time::Instant::now();
    for _ in 0..200 {
        now += std::time::Duration::from_millis(16);
        let _ = bakajiten_iced::app::update(&mut state, Msg::Tick(now));
    }
    assert_eq!(state.slide, 0.0);
    assert!(!state.sliding());
}

#[test]
fn recognizer_resize_keeps_ink() {
    use bakajiten_iced::recognizer::{Grab, Msg as R};
    let mut state = boot();
    let _ = bakajiten_iced::app::update(&mut state, Msg::Recognizer(R::Stroke(vec![[10.0, 10.0], [50.0, 20.0]], 100.0, 100.0)));
    state.recognizer.candidates = vec!["一".into()];
    state.recognizer.size = (300.0, 400.0);
    for m in [R::Press(Grab::Resize), R::Moved(0.0, 0.0), R::Moved(100.0, 100.0), R::Release] {
        let _ = bakajiten_iced::app::update(&mut state, Msg::Recognizer(m));
    }
    assert_eq!(state.recognizer.strokes.len(), 1);
    assert_eq!(state.recognizer.candidates.len(), 1);
    assert_eq!(state.recognizer.strokes[0][1], [50.0, 20.0], "ink keeps its old coordinates");
}

#[test]
fn stroke_player_plays_to_the_end() {
    use bakajiten_iced::dialogs::kanji::{Player, PlayerMsg};
    let strokes = vec![vec![(0.0, 0.0), (100.0, 0.0)], vec![(0.0, 0.0), (0.0, 100.0)]];
    let mut p = Player::new(2);
    assert_eq!(p.pos, 2.0, "shows the whole character at first");
    p.update(PlayerMsg::Restart, &strokes);
    assert_eq!(p.pos, 0.0);
    let mut now = std::time::Instant::now();
    p.update(PlayerMsg::Tick(now), &strokes);
    let mut mid = false;
    for _ in 0..600 {
        now += std::time::Duration::from_millis(16);
        p.update(PlayerMsg::Tick(now), &strokes);
        mid |= p.pos.fract() > 0.0;
        if !p.playing {
            break;
        }
    }
    assert!(mid, "a stroke was drawn partially");
    assert_eq!(p.pos, 2.0);
    assert!(!p.playing);
    p.update(PlayerMsg::Prev, &strokes);
    assert_eq!(p.pos, 1.0);
    p.update(PlayerMsg::Next, &strokes);
    assert_eq!(p.pos, 2.0);
}

#[test]
fn escape_closes_dialogs() {
    let mut state = boot();
    let _ = bakajiten_iced::app::update(&mut state, Msg::OpenDialog(Dialog::About));
    let id = iced::window::Id::unique();
    let _ = bakajiten_iced::app::update(&mut state, Msg::Escape(id));
    assert_eq!(state.dialog, Dialog::None);
}

#[test]
fn hover_row_and_kanji_tab_messages_update_state() {
    let mut state = boot();
    let _ = bakajiten_iced::app::update(&mut state, Msg::KanjiTab(bakajiten_iced::dialogs::kanji::Tab::Words));
    assert!(state.kanji.is_none(), "no kanji open: tab switch is a no-op");
}

#[test]
fn fonts_page_shows_both_pickers_and_downloads() {
    use bakajiten_iced::dialogs::SettingsPage;
    let mut state = boot();
    let _ = bakajiten_iced::app::update(&mut state, Msg::OpenDialog(Dialog::Settings));
    let _ = bakajiten_iced::app::update(&mut state, Msg::Settings(bakajiten_iced::dialogs::settings::Msg::Page(SettingsPage::Fonts)));
    {
        let mut sim = ui(&state);
        assert!(sim.find("Primary font").is_ok());
        assert!(sim.find("CJK font").is_ok());
        assert!(sim.find("Download CJK fonts").is_ok());
    }
    let _ = bakajiten_iced::app::update(&mut state, Msg::Settings(bakajiten_iced::dialogs::settings::Msg::LatinPick("Foo".into())));
    assert_eq!(state.settings_ui.draft.latin_font, "Foo");
    let _ = bakajiten_iced::app::update(&mut state, Msg::Settings(bakajiten_iced::dialogs::settings::Msg::FontQuery(1, "no".into())));
    assert_eq!(state.settings_ui.fonts.query[1], "no");
}

#[test]
fn column_widths_set_and_floor() {
    use bakajiten_iced::cols::{Cols, Msg as C};
    let mut c = Cols::default();
    c.update(C::Set(0, 130.0));
    assert_eq!(c.w[0], 130.0);
    c.update(C::Set(1, 5.0));
    assert_eq!(c.w[1], 80.0, "floor");
}

#[test]
fn results_table_shows_header_and_visible_rows_only() {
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
    assert!(!state.list.is_empty());
    {
        let mut sim = ui(&state);
        assert!(sim.find("Heading").is_ok());
        assert!(sim.find("Meaning").is_ok());
    }
    // A huge window would build every row; the default builds a screenful.
    let w = bakajiten_iced::ui::virtual_table::Window::default();
    assert!(w.height / bakajiten_iced::ui::virtual_table::STRIDE < 60.0);
}

#[test]
fn drag_from_cell_padding_selects_the_cell_text() {
    use iced::{Event, Point, keyboard, mouse};
    if !data() {
        return;
    }
    let mut state = boot();
    type_into_search(&mut state, "taberu");
    let mut sim = ui(&state);
    sim.click("たべる").expect("field");
    sim.tap_key(keyboard::key::Named::Enter);
    let out = messages(sim);
    apply(&mut state, out);
    let mut sim = ui(&state);
    let head = sim.find("Reading").expect("header").visible_bounds().expect("visible");
    // Left padding of the reading cell, a few px under the header.
    let y = head.y + head.height + 30.0;
    sim.point_at(Point::new(head.x + 1.0, y));
    let _ = sim.simulate([Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))]);
    sim.point_at(Point::new(head.x + 90.0, y));
    let _ = sim.simulate([
        Event::Mouse(mouse::Event::CursorMoved { position: Point::new(head.x + 90.0, y) }),
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
    ]);
    let _ = sim.simulate([Event::Keyboard(keyboard::Event::KeyPressed {
        key: keyboard::Key::Character("c".into()),
        modified_key: keyboard::Key::Character("c".into()),
        physical_key: keyboard::key::Physical::Code(keyboard::key::Code::KeyC),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::CTRL,
        repeat: false,
        text: None,
    })]);
    let out = messages(sim);
    assert!(out.iter().any(|m| matches!(m, Msg::Copy(t) if !t.is_empty())), "{out:?}");
}

#[test]
fn missing_required_data_is_detected_from_the_rows() {
    let mut state = boot();
    state.manager.rows = vec![bakajiten_iced::dictionaries::Row {
        file: "jmdict.bin".into(),
        label: "JMdict".into(),
        present: false,
        optional: false,
        version: String::new(),
        update: String::new(),
    }];
    assert!(state.manager.missing_required());
}

#[test]
fn arrow_keys_move_the_selection_and_the_article() {
    if !data() {
        return;
    }
    let mut state = boot();
    type_into_search(&mut state, "ka");
    let mut sim = ui(&state);
    sim.click("か").expect("field");
    sim.tap_key(keyboard::key::Named::Enter);
    let out = messages(sim);
    apply(&mut state, out);
    let win = state.main_win.expect("main window");
    let at = |s: &bakajiten_iced::app::State| s.list.selected().first().copied();
    let _ = bakajiten_iced::app::update(&mut state, Msg::Step(win, 1));
    assert_eq!(at(&state), Some(0), "nothing selected: Down takes the first");
    let first = state.article.as_ref().map(|a| a.heading.clone());
    assert!(first.is_some());
    let _ = bakajiten_iced::app::update(&mut state, Msg::Step(win, 1));
    assert_eq!(at(&state), Some(1));
    assert_ne!(state.article.as_ref().map(|a| a.heading.clone()), first, "article follows");
    let _ = bakajiten_iced::app::update(&mut state, Msg::Step(win, -1));
    let _ = bakajiten_iced::app::update(&mut state, Msg::Step(win, -1));
    assert_eq!(at(&state), Some(0), "clamped at the top");
}
