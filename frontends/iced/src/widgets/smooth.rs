//! Generic smooth wheel scrolling: wraps any widget that scrolls on
//! wheel events (scrollable, virtual list). Line-based wheel notches
//! are accumulated and fed to the child as eased pixel deltas over the
//! following frames; pixel deltas (touchpads) pass straight through.

use iced::advanced::layout;
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget};
use iced::mouse::{self, ScrollDelta};
use iced::{Element, Event, Length, Rectangle, Size, Vector, window};
use std::time::Instant;

/// Pixels per wheel notch.
const LINE: f32 = 64.0;
/// Easing time constant, seconds.
const TAU: f32 = 0.07;

pub struct Smooth<'a, Message, Theme, Renderer> {
    content: Element<'a, Message, Theme, Renderer>,
    swap_axes: bool,
}

#[derive(Default)]
struct State {
    pending: (f32, f32),
    last: Option<Instant>,
}

/// Wrap `content` with smooth wheel scrolling.
pub fn smooth<'a, Message, Theme, Renderer>(
    content: impl Into<Element<'a, Message, Theme, Renderer>>,
) -> Smooth<'a, Message, Theme, Renderer> {
    Smooth { content: content.into(), swap_axes: false }
}

impl<Message, Theme, Renderer> Smooth<'_, Message, Theme, Renderer> {
    /// Deliver the vertical wheel as horizontal scroll (horizontal-only areas).
    #[must_use]
    pub fn vertical_as_horizontal(mut self) -> Self {
        self.swap_axes = true;
        self
    }
}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer> for Smooth<'_, Message, Theme, Renderer>
where
    Renderer: renderer::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        self.content.as_widget_mut().layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        self.content.as_widget_mut().operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        let bounds = layout.bounds();
        match event {
            Event::Mouse(mouse::Event::WheelScrolled { delta: ScrollDelta::Lines { x, y } }) if cursor.is_over(bounds) => {
                let (x, y) = if self.swap_axes && *x == 0.0 { (*y, 0.0) } else { (*x, *y) };
                let add = (x * LINE, y * LINE);
                // A reversed notch cancels the remaining glide.
                if state.pending.0 * add.0 < 0.0 {
                    state.pending.0 = 0.0;
                }
                if state.pending.1 * add.1 < 0.0 {
                    state.pending.1 = 0.0;
                }
                state.pending.0 += add.0;
                state.pending.1 += add.1;
                state.last.get_or_insert_with(Instant::now);
                shell.capture_event();
                shell.request_redraw();
                return;
            }
            Event::Window(window::Event::RedrawRequested(now)) if state.pending != (0.0, 0.0) => {
                let dt = state.last.map_or(0.016, |l| now.saturating_duration_since(l).as_secs_f32());
                state.last = Some(*now);
                let k = 1.0 - (-dt / TAU).exp();
                let take = |p: &mut f32| {
                    let s = if p.abs() < 1.0 { *p } else { *p * k };
                    *p -= s;
                    s
                };
                let (sx, sy) = (take(&mut state.pending.0), take(&mut state.pending.1));
                if state.pending == (0.0, 0.0) {
                    state.last = None;
                } else {
                    shell.request_redraw();
                }
                let step = Event::Mouse(mouse::Event::WheelScrolled { delta: ScrollDelta::Pixels { x: sx, y: sy } });
                // The synthetic wheel must land on the child wherever the
                // cursor is now; feed it a cursor at the area's centre.
                let at = mouse::Cursor::Available(bounds.center());
                // The child captures the synthetic wheel; on this redraw's own
                // shell that capture would make the runtime drop the overlays
                // (a drawer over the table vanishes while it scrolls). Run it
                // on a separate shell and pass on everything but the capture.
                let mut published = Vec::new();
                let mut inner = Shell::new(&mut published);
                self.content.as_widget_mut().update(&mut tree.children[0], &step, layout, at, renderer, clipboard, &mut inner, viewport);
                let (layout_invalid, widgets_invalid, redraw) = (inner.is_layout_invalid(), inner.are_widgets_invalid(), inner.redraw_request());
                drop(inner);
                for message in published {
                    shell.publish(message);
                }
                if layout_invalid {
                    shell.invalidate_layout();
                }
                if widgets_invalid {
                    shell.invalidate_widgets();
                }
                shell.request_redraw_at(redraw);
            }
            _ => {}
        }
        self.content.as_widget_mut().update(&mut tree.children[0], event, layout, cursor, renderer, clipboard, shell, viewport);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(&tree.children[0], renderer, theme, style, layout, cursor, viewport);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.content.as_widget_mut().overlay(&mut tree.children[0], layout, renderer, viewport, translation)
    }
}

impl<'a, Message, Theme, Renderer> From<Smooth<'a, Message, Theme, Renderer>> for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Theme: 'a,
    Renderer: renderer::Renderer + 'a,
{
    fn from(s: Smooth<'a, Message, Theme, Renderer>) -> Self {
        Element::new(s)
    }
}
