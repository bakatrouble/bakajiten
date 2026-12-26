//! Kanji dialog (info, stroke diagram, parts strips, words) and the
//! hover card used on article headings.

use appcore::kanji::{self, KanjiInfo};
use iced::widget::canvas::Canvas;
use iced::widget::{column, container, row, text};
use iced::{Element, Fill};
use crate::app::Msg as App;

mod card;
mod diagram;
mod update;
pub use card::{card, ghost, glyphs, glyphs_line, hover};
pub use diagram::{Diagram, Player, PlayerMsg, controls};
pub use update::update;
use crate::widgets::strip::strip;

/// Messages of the kanji dialog.
#[derive(Clone, Debug)]
pub enum Msg {
    Tab(Tab),
    /// Parts / Part of accordion item opened or closed.
    Strip(usize, bool),
    /// Scroll of the Words table.
    Scrolled(iced::widget::scrollable::Viewport),
    Player(PlayerMsg),
    /// Open the dialog for the first kanji of the text.
    Open(String),
    Close,
    /// A word picked in the Words table: close and search it.
    WordPick(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    Info,
    Words,
}

pub struct KanjiState {
    pub tab: Tab,
    pub player: Player,
    pub info: KanjiInfo,
    pub strokes: Vec<Vec<(f32, f32)>>,
    pub parts: Vec<String>,
    pub part_of: Vec<String>,
    pub words: Vec<(String, String, String)>,
    /// Scroll position of the words table.
    pub win: crate::ui::virtual_table::Window,
}

impl KanjiState {
    /// Dialog data for the first kanji of `text`, `None` for non-kanji.
    pub fn open(text: &str, scope: usize) -> Option<Self> {
        let ch = kanji::first_kanji(text).filter(|c| kanji::is_kanji(&c.to_string()))?;
        let record = kanji::find_record(ch)?;
        let info = KanjiInfo::from_record(&record);
        let strokes = kanji::strokes_of(&record);
        Some(Self {
            tab: Tab::Info,
            player: Player::new(strokes.len()),
            parts: info.parts.iter().filter(|c| **c != info.character).cloned().collect(),
            info,
            strokes,
            part_of: kanji::part_of(&ch.to_string()),
            words: kanji::words_with(ch, 50, scope),
            win: Default::default(),
        })
    }
}

fn caption(key: &str) -> String {
    match key {
        "Meaning" => "Meanings",
        "On" => "ON readings",
        "Kun" => "Kun readings",
        "Jlpt" => "JLPT",
        "RadicalNames" => "Radical names",
        "Jis0208" => "JIS X0208",
        "Jis0212" => "JIS X0212",
        "Jis0213" => "JIS X0213",
        "Jis0208Refs" => "JIS X0208 refs",
        "Skip" => "SKIP",
        "FourCorner" => "Four corner",
        "Deroo" => "De Roo",
        "ShDesc" => "SH",
        "Njecd" => "NJECD",
        "Oneill" => "O'Neill",
        "DerooVariant" => "De Roo refs",
        "ShRefs" => "SH refs",
        other => other,
    }
    .to_string()
}

pub fn title(k: &KanjiState) -> String {
    let rad = if k.info.radical > 0 { format!("{} ({})", k.info.radical, k.info.radical_glyph) } else { "-".into() };
    format!("Kanji information - Stroke count: {} Radical: {rad}", k.info.strokes)
}

pub fn dialog<'a>(k: &'a KanjiState, open: [bool; 2], theme: &'a iced::Theme) -> Element<'a, App> {
    // Caption column and value column, all of it selectable together.
    let pal = shadcn_iced_core::tokens(theme).palette;
    let mut rows = column![].spacing(3);
    for (key, value) in &k.info.details {
        let label = crate::widgets::vendored::selectable::selectable_text::<String, App>(vec![
            iced::widget::span(format!("{}:", caption(key))).font(shadcn_iced_core::font::bold()).color(pal.muted_foreground),
        ])
        .size(12)
        .width(120);
        let value = crate::widgets::vendored::selectable::selectable_text::<String, App>(vec![iced::widget::span(value.clone()).color(pal.foreground)])
            .size(12)
            .width(Fill);
        rows = rows.push(row![label, value]);
    }
    let details = crate::widgets::vendored::selectable::selection_area(rows).on_copy(App::Copy);
    let top = column![
        row![
            Canvas::new(diagram::Diagram { strokes: &k.strokes, pos: k.player.pos })
                .width(Fill)
                .height(Fill),
            crate::ui::scroll_area::scroll_area(details)
                .height(Fill)
                .width(Fill)
        ]
            .spacing(14)
            .height(Fill),
        diagram::controls(&k.player).map(|m| App::Kanji(Msg::Player(m))),
        crate::ui::accordion::accordion()
            .bordered(true)
            .controlled(open.to_vec(), |i, o| App::Kanji(Msg::Strip(i, o)))
            .item(
                "Parts",
                strip(&k.parts, |c| App::Kanji(Msg::Open(c.to_string())))
                    .empty(text("No kanji parts in database").size(12)),
            )
            .item(
                "Part of",
                strip(&k.part_of, |c| App::Kanji(Msg::Open(c.to_string())))
                    .empty(text("No containing kanji in database").size(12))
            )
    ]
        .spacing(8);
    let main: Element<'_, App> = match k.tab {
        Tab::Info => top.into(),
        Tab::Words => words(k, theme),
    };
    let tabs = crate::ui::tabs::tabs(k.tab, |t| App::Kanji(Msg::Tab(t)))
        .tab(Tab::Info, "Info")
        .tab(Tab::Words, "Words")
        .content(main);
    tabs.into()
}

/// The words containing the kanji, in the results table.
fn words<'a>(k: &'a KanjiState, theme: &'a iced::Theme) -> Element<'a, App> {
    use crate::features::results::lines::{Line, Piece};
    crate::features::results::Grid {
        id: "kanji-words",
        theme,
        rows: k.words.len(),
        window: k.win,
        widths: [iced::Length::Fixed(150.0), iced::Length::Fixed(170.0), Fill],
        line: Box::new(|i| {
            let (heading, reading, meaning) = k.words.get(i)?.clone();
            Some(Line {
                heading,
                reading,
                meaning: vec![Piece { text: meaning, ink: "", small: false, tip: String::new() }],
                inflection: String::new(),
                heading_match: None,
                reading_match: None,
            })
        }),
        selected: Box::new(|_| false),
        press: Box::new(|i| App::Kanji(Msg::WordPick(k.words[i].0.clone()))),
        scroll: |v| App::Kanji(Msg::Scrolled(v)),
        resizable: false,
    }
    .view()
}

/// Content of the standalone kanji window.
pub fn standalone<'a>(k: &'a KanjiState, open: [bool; 2], theme: &'a iced::Theme) -> Element<'a, App> {
    container(dialog(k, open, theme)).padding(16).width(Fill).height(Fill).into()
}

/// The kanji dialog: its data while open, the standalone window id and the
/// Parts / Part of accordion flags (kept across kanji and windows).
#[derive(Default)]
pub struct Kanji {
    pub open: Option<KanjiState>,
    pub window: Option<iced::window::Id>,
    pub strips_open: [bool; 2],
}
