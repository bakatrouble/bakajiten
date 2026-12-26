//! Isolated store fixture for the kana stroke player.

use std::sync::Arc;

use bakajiten_iced::app::{Msg, State, update};
use bakajiten_iced::features::{kana, kanji};
use dict::kanji::{KanjiFile, KanjiRecord, Point, Stroke};

#[test]
fn selecting_kana_loads_strokes_and_drives_player() {
    let (mut state, _) = State::boot();
    let record = KanjiRecord::bare('あ', vec![
        Stroke::new(vec![Point::new(1.0, 2.0), Point::new(3.0, 4.0)]),
        Stroke::new(vec![Point::new(5.0, 6.0), Point::new(7.0, 8.0)]),
    ]);
    let file = KanjiFile {
        kanjivg_version: "test".into(),
        kanjidic2_version: "test".into(),
        records: vec![
            record,
            KanjiRecord::bare('き', vec![Stroke::new(vec![Point::new(1.0, 2.0), Point::new(3.0, 4.0)])]),
            KanjiRecord::bare('ゃ', vec![Stroke::new(vec![Point::new(5.0, 6.0), Point::new(7.0, 8.0)])]),
        ],
    };
    appcore::store::store().lock().unwrap().kanji = Some(Arc::new(appcore::store::NativeKanji { file }));

    let _ = update(&mut state, Msg::Kana(kana::Msg::Select("あ".into())));
    assert_eq!(state.kana.selected.as_deref(), Some("あ"));
    assert_eq!(state.kana.strokes.len(), 2);
    assert_eq!(state.kana.player.as_ref().unwrap().pos, 2.0);
    let _ = update(&mut state, Msg::Kana(kana::Msg::Player(kanji::PlayerMsg::Prev)));
    assert_eq!(state.kana.player.as_ref().unwrap().pos, 1.0);
    let _ = update(&mut state, Msg::Kana(kana::Msg::Select("きゃ".into())));
    assert_eq!(state.kana.strokes.len(), 2);
    assert_eq!(state.kana.strokes[1][0], (305.0, 6.0));
    let _ = update(&mut state, Msg::Kana(kana::Msg::Select("きゅ".into())));
    assert!(state.kana.player.is_none());
}
