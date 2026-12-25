use bakajiten_iced::app::Msg;
use iced::keyboard;

use crate::support::{apply, boot, data, messages, ui, type_into_search};

#[test]
fn column_widths_set_and_floor() {
    use bakajiten_iced::features::results::cols::{Cols, Msg as C};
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
    assert!(!state.results.list.is_empty());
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
    let win = state.window.main.expect("main window");
    let at = |s: &bakajiten_iced::app::State| s.results.list.selected().first().copied();
    let _ = bakajiten_iced::app::update(&mut state, Msg::Results(bakajiten_iced::features::results::Msg::Step(win, 1)));
    assert_eq!(at(&state), Some(0), "nothing selected: Down takes the first");
    let first = state.pane.article.as_ref().map(|a| a.heading.clone());
    assert!(first.is_some());
    let _ = bakajiten_iced::app::update(&mut state, Msg::Results(bakajiten_iced::features::results::Msg::Step(win, 1)));
    assert_eq!(at(&state), Some(1));
    assert_ne!(state.pane.article.as_ref().map(|a| a.heading.clone()), first, "article follows");
    let _ = bakajiten_iced::app::update(&mut state, Msg::Results(bakajiten_iced::features::results::Msg::Step(win, -1)));
    let _ = bakajiten_iced::app::update(&mut state, Msg::Results(bakajiten_iced::features::results::Msg::Step(win, -1)));
    assert_eq!(at(&state), Some(0), "clamped at the top");
}
