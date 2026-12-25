//! Candidate strip: a row of outline buttons scrolling horizontally
//! (the wheel scrolls it too), shared by the recognizer panel and the
//! kanji dialog.

use iced::widget::{container, row};
use iced::{Element, Fill};

use crate::ui::button::{self, button};

/// A strip with one button per item. See the [module documentation](self).
pub struct Strip<'a, Message> {
    items: &'a [String],
    on_pick: Box<dyn Fn(&str) -> Message + 'a>,
    empty: Option<Element<'a, Message>>,
}

/// One button per item; `on_pick` makes the message of a pressed one.
pub fn strip<'a, Message>(items: &'a [String], on_pick: impl Fn(&str) -> Message + 'a) -> Strip<'a, Message> {
    Strip { items, on_pick: Box::new(on_pick), empty: None }
}

impl<'a, Message> Strip<'a, Message> {
    /// What to show instead of the buttons when there are no items.
    pub fn empty(mut self, content: impl Into<Element<'a, Message>>) -> Self {
        self.empty = Some(content.into());
        self
    }
}

impl<'a, Message: Clone + 'a> From<Strip<'a, Message>> for Element<'a, Message> {
    fn from(s: Strip<'a, Message>) -> Self {
        if let Some(empty) = s.empty.filter(|_| s.items.is_empty()) {
            return container(empty).center(Fill).width(Fill).height(46).into();
        }
        let mut r = row![].spacing(4);
        for c in s.items {
            r = r.push(button(c.as_str()).variant(button::Variant::Outline).on_press((s.on_pick)(c)));
        }
        // Room under the buttons for the scrollbar drawn over them.
        let area = crate::ui::scroll_area::horizontal_scroll_area(container(r).padding(iced::Padding::ZERO.bottom(10)))
            .height(46)
            .width(Fill);
        super::smooth::smooth(area).vertical_as_horizontal().into()
    }
}
