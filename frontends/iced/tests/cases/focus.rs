use crate::support::boot;

fn type_into_search(state: &mut bakajiten_iced::app::State, text: &str) {
    let _ = bakajiten_iced::app::update(state, bakajiten_iced::app::Msg::Search(bakajiten_iced::features::search::Msg::Edited(text.into())));
}

/// The search field's state somewhere in `tree`.
fn field_state(tree: &mut iced::advanced::widget::Tree) -> Option<&mut iced::widget::text_input::State<<iced::Renderer as iced::advanced::text::Renderer>::Paragraph>> {
    use iced::advanced::widget::tree::Tag;
    type P = <iced::Renderer as iced::advanced::text::Renderer>::Paragraph;
    if tree.tag == Tag::of::<iced::widget::text_input::State<P>>() {
        return Some(tree.state.downcast_mut());
    }
    tree.children.iter_mut().find_map(field_state)
}

#[test]
fn search_field_keeps_focus_when_text_appears() {
    use iced::advanced::widget::Tree;
    let mut state = boot();
    let before = bakajiten_iced::app::view::view(&state);
    let mut tree = Tree::new(&before);
    field_state(&mut tree).expect("the search field").focus();
    drop(before);
    type_into_search(&mut state, "k");
    let after = bakajiten_iced::app::view::view(&state);
    tree.diff(&after);
    assert!(field_state(&mut tree).expect("the search field").is_focused(), "typing keeps the field focused");
}

#[test]
fn search_field_asks_for_the_focus_unless_a_dialog_is_open() {
    use bakajiten_iced::app::Msg;
    use bakajiten_iced::app::dialog::Dialog;
    let mut state = boot();
    let task = bakajiten_iced::app::focus::update(&mut state, Msg::KeepFocus);
    assert!(task.units() > 0, "no dialog: the field takes the focus back");
    let _ = bakajiten_iced::app::update(&mut state, Msg::OpenDialog(Dialog::About));
    let task = bakajiten_iced::app::focus::update(&mut state, Msg::KeepFocus);
    assert_eq!(task.units(), 0, "a dialog is open: the focus is left alone");
}

#[test]
fn recognizer_panel_shrinks_with_the_window_and_keeps_its_top_left() {
    use bakajiten_iced::features::recognizer::{MARGIN, Recognizer};
    // `boot` points the settings file at a scratch path: `fit` saves the size.
    let _ = boot();
    let mut r = Recognizer::default();
    r.size = (600.0, 700.0);
    r.pos = Some((100.0, 50.0));
    r.fit((500.0, 600.0));
    assert_eq!(r.pos, Some((100.0, 50.0)), "the window edge does not push the panel");
    assert_eq!(r.size, (500.0 - 100.0 - MARGIN, 600.0 - 50.0 - MARGIN));
    r.fit((1200.0, 900.0));
    assert_eq!(r.size, (500.0 - 100.0 - MARGIN, 600.0 - 50.0 - MARGIN), "growing the window keeps the shrunk size");
}

#[test]
fn table_scrolls_to_the_top_when_results_are_replaced() {
    use bakajiten_iced::app::{Msg, update};
    use bakajiten_iced::features::search::nav::{reset_on_new_results, results_key};
    if !crate::support::data() {
        return;
    }
    let mut state = boot();
    let before = results_key(&state);
    let _ = update(&mut state, Msg::Search(bakajiten_iced::features::search::Msg::Edited("ka".into())));
    let _ = update(&mut state, Msg::Search(bakajiten_iced::features::search::Msg::Submit));
    assert!(reset_on_new_results(&state, &before).units() > 0, "new rows: scroll reset");
    let before = results_key(&state);
    let _ = update(&mut state, Msg::Search(bakajiten_iced::features::search::Msg::Submit));
    assert_eq!(reset_on_new_results(&state, &before).units(), 0, "same rows: left alone");
}

#[test]
fn recognizer_closes_with_meaning_search_and_closes_on_row_press() {
    use bakajiten_iced::app::{Msg, update};
    use bakajiten_iced::features::recognizer::Msg as R;
    let mut state = boot();
    let _ = update(&mut state, Msg::Recognizer(R::Toggle));
    assert!(state.recognizer.open);
    let _ = update(&mut state, Msg::Search(bakajiten_iced::features::search::Msg::Mode(false)));
    assert!(!state.recognizer.open, "meaning search closes the panel");
    let _ = update(&mut state, Msg::Search(bakajiten_iced::features::search::Msg::Mode(true)));
    let _ = update(&mut state, Msg::Recognizer(R::Toggle));
    let _ = update(&mut state, Msg::Results(bakajiten_iced::features::results::Msg::List(iced_cube::data::virtual_list::Event::Next)));
    assert!(state.recognizer.open, "keyboard moves leave it open");
}

#[test]
fn recognizer_cursor_buttons_edit_at_the_caret() {
    use bakajiten_iced::app::{Msg, update};
    use bakajiten_iced::features::recognizer::{Key, Msg as R, caret};
    assert_eq!(caret::insert("あい", 1, "日"), ("あ日い".to_owned(), 2));
    assert_eq!(caret::backspace("あ日い", 2), ("あい".to_owned(), 1));
    assert_eq!(caret::backspace("あ", 0), ("あ".to_owned(), 0));
    assert_eq!(caret::step("あい", 2, 1), 2);
    assert_eq!(caret::step("あい", 0, -1), 0);
    assert_eq!(caret::utf16("a𠮷b", 2), 3);

    let mut state = boot();
    let _ = update(&mut state, Msg::Search(bakajiten_iced::features::search::Msg::Edited("かき".into())));
    let _ = update(&mut state, Msg::Search(bakajiten_iced::features::search::Msg::Caret(1)));
    let _ = update(&mut state, Msg::Recognizer(R::Caret(Key::Right)));
    assert_eq!(state.search.caret, 2);
    let _ = update(&mut state, Msg::Recognizer(R::Caret(Key::Left)));
    let _ = update(&mut state, Msg::Recognizer(R::Caret(Key::Backspace)));
    assert_eq!((state.search.text.as_str(), state.search.caret), ("き", 0));
    let _ = update(&mut state, Msg::Recognizer(R::Pick("日".into())));
    assert_eq!((state.search.text.as_str(), state.search.caret), ("日き", 1));
}

/// One frame of the app over a persistent widget tree: `events` plus a
/// redraw, then the produced messages applied.
fn frame(
    state: &mut bakajiten_iced::app::State,
    cache: &mut iced_test::runtime::user_interface::Cache,
    renderer: &mut iced_test::renderer::Renderer,
    events: Vec<iced::Event>,
) {
    use iced_test::runtime::user_interface::UserInterface;
    let mut ui = UserInterface::build(bakajiten_iced::app::view::view(state), iced::Size::new(1000.0, 700.0), std::mem::take(cache), renderer);
    let mut all = events;
    all.push(iced::Event::Window(iced::window::Event::RedrawRequested(std::time::Instant::now())));
    let mut messages = Vec::new();
    let _ = ui.update(&all, iced::mouse::Cursor::Available(iced::Point::new(500.0, 58.0)), renderer, &mut iced::advanced::clipboard::Null, &mut messages);
    *cache = ui.into_cache();
    for m in messages {
        let _ = bakajiten_iced::app::update(state, m);
    }
}

#[test]
fn caret_follows_typing_and_the_pick_lands_there() {
    use iced::keyboard::{Event as K, Key, Location, Modifiers};
    use iced_test::core::renderer::Headless;
    let mut state = boot();
    let mut renderer = iced_test::futures::futures::executor::block_on(<iced_test::renderer::Renderer as Headless>::new(iced::Font::DEFAULT, iced::Pixels(16.0), None)).expect("renderer");
    let mut cache = iced_test::runtime::user_interface::Cache::default();
    frame(&mut state, &mut cache, &mut renderer, vec![]);
    // Click into the field (the cursor of every frame is over it).
    let at = iced::Point::new(500.0, 58.0);
    frame(&mut state, &mut cache, &mut renderer, vec![
        iced::Event::Mouse(iced::mouse::Event::CursorMoved { position: at }),
        iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)),
        iced::Event::Mouse(iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left)),
    ]);
    for ch in ["k", "a", "k", "i"] {
        let key = K::KeyPressed {
            key: Key::Character(ch.into()),
            modified_key: Key::Character(ch.into()),
            physical_key: iced::keyboard::key::Physical::Unidentified(iced::keyboard::key::NativeCode::Unidentified),
            location: Location::Standard,
            modifiers: Modifiers::empty(),
            text: Some(ch.into()),
            repeat: false,
        };
        frame(&mut state, &mut cache, &mut renderer, vec![iced::Event::Keyboard(key)]);
        frame(&mut state, &mut cache, &mut renderer, vec![]);
    }
    assert_eq!(state.search.text, "かき", "typing needs the focused field");
    assert_eq!(state.search.caret, 2, "the caret is after what was typed");
    let _ = bakajiten_iced::app::update(&mut state, bakajiten_iced::app::Msg::Recognizer(bakajiten_iced::features::recognizer::Msg::Pick("日".into())));
    assert_eq!((state.search.text.as_str(), state.search.caret), ("かき日", 3));
}

#[test]
fn recognizer_pick_replaces_the_actual_field_selection() {
    use iced::keyboard::{Event as K, Key, Location, Modifiers, key::Named};
    use iced_test::core::renderer::Headless;
    use bakajiten_iced::features::recognizer::Msg as R;
    use bakajiten_iced::app::{Msg, update};

    let mut state = boot();
    let mut renderer = iced_test::futures::futures::executor::block_on(
        <iced_test::renderer::Renderer as Headless>::new(iced::Font::DEFAULT, iced::Pixels(16.0), None)
    ).expect("renderer");
    let mut cache = iced_test::runtime::user_interface::Cache::default();
    frame(&mut state, &mut cache, &mut renderer, vec![]);
    let at = iced::Point::new(500.0, 58.0);
    frame(&mut state, &mut cache, &mut renderer, vec![
        iced::Event::Mouse(iced::mouse::Event::CursorMoved { position: at }),
        iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)),
        iced::Event::Mouse(iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left)),
    ]);
    for ch in ["k", "a", "k", "i"] {
        let key = K::KeyPressed {
            key: Key::Character(ch.into()), modified_key: Key::Character(ch.into()),
            physical_key: iced::keyboard::key::Physical::Unidentified(iced::keyboard::key::NativeCode::Unidentified),
            location: Location::Standard, modifiers: Modifiers::empty(), text: Some(ch.into()), repeat: false,
        };
        frame(&mut state, &mut cache, &mut renderer, vec![iced::Event::Keyboard(key)]);
        frame(&mut state, &mut cache, &mut renderer, vec![]);
    }
    let key = K::KeyPressed {
        key: Key::Named(Named::ArrowLeft), modified_key: Key::Named(Named::ArrowLeft),
        physical_key: iced::keyboard::key::Physical::Unidentified(iced::keyboard::key::NativeCode::Unidentified),
        location: Location::Standard, modifiers: Modifiers::SHIFT, text: None, repeat: false,
    };
    frame(&mut state, &mut cache, &mut renderer, vec![
        iced::Event::Keyboard(K::ModifiersChanged(Modifiers::SHIFT)),
        iced::Event::Keyboard(key),
        iced::Event::Keyboard(K::ModifiersChanged(Modifiers::empty())),
    ]);
    assert_eq!(state.search.selection, Some((1, 2)));
    assert_eq!(state.search.caret, 1);
    let _ = update(&mut state, Msg::Recognizer(R::Pick("日".into())));
    assert_eq!(state.search.text, "か日");
    assert_eq!(state.search.caret, 2);
    assert_eq!(state.search.selection, None);
}

#[test]
fn recognizer_pick_replaces_unicode_selection_and_clears_it() {
    use bakajiten_iced::app::{Msg, update};
    use bakajiten_iced::features::{recognizer::Msg as R, search::Msg as S};
    let mut state = boot();
    let _ = update(&mut state, Msg::Search(S::Edited("あ𠮷いう".into())));
    let _ = update(&mut state, Msg::Search(S::Selection(3, Some((1, 3)))));
    let _ = update(&mut state, Msg::Recognizer(R::Pick("日本".into())));
    assert_eq!(state.search.text, "あ日本う");
    assert_eq!(state.search.caret, 3);
    assert_eq!(state.search.selection, None);
    let _ = update(&mut state, Msg::Recognizer(R::Pick("語".into())));
    assert_eq!(state.search.text, "あ日本語う");
}
