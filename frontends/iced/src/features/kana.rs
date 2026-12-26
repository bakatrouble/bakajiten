//! Kana tables and the selected character's stroke-order player.

use iced::widget::{canvas::Canvas, column, container, row, text};
use iced::{Element, Fill, Task};

use crate::app::{Msg as App, State as AppState};
use crate::features::kanji::{self, Player, PlayerMsg};
use crate::ui::button::{button, Size, Variant};

// Empty cells retain the conventional five-vowel alignment.
const HIRAGANA: [[&str; 5]; 17] = [
    ["あ", "い", "う", "え", "お"], ["か", "き", "く", "け", "こ"],
    ["さ", "し", "す", "せ", "そ"], ["た", "ち", "つ", "て", "と"],
    ["な", "に", "ぬ", "ね", "の"], ["は", "ひ", "ふ", "へ", "ほ"],
    ["ま", "み", "む", "め", "も"], ["や", "", "ゆ", "", "よ"],
    ["ら", "り", "る", "れ", "ろ"], ["わ", "ゐ", "", "ゑ", "を"],
    ["ん", "", "", "", ""], ["が", "ぎ", "ぐ", "げ", "ご"],
    ["ざ", "じ", "ず", "ぜ", "ぞ"], ["だ", "ぢ", "づ", "で", "ど"],
    ["ば", "び", "ぶ", "べ", "ぼ"], ["ぱ", "ぴ", "ぷ", "ぺ", "ぽ"],
    ["ぁ", "ぃ", "ぅ", "ぇ", "ぉ"],
];
const KATAKANA: [[&str; 5]; 17] = [
    ["ア", "イ", "ウ", "エ", "オ"], ["カ", "キ", "ク", "ケ", "コ"],
    ["サ", "シ", "ス", "セ", "ソ"], ["タ", "チ", "ツ", "テ", "ト"],
    ["ナ", "ニ", "ヌ", "ネ", "ノ"], ["ハ", "ヒ", "フ", "ヘ", "ホ"],
    ["マ", "ミ", "ム", "メ", "モ"], ["ヤ", "", "ユ", "", "ヨ"],
    ["ラ", "リ", "ル", "レ", "ロ"], ["ワ", "ヰ", "", "ヱ", "ヲ"],
    ["ン", "", "", "", ""], ["ガ", "ギ", "グ", "ゲ", "ゴ"],
    ["ザ", "ジ", "ズ", "ゼ", "ゾ"], ["ダ", "ヂ", "ヅ", "デ", "ド"],
    ["バ", "ビ", "ブ", "ベ", "ボ"], ["パ", "ピ", "プ", "ペ", "ポ"],
    ["ァ", "ィ", "ゥ", "ェ", "ォ"],
];
const SMALL_HIRAGANA: [&str; 5] = ["ゃ", "ゅ", "ょ", "っ", "ゔ"];
const SMALL_KATAKANA: [&str; 5] = ["ャ", "ュ", "ョ", "ッ", "ヴ"];
const BASE_LABELS: [&str; 13] = ["vowel", "k", "s", "t", "n", "h", "m", "y", "r", "w", "n", "small", "other"];
const VOICED_LABELS: [&str; 5] = ["g", "z", "d", "b", "p"];
const YOON_LABELS: [&str; 12] = ["ky", "sh", "ch", "ny", "hy", "my", "ry", "gy", "j", "dy", "by", "py"];
const ROMAJI: [[&str; 5]; 17] = [
    ["a", "i", "u", "e", "o"], ["ka", "ki", "ku", "ke", "ko"],
    ["sa", "shi", "su", "se", "so"], ["ta", "chi", "tsu", "te", "to"],
    ["na", "ni", "nu", "ne", "no"], ["ha", "hi", "fu", "he", "ho"],
    ["ma", "mi", "mu", "me", "mo"], ["ya", "", "yu", "", "yo"],
    ["ra", "ri", "ru", "re", "ro"], ["wa", "wi", "", "we", "wo"],
    ["n", "", "", "", ""], ["ga", "gi", "gu", "ge", "go"],
    ["za", "ji", "zu", "ze", "zo"], ["da", "di", "du", "de", "do"],
    ["ba", "bi", "bu", "be", "bo"], ["pa", "pi", "pu", "pe", "po"],
    ["xa", "xi", "xu", "xe", "xo"],
];
const EXTRA_ROMAJI: [&str; 5] = ["xya", "xyu", "xyo", "xtsu", "vu"];
const YOON_HIRAGANA: [[&str; 3]; 12] = [
    ["きゃ", "きゅ", "きょ"], ["しゃ", "しゅ", "しょ"], ["ちゃ", "ちゅ", "ちょ"],
    ["にゃ", "にゅ", "にょ"], ["ひゃ", "ひゅ", "ひょ"], ["みゃ", "みゅ", "みょ"],
    ["りゃ", "りゅ", "りょ"], ["ぎゃ", "ぎゅ", "ぎょ"], ["じゃ", "じゅ", "じょ"],
    ["ぢゃ", "ぢゅ", "ぢょ"], ["びゃ", "びゅ", "びょ"], ["ぴゃ", "ぴゅ", "ぴょ"],
];
const YOON_KATAKANA: [[&str; 3]; 12] = [
    ["キャ", "キュ", "キョ"], ["シャ", "シュ", "ショ"], ["チャ", "チュ", "チョ"],
    ["ニャ", "ニュ", "ニョ"], ["ヒャ", "ヒュ", "ヒョ"], ["ミャ", "ミュ", "ミョ"],
    ["リャ", "リュ", "リョ"], ["ギャ", "ギュ", "ギョ"], ["ジャ", "ジュ", "ジョ"],
    ["ヂャ", "ヂュ", "ヂョ"], ["ビャ", "ビュ", "ビョ"], ["ピャ", "ピュ", "ピョ"],
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Script {
    #[default]
    Hiragana,
    Katakana,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Group {
    #[default]
    Base,
    Dakuten,
    Youon,
}

#[derive(Clone, Debug)]
pub enum Msg {
    Script(Script),
    Group(Group),
    Select(String),
    Player(PlayerMsg),
}

#[derive(Default)]
pub struct State {
    pub script: Script,
    pub group: Group,
    pub selected: Option<String>,
    pub strokes: Vec<Vec<(f32, f32)>>,
    pub player: Option<Player>,
}

/// Update the table selection or the shared stroke player.
pub fn update(state: &mut AppState, msg: Msg) -> Task<App> {
    match msg {
        Msg::Script(script) => state.kana.script = script,
        Msg::Group(group) => state.kana.group = group,
        Msg::Select(text) => {
            state.kana.strokes = strokes(&text).unwrap_or_default();
            state.kana.selected = Some(text);
            state.kana.player = (!state.kana.strokes.is_empty()).then(|| Player::new(state.kana.strokes.len()));
        }
        Msg::Player(msg) => {
            if let Some(player) = &mut state.kana.player {
                player.update(msg, &state.kana.strokes);
            }
        }
    }
    Task::none()
}

/// Load every character's strokes, placing consecutive characters side by side.
fn strokes(text: &str) -> Option<Vec<Vec<(f32, f32)>>> {
    let mut result = Vec::new();
    for (i, ch) in text.chars().enumerate() {
        let record = appcore::kanji::find_record(ch)?;
        let strokes = appcore::kanji::strokes_of(&record);
        if strokes.is_empty() {
            return None;
        }
        result.extend(strokes.into_iter().map(|stroke| {
            stroke.into_iter().map(|(x, y)| (x + i as f32 * 300.0, y)).collect()
        }));
    }
    (!result.is_empty()).then_some(result)
}

/// Column labels, row labels and table cells in display order.
pub fn table_data(script: Script, group: Group) -> (&'static [&'static str], &'static [&'static str], Vec<Vec<&'static str>>) {
    let (rows, extra) = match script {
        Script::Hiragana => (&HIRAGANA, &SMALL_HIRAGANA),
        Script::Katakana => (&KATAKANA, &SMALL_KATAKANA),
    };
    match group {
        Group::Base => (&BASE_LABELS, &["a", "i", "u", "e", "o"], (0..5).map(|v| {
            rows[..11].iter().map(|row| row[v]).chain([rows[16][v], extra[v]]).collect()
        }).collect()),
        Group::Dakuten => (&VOICED_LABELS, &["a", "i", "u", "e", "o"], (0..5).map(|v| {
            rows[11..16].iter().map(|row| row[v]).collect()
        }).collect()),
        Group::Youon => {
            let rows = match script { Script::Hiragana => &YOON_HIRAGANA, Script::Katakana => &YOON_KATAKANA };
            (&YOON_LABELS, &["a", "u", "o"], (0..3).map(|v| rows.iter().map(|row| row[v]).collect()).collect())
        }
    }
}

/// Romaji shown beside a kana or yōon combination.
pub fn reading(kana: &str) -> Option<String> {
    for (rows, extra, yoon) in [
        (&HIRAGANA, &SMALL_HIRAGANA, &YOON_HIRAGANA),
        (&KATAKANA, &SMALL_KATAKANA, &YOON_KATAKANA),
    ] {
        for (i, row) in rows.iter().enumerate() {
            if let Some(j) = row.iter().position(|&cell| !cell.is_empty() && cell == kana) {
                return Some(ROMAJI[i][j].to_string());
            }
        }
        if let Some(i) = extra.iter().position(|&cell| cell == kana) {
            return Some(EXTRA_ROMAJI[i].to_string());
        }
        for (i, row) in yoon.iter().enumerate() {
            if let Some(j) = row.iter().position(|&cell| cell == kana) {
                return Some(format!("{}{}", YOON_LABELS[i], ["a", "u", "o"][j]));
            }
        }
    }
    None
}

fn title(kana: &str) -> String {
    reading(kana).map_or_else(|| kana.to_string(), |romaji| format!("{kana} [{romaji}]"))
}

fn table(state: &State) -> Element<'_, App> {
    let (headers, vowels, rows) = table_data(state.script, state.group);
    let mut head = row![].spacing(3).height(18);
    for &header in headers {
        head = head.push(text(header).size(12).width(62).align_x(iced::alignment::Horizontal::Center));
    }
    let mut list = column![head].spacing(3);
    let mut labels = column![iced::widget::space().height(18)].spacing(3);
    for (&vowel, chars) in vowels.iter().zip(rows) {
        labels = labels.push(container(text(vowel).size(14).width(38).align_x(iced::alignment::Horizontal::Center)).center_y(36));
        let mut line = row![].spacing(3).height(36).align_y(iced::Center);
        for kana in chars {
            let cell: Element<'_, App> = if !kana.is_empty() {
                button(kana)
                    .size(Size::Lg)
                    .text_size(20.0)
                    .variant(if state.selected.as_deref() == Some(kana) { Variant::Secondary } else { Variant::Outline })
                    .width(62)
                    .on_press(App::Kana(Msg::Select(kana.to_string())))
                    .into()
            } else {
                iced::widget::space().width(62).into()
            };
            line = line.push(cell);
        }
        list = list.push(line);
    }
    row![labels, crate::ui::scroll_area::horizontal_scroll_area(list).width(Fill).height(240)]
        .spacing(3)
        .into()
}

/// Kana table beside the selected character's stroke-order diagram.
pub fn view(state: &State, window_height: f32) -> Element<'_, App> {
    let height = (window_height - 190.0).clamp(180.0, 500.0);
    let tabs = crate::ui::tabs::tabs(state.script, |s| App::Kana(Msg::Script(s)))
        .tab(Script::Hiragana, "Hiragana")
        .tab(Script::Katakana, "Katakana")
        .width(Fill)
        .content(column![
            row![group_button("Base", Group::Base, state.group), group_button("Dakuten", Group::Dakuten, state.group), group_button("Yōon", Group::Youon, state.group)].spacing(4),
            table(state),
        ].spacing(8));
    let detail: Element<'_, App> = match (state.selected.as_deref(), &state.player) {
        (Some(ch), Some(player)) => column![
            text(title(ch)).size(24),
            Canvas::new(kanji::Diagram { strokes: &state.strokes, pos: player.pos }).width(Fill).height(Fill),
            kanji::controls(player).map(|m| App::Kana(Msg::Player(m))),
        ].spacing(8).height(Fill).into(),
        (Some(ch), None) => column![text(title(ch)).size(24), text("Stroke data unavailable.")].spacing(8).into(),
        (None, _) => text("Select a kana to see its stroke order.").into(),
    };
    row![tabs, container(detail).width(300).height(height)].spacing(16).into()
}

fn group_button(label: &str, group: Group, selected: Group) -> Element<'_, App> {
    button(label).size(Size::Sm).variant(if selected == group { Variant::Secondary } else { Variant::Outline })
        .on_press(App::Kana(Msg::Group(group))).into()
}
