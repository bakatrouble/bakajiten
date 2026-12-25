//! Results table: virtualized rows decoded on draw.

use iced::widget::{column, container, row, span, text};
use crate::widgets::selectable::{selectable_text, selection_area};
use iced::{Element, Fill, Length};
use iced_cube::data::virtual_list::Event;
use crate::ui::virtual_table::{CELL_HEIGHT, table, windowed};

use crate::app::{Msg, State};
use crate::lines::{Line, Piece, decode_line};

/// Distance from a cell's top to the baseline of every cell's text: each
/// run gets the line height that puts its baseline here (0.36em is half
/// the font's ascent minus descent), so tags, gloss, reading and heading
/// share one baseline, a little under the cell's middle.
const BASELINE: f32 = 18.0;

/// Cell top padding of the 40px flush rows.
const PAD_TOP: f32 = 8.0;

fn line_height(size: f32) -> f32 {
    2.0 * (BASELINE - 0.36 * size)
}

pub fn results(state: &State) -> Element<'_, Msg> {
    let mode = state.mode();
    let w = state.cols.w;
    Grid {
        id: crate::nav::TABLE,
        theme: &state.theme,
        rows: state.list.len(),
        window: state.win,
        widths: [Length::Fixed(w[0]), Length::Fixed(w[1]), Length::Fill],
        line: Box::new(move |i| {
            let row = state.list.get(i)?;
            state.dict.as_ref().and_then(|d| decode_line(d, row, &state.query, mode))
        }),
        selected: Box::new(|i| state.list.is_selected(i)),
        press: Box::new(|i| Msg::List(Event::Press(state.list.id(i), iced::keyboard::Modifiers::empty()))),
        scroll: Msg::Scrolled,
        resizable: true,
    }
    .view()
}

/// A virtualized three-column table of display lines (heading, reading,
/// meaning), shared by the results and the kanji dialog's words.
pub struct Grid<'a> {
    pub id: &'static str,
    pub theme: &'a iced::Theme,
    pub rows: usize,
    pub window: crate::ui::virtual_table::Window,
    pub widths: [Length; 3],
    /// The line of row `i`, decoded when the row is drawn.
    pub line: Box<dyn Fn(usize) -> Option<Line> + 'a>,
    pub selected: Box<dyn Fn(usize) -> bool + 'a>,
    pub press: Box<dyn Fn(usize) -> Msg + 'a>,
    /// The message a scroll of the body makes.
    pub scroll: fn(iced::widget::scrollable::Viewport) -> Msg,
    /// Column resizing (writes the shared results column widths).
    pub resizable: bool,
}

impl<'a> Grid<'a> {
    pub fn view(self) -> Element<'a, Msg> {
        let Grid { id, theme, rows, window, widths, line, selected, press, scroll, resizable } = self;
        let heads = ["Heading", "Reading", "Meaning"];
        let mut head = table(heads).widths(widths).column_lines(true).header_only();
        if resizable {
            head = head
                .on_resize(|c, w| Msg::Cols(crate::cols::Msg::Set(c, w)))
                .on_resize_end(|| Msg::Cols(crate::cols::Msg::Save));
        }
        let body = windowed(
            id,
            rows,
            window,
            |range| {
                let first = range.start;
                let mut t = table(heads).widths(widths).on_row_press(move |k| press(first + k));
                for i in range {
                    let cells = cells(line(i), theme)
                        .into_iter()
                        .map(|c| Element::from(container(c).height(CELL_HEIGHT).clip(true)));
                    t = if selected(i) { t.selected_row(cells) } else { t.row(cells) };
                }
                t
            },
            scroll,
        );
        container(column![head, body])
            .width(Fill)
            .height(Fill)
            .style(|theme: &iced::Theme| {
                let t = shadcn_iced_core::theme::tokens(theme);
                container::Style {
                    background: Some(t.palette.card.into()),
                    border: iced::border::rounded(t.radius_lg()),
                    ..container::Style::default()
                }
            })
            .clip(true)
            .into()
    }
}

fn ink(t: &iced::Theme, name: &str) -> iced::Color {
    let p = shadcn_iced_core::theme::tokens(t).palette;
    match name {
        "dim" => p.muted_foreground,
        "green" => iced::Color::from_rgb8(0x4a, 0xde, 0x80),
        "red" => iced::Color::from_rgb8(0xf8, 0x71, 0x71),
        _ => p.foreground,
    }
}

/// Meaning cell: gloss runs in a clipped line, tags with their tips.
fn meaning<'a>(pieces: Vec<Piece>) -> Element<'a, Msg> {
    let items = pieces.into_iter().map(|pc| {
        let name = pc.ink;
        let size = if pc.small { 11.0 } else { 14.0 };
        let t = text(pc.text).size(size).line_height(iced::Pixels(line_height(size))).wrapping(text::Wrapping::None).style(move |th: &iced::Theme| text::Style { color: Some(ink(th, name)) });
        if pc.tip.is_empty() {
            return t.into();
        }
        crate::ui::tooltip::tooltip(t, pc.tip).into()
    });
    container(row(items).align_y(iced::Top)).width(Fill).clip(true).into()
}

/// Selectable text that never wraps (laid out far wider than any cell,
/// the cell clips it) in an area covering the whole cell.
fn selectable<'a>(t: String, size: f32, hit: Option<(usize, usize)>) -> Element<'a, Msg> {
    let plain = |s: &str| span(s.to_string()).size(size).line_height(iced::Pixels(line_height(size)));
    let spans = match hit {
        Some((a, b)) => vec![
            plain(&t[..a]),
            plain(&t[a..b]).color(ink(&iced::Theme::Dark, "green")),
            plain(&t[b..]),
        ],
        None => vec![plain(&t)],
    };
    let text = selectable_text::<String, Msg>(spans).wrapping(text::Wrapping::None);
    full(text.into())
}

/// The cell's content, padded, inside a selection area that fills the cell.
fn full(c: Element<Msg>) -> Element<Msg> {
    selection_area(padded(c)).on_copy(Msg::Copy).into()
}

/// The cell's content with the cell padding, not selectable.
fn padded(c: Element<Msg>) -> Element<Msg> {
    container(c)
        .padding(iced::Padding { top: PAD_TOP, right: 8.0, bottom: 0.0, left: 8.0 })
        .width(Fill)
        .height(Fill)
        .into()
}

fn cells<'a>(line: Option<Line>, theme: &iced::Theme) -> Vec<Element<'a, Msg>> {
    let Some(l) = line else {
        return vec![text("").into(), text("").into(), text("").into()];
    };
    let ghost = padded(crate::dialogs::kanji::ghost(&l.heading, 18, line_height(18.0), theme));
    let heading = iced::widget::stack![selectable(l.heading, 18.0, l.heading_match), ghost].width(Fill).height(Fill).into();
    let meaning = if l.inflection.is_empty() {
        padded(meaning(l.meaning))
    } else {
        // The inflection as a chip before the glosses.
        let chip = crate::ui::badge::badge(l.inflection).variant(crate::ui::badge::Variant::Secondary);
        container(row![chip, meaning(l.meaning)].spacing(8).align_y(iced::Center))
            .padding(iced::Padding { top: 0.0, right: 8.0, bottom: 0.0, left: 8.0 })
            .center_y(Fill)
            .width(Fill)
            .into()
    };
    vec![heading, selectable(l.reading, 18.0, l.reading_match), meaning]
}
