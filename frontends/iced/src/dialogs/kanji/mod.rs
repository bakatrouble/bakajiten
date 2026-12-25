//! Kanji dialog (info, stroke diagram, parts strips, words) and the
//! hover card used on article headings.

use appcore::kanji::{self, KanjiInfo};
use iced::widget::canvas::Canvas;
use iced::widget::{column, container, mouse_area, row, text};
use iced::{Element, Fill};
use crate::app::Msg;

mod diagram;
mod window;
pub use diagram::{Player, PlayerMsg};
use crate::ui::menu::separator;
use crate::widgets::strip::strip;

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

pub fn dialog<'a>(k: &'a KanjiState, open: [bool; 2], theme: &'a iced::Theme) -> Element<'a, Msg> {
    // Caption column and value column, all of it selectable together.
    let pal = shadcn_iced_core::tokens(theme).palette;
    let mut rows = column![].spacing(3);
    for (key, value) in &k.info.details {
        let label = crate::widgets::selectable::selectable_text::<String, Msg>(vec![
            iced::widget::span(format!("{}:", caption(key))).font(shadcn_iced_core::font::bold()).color(pal.muted_foreground),
        ])
        .size(12)
        .width(120);
        let value = crate::widgets::selectable::selectable_text::<String, Msg>(vec![iced::widget::span(value.clone()).color(pal.foreground)])
            .size(12)
            .width(Fill);
        rows = rows.push(row![label, value]);
    }
    let details = crate::widgets::selectable::selection_area(rows).on_copy(Msg::Copy);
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
        diagram::controls(&k.player),
        crate::ui::accordion::accordion()
            .bordered(true)
            .controlled(open.to_vec(), Msg::KanjiStrip)
            .item(
                "Parts",
                strip(&k.parts, |c| Msg::OpenKanji(c.to_string()))
                    .empty(text("No kanji parts in database").size(12)),
            )
            .item(
                "Part of",
                strip(&k.part_of, |c| Msg::OpenKanji(c.to_string()))
                    .empty(text("No containing kanji in database").size(12))
            )
    ]
        .spacing(8);
    let main: Element<'_, Msg> = match k.tab {
        Tab::Info => top.into(),
        Tab::Words => words(k, theme),
    };
    let tabs = crate::ui::tabs::tabs(k.tab, Msg::KanjiTab)
        .tab(Tab::Info, "Info")
        .tab(Tab::Words, "Words")
        .content(main);
    tabs.into()
}

/// The words containing the kanji, in the results table.
fn words<'a>(k: &'a KanjiState, theme: &'a iced::Theme) -> Element<'a, Msg> {
    use crate::lines::{Line, Piece};
    crate::results::Grid {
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
        press: Box::new(|i| Msg::WordPick(k.words[i].0.clone())),
        scroll: Msg::KanjiScrolled,
        resizable: false,
    }
    .view()
}

/// A labelled reading list: each reading is one unbroken run, and the runs
/// wrap between them. With `okurigana`, the dot of a kun reading and what
/// follows it are muted.
fn readings<'a>(label: &'static str, items: &[String], okurigana: bool, pal: &shadcn_iced_core::Palette) -> Element<'a, Msg> {
    let label = text(label).color(pal.muted_foreground).font(shadcn_iced_core::font::bold()).size(11);
    let last = items.len().saturating_sub(1);
    let runs = items.iter().enumerate().map(|(n, reading)| {
        let plain = |t: String| text(t).size(16).wrapping(text::Wrapping::None);
        let sep = if n < last { "、" } else { "" };
        let split = if okurigana { reading.find('.') } else { None };
        let run: Element<'a, Msg> = match split {
            Some(at) => row![
                plain(reading[..at].to_string()),
                plain(format!("{}{sep}", &reading[at..])).color(pal.muted_foreground),
            ]
            .into(),
            None => plain(format!("{reading}{sep}")).into(),
        };
        run
    });
    // The label sits on the baseline of the first line of runs.
    row![container(label).padding(iced::Padding::ZERO.top(5)), row(runs).wrap()].into()
}

/// Hover card for one kanji (Qt KanjiTooltip layout).
pub fn card<'a>(i: &KanjiInfo, theme: &iced::Theme) -> Element<'a, Msg> {
    let pal = shadcn_iced_core::tokens(theme).palette;
    let grade = if i.grade > 0 { format!("Grade: {}", i.grade) } else { "Grade: -".into() };
    let jlpt = if i.jlpt > 0 { format!("JLPT: N{}", i.jlpt) } else { "JLPT: -".into() };
    container(column![
        row![
            text(i.character.clone()).size(54),
            container(
                column![
                    text(i.meanings.join(", ")).size(13),
                    readings("Kun: ", &i.kun, true, &pal),
                    readings("ON: ", &i.on, false, &pal),
                ]
                    .spacing(3),
            )
                .max_width(300),
        ]
            .spacing(12).align_y(iced::Center)
            .padding(4),
        separator(),
        row![
            text(format!("Strokes: {}", i.strokes)).size(11),
            text(grade).size(11),
            text(jlpt).size(11),
        ]
        // No Fill spacers: they would stretch the card to its full limit.
        .spacing(16),
    ]).into()
}

/// `content` with the kanji hover card on top of it.
pub fn hover<'a>(content: Element<'a, Msg>, i: &KanjiInfo, theme: &iced::Theme) -> Element<'a, Msg> {
    crate::ui::hover_card::hover_card(content, card(i, theme)).side(crate::widgets::anchored::Side::Top)
        .hover(std::time::Duration::ZERO, std::time::Duration::from_millis(100))
        // The card ignores the pointer, like a tooltip: it never stays open
        // because it is hovered, and takes no clicks.
        .passive(true)
        .into()
}

/// Text where every kanji with a record shows the hover card and opens
/// the dialog on double click.
pub fn glyphs<'a>(t: &str, size: u32, theme: &iced::Theme) -> Element<'a, Msg> {
    glyphs_line(t, size, None, theme)
}

/// [`glyphs`] with a fixed line height (to line up baselines).
pub fn glyphs_line<'a>(t: &str, size: u32, line: Option<f32>, theme: &iced::Theme) -> Element<'a, Msg> {
    let cells = t.chars().map(|c| {
        let mut g = text(c.to_string()).size(size).wrapping(text::Wrapping::None);
        if let Some(l) = line {
            g = g.line_height(iced::Pixels(l));
        }
        let g: Element<'a, Msg> = g.into();
        match kanji::card_cached(c) {
            Some(info) => mouse_area(hover(g, &info, theme))
                .on_double_click(Msg::OpenKanji(c.to_string()))
                .into(),
            None => g,
        }
    });
    row(cells).into()
}

/// Invisible per-character text (same metrics as the visible line under it)
/// where every kanji with a record shows the hover card and opens the dialog
/// on double click; everything else falls through to what is below.
pub fn ghost<'a>(t: &str, size: u32, line: f32, theme: &iced::Theme) -> Element<'a, Msg> {
    let cells = t.chars().map(|c| {
        let g: Element<'a, Msg> = text(c.to_string())
            .size(size)
            .line_height(iced::Pixels(line))
            .wrapping(text::Wrapping::None)
            .style(|_| text::Style { color: Some(iced::Color::TRANSPARENT) })
            .into();
        match kanji::card_cached(c) {
            Some(info) => mouse_area(hover(g, &info, theme)).on_double_click(Msg::OpenKanji(c.to_string())).into(),
            None => g,
        }
    });
    row(cells).into()
}

/// Content of the standalone kanji window.
pub fn standalone<'a>(k: &'a KanjiState, open: [bool; 2], theme: &'a iced::Theme) -> Element<'a, Msg> {
    container(dialog(k, open, theme)).padding(16).width(Fill).height(Fill).into()
}
