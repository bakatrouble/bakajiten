//! Augments native scroll functionality for custom, cross-browser styling.
//!
//! Port of <https://ui.shadcn.com/docs/components/scroll-area>: a
//! [`Scrollable`] with thin, rounded scrollbars drawn by
//! [`Scrollbars`](shadcn_iced_core::primitive::Scrollbars), inset in their
//! track like Base UI's.
use shadcn_iced_core::primitive::scroll_keys;
use crate::widgets::vendored::scrollbars::scrollbars;
use shadcn_iced_core::{Element, tokens};

use iced::widget::Scrollable;
use iced::widget::scrollable::{
    self, Direction, Rail, Scrollbar, Scroller, Status, Style, Viewport,
};
use iced::{Background, Color, Length, Theme, border};

/// Thickness of a scrollbar track, and the gap kept between it and the content.
const THICKNESS: f32 = 7.0;
const GAP: f32 = 6.0;

/// A scroll area. See the [module documentation](self).
pub struct ScrollArea<'a, Message> {
    scrollable: Scrollable<'a, Message>,
    vertical: bool,
    horizontal: bool,
    keys: bool,
}

/// Creates a vertical scroll area.
pub fn scroll_area<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
) -> ScrollArea<'a, Message> {
    ScrollArea::new(content, true, false, true)
}

/// A vertical scroll area whose content is not inset from the scrollbar
/// (it must line up with something outside, like a table header).
pub fn flush_scroll_area<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
) -> ScrollArea<'a, Message> {
    ScrollArea::new(content, true, false, false)
}

/// Creates a horizontal scroll area.
pub fn horizontal_scroll_area<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
) -> ScrollArea<'a, Message> {
    ScrollArea::new(content, false, true, true)
}

/// Creates a scroll area scrolling in both directions.
pub fn both_scroll_area<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
) -> ScrollArea<'a, Message> {
    ScrollArea::new(content, true, true, true)
}

impl<'a, Message: 'a> ScrollArea<'a, Message> {
    fn new(content: impl Into<Element<'a, Message>>, vertical: bool, horizontal: bool, pad: bool) -> Self {
        let direction = match (vertical, horizontal) {
            (true, true) => Direction::Both {
                vertical: Scrollbar::hidden(),
                horizontal: Scrollbar::hidden(),
            },
            (false, true) => Direction::Horizontal(Scrollbar::hidden()),
            _ => Direction::Vertical(Scrollbar::hidden()),
        };

        // Keep the content clear of the scrollbar drawn over it.
        let content: Element<'a, Message> = if vertical && pad {
            iced::widget::container(content).padding(iced::Padding::ZERO.right(THICKNESS + GAP)).into()
        } else {
            content.into()
        };
        Self {
            scrollable: Scrollable::new(content).direction(direction).style(style),
            vertical,
            horizontal,
            keys: true,
        }
    }

    /// Whether a click makes it the target of the scrolling keys (on by
    /// default); off, the keys stay for the application.
    pub fn keys(mut self, keys: bool) -> Self {
        self.keys = keys;
        self
    }

    /// Sets the width.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.scrollable = self.scrollable.width(width);
        self
    }

    /// Sets the height.
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.scrollable = self.scrollable.height(height);
        self
    }

    /// Sets the [`Id`](iced::widget::Id) of the scrollable, to scroll it
    /// with operations.
    pub fn id(mut self, id: impl Into<iced::widget::Id>) -> Self {
        self.scrollable = self.scrollable.id(id);
        self
    }

    /// Sets the message produced when the viewport scrolls.
    pub fn on_scroll(mut self, f: impl Fn(Viewport) -> Message + 'a) -> Self {
        self.scrollable = self.scrollable.on_scroll(f);
        self
    }
}

impl<'a, Message: 'a> From<ScrollArea<'a, Message>> for Element<'a, Message> {
    fn from(area: ScrollArea<'a, Message>) -> Self {
        // `bg-border rounded-full` thumbs in `p-px` tracks of `w-2.5` (or
        // `h-2.5`) with a transparent `border-l` (or `border-t`).
        let scrollbars = scrollbars(area.scrollable)
            .size(THICKNESS)
            .vertical(area.vertical)
            .horizontal(area.horizontal)
            .thumb(|theme: &Theme| Background::Color(tokens(theme).palette.muted_foreground.scale_alpha(0.55)));

        // A click or a tap makes it the target of the scrolling keys, like
        // a focusable scrollable `div`.
        let inner: Element<'a, Message> = if area.keys {
            scroll_keys(scrollbars).vertical(area.vertical).horizontal(area.horizontal).into()
        } else {
            scrollbars.into()
        };
        // Wheel notches glide; a horizontal-only area takes the vertical wheel.
        let smooth = crate::widgets::smooth::smooth(inner);
        if area.horizontal && !area.vertical { smooth.vertical_as_horizontal().into() } else { smooth.into() }
    }
}

/// The scrollbar of the scroll areas that keep iced's scrollbars (select,
/// command, code block): a 7px thumb in a 10px track.
pub fn scrollbar() -> Scrollbar {
    Scrollbar::new().width(7).scroller_width(7).margin(1.5)
}

/// The style of a scroll area (`bg-border rounded-full` thumb).
pub fn style(theme: &Theme, status: Status) -> Style {
    let p = tokens(theme).palette;
    let base = scrollable::default(theme, status);

    let rail = Rail {
        background: None,
        border: border::rounded(f32::MAX),
        scroller: Scroller {
            background: Background::Color(p.border),
            border: border::rounded(f32::MAX),
        },
    };

    Style {
        container: iced::widget::container::Style::default(),
        vertical_rail: rail,
        horizontal_rail: rail,
        gap: Some(Background::Color(Color::TRANSPARENT)),
        auto_scroll: base.auto_scroll,
    }
}
