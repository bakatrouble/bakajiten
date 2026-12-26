use bakajiten_iced::app::{Msg, dialog::Dialog, update};
use bakajiten_iced::features::{kana, kanji};

use crate::support::{apply, boot, messages, ui};

#[test]
fn kana_tables_run_vowels_down_and_groups_across() {
    let (columns, vowels, hiragana) = kana::table_data(kana::Script::Hiragana, kana::Group::Base);
    assert_eq!(&columns[..3], &["vowel", "k", "s"]);
    assert_eq!(vowels, &["a", "i", "u", "e", "o"]);
    assert_eq!(&hiragana[0][..5], &["あ", "か", "さ", "た", "な"]);
    assert_eq!(&hiragana[1][..5], &["い", "き", "し", "ち", "に"]);
    assert_eq!(hiragana[1][7], "");
    let (_, _, katakana) = kana::table_data(kana::Script::Katakana, kana::Group::Base);
    assert_eq!(&katakana[0][..5], &["ア", "カ", "サ", "タ", "ナ"]);
    assert_eq!(katakana[4][7], "ヨ");
}

#[test]
fn tools_menu_opens_kana_tables_and_switches_script() {
    let mut state = boot();
    let mut sim = ui(&state);
    sim.click("Tools").expect("Tools menu");
    sim.click("Kana tables…").expect("Kana tables item");
    let out = messages(sim);
    apply(&mut state, out);
    assert_eq!(state.dialog, Dialog::Kana);
    let mut sim = ui(&state);
    assert!(sim.find("あ").is_ok());
    assert!(sim.find("a").is_ok());
    assert!(sim.find("i").is_ok());
    sim.click("あ").expect("hiragana selection");
    let out = messages(sim);
    apply(&mut state, out);
    assert_eq!(state.kana.selected.as_deref(), Some("あ"));
    let mut sim = ui(&state);
    sim.click("Katakana").expect("Katakana tab");
    let out = messages(sim);
    apply(&mut state, out);
    assert_eq!(state.kana.script, kana::Script::Katakana);
    assert!(ui(&state).find("ア").is_ok());
    let mut sim = ui(&state);
    sim.click("Yōon").expect("Yōon group");
    let out = messages(sim);
    apply(&mut state, out);
    assert_eq!(state.kana.group, kana::Group::Youon);
    let mut sim = ui(&state);
    assert!(sim.find("u").is_ok());
    sim.click("キャ").expect("Yōon kana");
    let out = messages(sim);
    apply(&mut state, out);
    assert_eq!(state.kana.selected.as_deref(), Some("キャ"));
    assert!(ui(&state).find("キャ [kya]").is_ok());
}

#[test]
fn selection_without_strokes_shows_explanation() {
    let mut state = boot();
    let _ = update(&mut state, Msg::OpenDialog(Dialog::Kana));
    let _ = update(&mut state, Msg::Kana(kana::Msg::Select("\u{10ffff}".into())));
    assert_eq!(state.kana.selected.as_deref(), Some("\u{10ffff}"));
    assert!(state.kana.player.is_none());
    assert!(ui(&state).find("Stroke data unavailable.").is_ok());
}

#[test]
fn selected_kana_title_includes_romaji() {
    let mut state = boot();
    let _ = update(&mut state, Msg::OpenDialog(Dialog::Kana));
    let _ = update(&mut state, Msg::Kana(kana::Msg::Select("ん".into())));
    assert!(ui(&state).find("ん [n]").is_ok());
}

#[test]
fn groups_and_romaji_are_correct() {
    let (labels, vowels, voiced) = kana::table_data(kana::Script::Hiragana, kana::Group::Dakuten);
    assert_eq!(labels, &["g", "z", "d", "b", "p"]);
    assert_eq!(vowels, &["a", "i", "u", "e", "o"]);
    assert_eq!(voiced[0], ["が", "ざ", "だ", "ば", "ぱ"]);
    let (labels, vowels, yoon) = kana::table_data(kana::Script::Katakana, kana::Group::Youon);
    assert_eq!(labels[1], "sh");
    assert_eq!(vowels, &["a", "u", "o"]);
    assert_eq!(yoon[0][1], "シャ");
    assert_eq!(kana::reading("ん").as_deref(), Some("n"));
    assert_eq!(kana::reading("シ").as_deref(), Some("shi"));
    assert_eq!(kana::reading("きゃ").as_deref(), Some("kya"));
    assert_eq!(kana::reading("ショ").as_deref(), Some("sho"));
}

#[test]
fn kana_player_routes_playback_without_affecting_kanji() {
    let mut state = boot();
    state.kana.strokes = vec![vec![(0.0, 0.0), (100.0, 100.0)]];
    state.kana.player = Some(kanji::Player::new(1));
    let _ = update(&mut state, Msg::Kana(kana::Msg::Player(kanji::PlayerMsg::Play)));
    assert!(state.kana.player.as_ref().is_some_and(|p| p.playing));
    assert!(state.kanji.open.is_none());
    let _ = update(&mut state, Msg::Kana(kana::Msg::Player(kanji::PlayerMsg::Stop)));
    assert!(!state.kana.player.as_ref().unwrap().playing);
    let _ = update(&mut state, Msg::OpenDialog(Dialog::Kana));
    let _ = update(&mut state, Msg::Kana(kana::Msg::Player(kanji::PlayerMsg::Play)));
    let _ = update(&mut state, Msg::CloseDialog);
    assert!(!state.kana.player.as_ref().unwrap().playing);
}
