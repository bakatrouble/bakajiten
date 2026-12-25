//! Article card: ruby heading, badges, forms and readings, and the
//! shaped sense runs (colors from the theme palette, links search).

use crate::ui::badge::{self, badge};
use crate::widgets::vendored::selectable::{selectable_text, selection_area};
use appcore::article::{Article, Run, Sense};
use iced::widget::{column, row, span, stack, text};
use iced::{Color, Element, Fill, Font, Theme, font};
use shadcn_iced_core::Palette;

use crate::app::{Msg as App, State};

mod update;

pub use update::update;
use crate::ui::scroll_area::scroll_area;
use crate::ui::typography::h4_bordered;

fn ink(p: &Palette, name: &str) -> Color {
    match name {
        "dim" => p.muted_foreground,
        "green" => Color::from_rgb8(0x4a, 0xde, 0x80),
        "red" => Color::from_rgb8(0xf8, 0x71, 0x71),
        "link" => p.primary,
        _ => p.foreground,
    }
}

/// Runs are top-aligned with a line height per size that lands every
/// baseline on the gloss's, so small tags sit on it.
const RUN_LINE: f32 = 22.0;

/// Line height that puts the baseline of a run of `size` where the body
/// text's is (0.36em: the font's half ascent-descent), for top-aligned runs.
fn line_for(size: f32) -> f32 {
    2.0 * (RUN_LINE / 2.0 + 0.36 * 15.0 - 0.36 * size)
}

fn run_span<'a>(p: &Palette, r: &Run, t: String) -> text::Span<'a, String, Font> {
    // Links keep the body size even inside small notes, to be easy to hit.
    let size = if r.small && r.href.is_empty() { 12.0 } else { 15.0 };
    let mut s = span(t).color(ink(p, &r.ink)).size(size).line_height(iced::Pixels(line_for(size)));
    if r.bold {
        s = s.font(Font { weight: font::Weight::Bold, ..shadcn_iced_core::font::sans() });
    }
    if r.href.is_empty() {
        s
    } else {
        s.underline(true).link(r.href.clone())
    }
}

/// Breaks a run into words (with their trailing space) and single CJK
/// characters, so the runs of a sense wrap as one continuous text.
fn tokens(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for c in text.chars() {
        if c.is_whitespace() {
            cur.push(c);
            out.push(std::mem::take(&mut cur));
        } else if c as u32 >= 0x3000 {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            out.push(c.to_string());
        } else {
            cur.push(c);
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// One token of a run: selectable, a link if the run is, with the kanji
/// hover card for a kanji and the run's tip as a tooltip.
fn token<'a>(p: &Palette, theme: &Theme, r: &Run, t: String) -> Element<'a, App> {
    let kanji = r.href.is_empty().then(|| t.chars().next().filter(|_| t.chars().count() == 1)).flatten().and_then(|c| appcore::kanji::card_cached(c).map(|i| (c, i)));
    let el: Element<'a, App> = match kanji {
        Some((c, info)) => {
            let size = if r.small { 12.0 } else { 15.0 };
            let g: Element<'a, App> = text(c.to_string()).size(size).line_height(iced::Pixels(line_for(size))).color(ink(p, &r.ink)).into();
            iced::widget::mouse_area(crate::features::kanji::hover(g, &info, theme)).on_double_click(App::Kanji(crate::features::kanji::Msg::Open(c.to_string()))).into()
        }
        None => selectable_text(vec![run_span(p, r, t)]).on_link_click(|href| App::Search(crate::features::search::Msg::Link(href))).into(),
    };
    if r.tip.is_empty() { el } else { crate::ui::tooltip::tooltip(el, r.tip.clone()).into() }
}

/// Sense line: the runs flow as one wrapping text, a word (or CJK
/// character) per item so tips and kanji cards stay per run.
fn sense<'a>(p: &Palette, theme: &Theme, s: &'a Sense) -> Element<'a, App> {
    let mut lines: Vec<Vec<Element<'a, App>>> = vec![Vec::new()];
    let mut prev_space = true;
    for r in &s.runs {
        // A newline in a run (See also, notes, sources) starts a new line.
        for (i, part) in r.text.split('\n').enumerate() {
            if i > 0 {
                lines.push(Vec::new());
                prev_space = true;
            }
            if part.is_empty() {
                continue;
            }
            let Some(items) = lines.last_mut() else { continue };
            // Runs are separated by a space of their own when the text has none.
            if !prev_space && !part.starts_with(char::is_whitespace) {
                items.push(iced::widget::space().width(4).into());
            }
            prev_space = part.ends_with(char::is_whitespace);
            // A link stays one piece of text, so no gap inside it is dead.
            let parts = if r.href.is_empty() { tokens(part) } else { vec![part.to_string()] };
            items.extend(parts.into_iter().map(|t| {
                // A lone space has no width as text of its own.
                if t.trim().is_empty() {
                    let width = 4.0 * t.chars().count() as f32;
                    iced::widget::space().width(width).into()
                } else {
                    token(p, theme, r, t)
                }
            }));
        }
    }
    let rows = lines.into_iter().filter(|l| !l.is_empty()).map(|l| row(l).spacing(0).align_y(iced::Top).wrap().into());
    column(rows).into()
}

/// Selectable heading text with the kanji hover cards on an invisible layer.
fn glyph_text<'a>(p: &Palette, theme: &Theme, t: &str) -> Element<'a, App> {
    let line = 30.0 * 1.3;
    let shown = selectable_text::<String, App>(vec![span(t.to_string()).size(30.0).color(p.foreground)])
        .wrapping(iced::widget::text::Wrapping::None);
    iced::widget::stack![shown, crate::features::kanji::ghost(t, 30, line, theme)].into()
}

fn heading<'a>(p: &Palette, theme: &Theme, a: &'a Article) -> Element<'a, App> {
    if a.ruby.is_empty() {
        return glyph_text(p, theme, &a.heading);
    }
    let spans = a.ruby.iter().map(|s| {
        column![text(s.ruby.as_str()).size(11).color(p.muted_foreground), glyph_text(p, theme, &s.text)]
            .align_x(iced::Center)
            .into()
    });
    row(spans).align_y(iced::Bottom).into()
}

/// Selectable plain line.
fn plain<'a>(t: String, size: f32, color: Color) -> Element<'a, App> {
    selectable_text::<String, App>(vec![span(t).size(size).color(color)]).into()
}

pub fn card<'a>(p: &Palette, theme: &Theme, a: &'a Article) -> Element<'a, App> {
    let mut tags = row![].spacing(6);
    if a.common {
        tags = tags.push(badge("Common word").variant(badge::Variant::Default));
    }
    if (1..=5).contains(&a.jlpt) {
        // The blue fill of the Qt app (`ArticleBadges.qml`).
        let palette_dark = p.background.relative_luminance() < 0.5;
        let blue = if palette_dark { Color::from_rgb8(0x0A, 0x47, 0xA8) } else { Color::from_rgb8(0x00, 0x00, 0xB2) };
        tags = tags.push(
            badge(format!("JLPT N{}", 6 - a.jlpt)).variant(badge::Variant::Secondary).colors(blue, Color::WHITE),
        );
    }
    let top = column![
        heading(p, theme, a),
        tags,
    ]
        .spacing(12);
    let mut body = column![top].spacing(10);
    if a.reading != a.heading {
        body = body.push(plain(a.reading.clone(), 16.0, p.muted_foreground));
    }
    for s in &a.senses {
        body = body.push(sense(p, theme, s));
    }
    if a.kanji.len() > 1 {
        let forms = a.kanji.iter().map(|k| {
            let shown = selectable_text::<String, App>(vec![span(k.clone()).size(16.0)])
                .wrapping(text::Wrapping::None);
            let dot = text("•").size(16).color(p.muted_foreground);
            row![dot, stack![shown, crate::features::kanji::ghost(k, 16, 16.0 * 1.3, theme)]].spacing(6).into()
        });
        body = body.push(column![h4_bordered("Forms"), column(forms).spacing(2)].spacing(6));
    }
    if a.readings.len() > 1 {
        let forms = a.readings.iter().map(|r| {
            let shown = selectable_text::<String, App>(vec![span(r.clone()).size(16.0)])
                .wrapping(text::Wrapping::None);
            let dot = text("•").size(16).color(p.muted_foreground);
            row![dot, stack![shown, crate::features::kanji::ghost(r, 16, 16.0 * 1.3, theme)]].spacing(6).into()
        });
        body = body.push(column![h4_bordered("Readings"), column(forms).spacing(2)].spacing(6));
    }
    let area = selection_area(body.padding(12)).on_copy(App::Copy);
    scroll_area(area).width(Fill).height(Fill).into()
}

/// The article in a drawer on the right edge of `base` (the results),
/// confined to it: no backdrop, no swipe, the table stays usable.
pub fn drawer<'a>(state: &'a State, base: Element<'a, App>) -> Element<'a, App> {
    use crate::ui::drawer::{Direction, drawer};
    let mut d = drawer(base, state.pane.article.is_some()).direction(Direction::Right).width(state.pane.drawer.w).on_close(App::Article(Msg::Close));
    if let Some(a) = state.pane.article.as_ref().or(state.pane.ghost.as_ref()) {
        let palette = shadcn_iced_core::theme::tokens(&state.theme).palette;
        // An invisible strip across the drawer's left border resizes it; the
        // border itself (rounded with the panel) lights up while hovered or
        // dragged.
        let grip = iced::widget::mouse_area(iced::widget::space().width(8).height(Fill))
            .on_press(App::Article(Msg::DrawerGrab))
            .on_enter(App::Article(Msg::DrawerHot(true)))
            .on_exit(App::Article(Msg::DrawerHot(false)))
            .interaction(iced::mouse::Interaction::ResizingHorizontally);
        // The close button floats over the card's top right corner.
        let close = iced::widget::container(crate::ui::dialog::close_button(Some(App::Article(Msg::Close))))
            .width(Fill)
            .align_x(iced::alignment::Horizontal::Right)
            .padding(8);
        d = d.content(iced::widget::stack![card(&palette, &state.theme, a), close]).edge(grip).lit(state.pane.drawer.hot || state.pane.drawer.drag.is_some());
    }
    d.into()
}

/// Width of the article drawer and the drag of its left edge.
pub struct DrawerUi {
    pub w: f32,
    /// Drag in progress (the last pointer x, once known).
    pub drag: Option<Option<f32>>,
    pub hot: bool,
}

impl Default for DrawerUi {
    fn default() -> Self {
        Self { w: 384.0, drag: None, hot: false }
    }
}

impl DrawerUi {
    pub fn update(&mut self, msg: &Msg) {
        match msg {
            Msg::DrawerGrab => self.drag = Some(None),
            Msg::DrawerMoved(x) => match self.drag {
                Some(Some(lx)) => {
                    let new = (self.w + lx - x).clamp(280.0, 900.0);
                    // Clamped overshoot stays pending.
                    self.drag = Some(Some(lx + (self.w - new)));
                    self.w = new;
                }
                Some(None) => self.drag = Some(Some(*x)),
                None => {}
            },
            Msg::DrawerRelease => self.drag = None,
            Msg::DrawerHot(h) => self.hot = *h,
            _ => {}
        }
    }
}

/// The article drawer: the shown article, the ghost kept while it slides
/// out, the slide animation and the drawer's size.
#[derive(Default)]
pub struct Pane {
    pub article: Option<appcore::article::Article>,
    /// Last article while the pane slides out.
    pub ghost: Option<appcore::article::Article>,
    pub slide: f32,
    pub last_tick: Option<std::time::Instant>,
    pub drawer: DrawerUi,
}

/// Messages of the article pane.
#[derive(Clone, Debug)]
pub enum Msg {
    /// Close the pane (clears the selection).
    Close,
    /// Animation frame of the slide.
    Tick(std::time::Instant),
    DrawerGrab,
    DrawerMoved(f32),
    DrawerRelease,
    DrawerHot(bool),
}
