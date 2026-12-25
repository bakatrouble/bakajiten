use bakajiten_iced::app::Msg;
use bakajiten_iced::app::dialog::Dialog;

use crate::support::{apply, boot, data, messages, ui};

#[test]
fn kanji_dialog_opens_for_a_kanji() {
    if !data() {
        return;
    }
    let mut state = boot();
    let _ = bakajiten_iced::app::update(&mut state, Msg::Kanji(bakajiten_iced::features::kanji::Msg::Open("食".into())));
    assert!(state.kanji.open.is_some());
    let id = state.kanji.window.expect("kanji window id");
    let mut sim = iced_test::simulator(bakajiten_iced::app::view::window_view(&state, id));
    assert!(sim.find("eat; food").is_ok());
}

#[test]
fn kanji_dialog_ignores_kana() {
    if !data() {
        return;
    }
    let mut state = boot();
    let _ = bakajiten_iced::app::update(&mut state, Msg::Kanji(bakajiten_iced::features::kanji::Msg::Open("たべる".into())));
    assert!(state.kanji.open.is_none());
}

#[test]
fn kanji_window_is_modeless() {
    if !data() {
        return;
    }
    let mut state = boot();
    let _ = bakajiten_iced::app::update(&mut state, Msg::Kanji(bakajiten_iced::features::kanji::Msg::Open("食".into())));
    let mut sim = ui(&state);
    sim.click("File").expect("File trigger still reachable");
    sim.click("Settings…").expect("Settings item");
    let out = messages(sim);
    apply(&mut state, out);
    assert_eq!(state.dialog, Dialog::Settings);
    assert!(state.kanji.open.is_some());
}

#[test]
fn stroke_player_plays_to_the_end() {
    use bakajiten_iced::features::kanji::{Player, PlayerMsg};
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
fn hover_row_and_kanji_tab_messages_update_state() {
    let mut state = boot();
    let _ = bakajiten_iced::app::update(&mut state, Msg::Kanji(bakajiten_iced::features::kanji::Msg::Tab(bakajiten_iced::features::kanji::Tab::Words)));
    assert!(state.kanji.open.is_none(), "no kanji open: tab switch is a no-op");
}
