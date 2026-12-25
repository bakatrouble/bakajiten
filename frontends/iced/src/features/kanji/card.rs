//! The kanji hover card and the text helpers that attach it (and the
//! double-click that opens the dialog) to every kanji with a record.

use appcore::kanji::{self, KanjiInfo};
use iced::widget::{column, container, mouse_area, row, text};
use iced::Element;

use super::Msg;
use crate::app::Msg as App;
use crate::ui::menu::separator;

/// A labelled reading list: each reading is one unbroken run, and the runs
/// wrap between them. With `okurigana`, the dot of a kun reading and what
/// follows it are muted.
fn readings<'a>(label: &'static str, items: &[String], okurigana: bool, pal: &shadcn_iced_core::Palette) -> Element<'a, App> {
    let label = text(label).color(pal.muted_foreground).font(shadcn_iced_core::font::bold()).size(11);
    let last = items.len().saturating_sub(1);
    let runs = items.iter().enumerate().map(|(n, reading)| {
        let plain = |t: String| text(t).size(16).wrapping(text::Wrapping::None);
        let sep = if n < last { "、" } else { "" };
        let split = if okurigana { reading.find('.') } else { None };
        let run: Element<'a, App> = match split {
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
pub fn card<'a>(i: &KanjiInfo, theme: &iced::Theme) -> Element<'a, App> {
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
pub fn hover<'a>(content: Element<'a, App>, i: &KanjiInfo, theme: &iced::Theme) -> Element<'a, App> {
    crate::ui::hover_card::hover_card(content, card(i, theme)).side(crate::widgets::vendored::anchored::Side::Top)
        .hover(std::time::Duration::ZERO, std::time::Duration::from_millis(100))
        // The card ignores the pointer, like a tooltip: it never stays open
        // because it is hovered, and takes no clicks.
        .passive(true)
        .into()
}

/// Text where every kanji with a record shows the hover card and opens
/// the dialog on double click.
pub fn glyphs<'a>(t: &str, size: u32, theme: &iced::Theme) -> Element<'a, App> {
    glyphs_line(t, size, None, theme)
}

/// [`glyphs`] with a fixed line height (to line up baselines).
pub fn glyphs_line<'a>(t: &str, size: u32, line: Option<f32>, theme: &iced::Theme) -> Element<'a, App> {
    let cells = t.chars().map(|c| {
        let mut g = text(c.to_string()).size(size).wrapping(text::Wrapping::None);
        if let Some(l) = line {
            g = g.line_height(iced::Pixels(l));
        }
        let g: Element<'a, App> = g.into();
        match kanji::card_cached(c) {
            Some(info) => mouse_area(hover(g, &info, theme))
                .on_double_click(App::Kanji(Msg::Open(c.to_string())))
                .into(),
            None => g,
        }
    });
    row(cells).into()
}

/// Invisible per-character text (same metrics as the visible line under it)
/// where every kanji with a record shows the hover card and opens the dialog
/// on double click; everything else falls through to what is below.
pub fn ghost<'a>(t: &str, size: u32, line: f32, theme: &iced::Theme) -> Element<'a, App> {
    let cells = t.chars().map(|c| {
        let g: Element<'a, App> = text(c.to_string())
            .size(size)
            .line_height(iced::Pixels(line))
            .wrapping(text::Wrapping::None)
            .style(|_| text::Style { color: Some(iced::Color::TRANSPARENT) })
            .into();
        match kanji::card_cached(c) {
            Some(info) => mouse_area(hover(g, &info, theme)).on_double_click(App::Kanji(Msg::Open(c.to_string()))).into(),
            None => g,
        }
    });
    row(cells).into()
}
