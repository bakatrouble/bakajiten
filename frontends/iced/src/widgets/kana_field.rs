//! Search field with the Qt app's kana IME behavior (KanaInput
//! parity), as a wrapper around iced's `TextInput` that shares its
//! state: it reads the real cursor/selection, converts convertible
//! keys through `appcore::ime`, keeps a pending mora modal (other
//! keys swallowed, cursor moves snap back) and leaves everything
//! else to the inner input.

use appcore::ime;
use iced::advanced::text::Renderer as TextRenderer;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, mouse, renderer};
use iced::keyboard::key::Named;
use iced::widget::text_input::{self, TextInput, cursor};
use iced::{Element, Event, Length, Rectangle, Size, keyboard};

type Paragraph = <iced::Renderer as TextRenderer>::Paragraph;

pub struct KanaField<'a, Message> {
    inner: TextInput<'a, Message>,
    value: String,
    on_edit: Box<dyn Fn(String, usize) -> Message + 'a>,
    keep_focus: bool,
    convert: bool,
    on_space: Option<Message>,
    on_caret: Option<(usize, Option<(usize, usize)>, Box<dyn Fn(usize, Option<(usize, usize)>) -> Message + 'a>)>,
}

impl<'a, Message: Clone + 'a> KanaField<'a, Message> {
    /// `value` is the text the inner input shows; `on_edit` gets the
    /// new text and its UTF-16 cursor after a conversion step.
    pub fn new(
        inner: TextInput<'a, Message>,
        value: &str,
        on_edit: impl Fn(String, usize) -> Message + 'a,
    ) -> Self {
        Self { inner, value: value.to_string(), on_edit: Box::new(on_edit), keep_focus: false, convert: true, on_space: None, on_caret: None }
    }

    /// Presses outside the field no longer unfocus it.
    pub fn keep_focus(mut self, keep: bool) -> Self {
        self.keep_focus = keep;
        self
    }

    /// Report the active caret and selection whenever either changes.
    pub fn on_caret(mut self, known: usize, selection: Option<(usize, usize)>, f: impl Fn(usize, Option<(usize, usize)>) -> Message + 'a) -> Self {
        self.on_caret = Some((known, selection, Box::new(f)));
        self
    }

    /// Space is taken by the field and sends `message` instead of typing.
    pub fn on_space(mut self, message: Message) -> Self {
        self.on_space = Some(message);
        self
    }

    /// Only keeps focus: no kana conversion (meaning search).
    pub fn plain(mut self) -> Self {
        self.convert = false;
        self
    }
}

/// Grapheme offset of a UTF-16 offset (text is kana/latin: one char
/// per grapheme in practice).
fn to_chars(text: &str, utf16: usize) -> usize {
    let mut units = 0;
    text.chars()
        .take_while(|c| {
            let hit = units < utf16;
            units += c.len_utf16();
            hit
        })
        .count()
}

fn to_utf16(text: &str, chars: usize) -> usize {
    text.chars().take(chars).map(char::len_utf16).sum()
}

/// A printable key the IME step may take (no shortcut modifiers).
fn typed(modifiers: keyboard::Modifiers, text: Option<&str>) -> Option<String> {
    let t = text?;
    let mut it = t.chars();
    let c = it.next()?;
    (it.next().is_none()
        && !c.is_control()
        && !modifiers.control()
        && !modifiers.alt()
        && !modifiers.logo())
    .then(|| t.to_string())
}

impl<Message: Clone> Widget<Message, iced::Theme, iced::Renderer> for KanaField<'_, Message> {
    fn size(&self) -> Size<Length> {
        Widget::<Message, iced::Theme, iced::Renderer>::size(&self.inner)
    }
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        Widget::layout(&mut self.inner, tree, renderer, limits)
    }
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        Widget::draw(&self.inner, tree, renderer, theme, style, layout, cursor, viewport);
    }
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<text_input::State<Paragraph>>()
    }
    fn state(&self) -> tree::State {
        Widget::<Message, iced::Theme, iced::Renderer>::state(&self.inner)
    }
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.inner.operate(tree, layout, renderer, operation);
    }
    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        self.update_field(tree, event, layout, cursor, renderer, clipboard, shell, viewport);
        // Only on a redraw: after an edit the field still holds the old
        // text until the view is rebuilt, which would clamp the caret.
        if matches!(event, Event::Window(iced::window::Event::RedrawRequested(_))) {
            self.report_caret(tree, shell);
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.inner.mouse_interaction(tree, layout, cursor, viewport, renderer)
    }
}

impl<Message: Clone> KanaField<'_, Message> {
    /// Tells the application where the caret is, when it moved.
    fn report_caret(&self, tree: &Tree, shell: &mut Shell<'_, Message>) {
        let Some((known, known_selection, f)) = &self.on_caret else { return };
        let st = tree.state.downcast_ref::<text_input::State<Paragraph>>();
        let value = text_input::Value::new(&self.value);
        let chars = |i| value.until(i).to_string().chars().count();
        let (at, selection) = match st.cursor().state(&value) {
            cursor::State::Index(i) => (chars(i), None),
            cursor::State::Selection { start, end } => (chars(end), Some((chars(start.min(end)), chars(start.max(end))))),
        };
        if at != *known || selection != *known_selection {
            shell.publish(f(at, selection));
        }
    }

    #[allow(clippy::too_many_arguments, reason = "mirrors Widget::update")]
    fn update_field(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let focused = tree.state.downcast_ref::<text_input::State<Paragraph>>().is_focused();
        if focused
            && self.keep_focus
            && matches!(event, Event::Mouse(mouse::Event::ButtonPressed(_)) | Event::Touch(iced::touch::Event::FingerPressed { .. }))
            && cursor.position_over(layout.bounds()).is_none()
        {
            // The inner input would unfocus itself on this press.
            return;
        }
        if let (true, Some(message)) = (focused, &self.on_space)
            && matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { key: keyboard::Key::Named(Named::Space), modifiers, .. }) if modifiers.is_empty())
        {
            shell.publish(message.clone());
            shell.capture_event();
            return;
        }
        if !self.convert {
            self.inner.update(tree, event, layout, cursor, renderer, clipboard, shell, viewport);
            return;
        }
        let before = self.pending_cursor(tree);
        if focused && self.convert(tree, event, shell) {
            return;
        }
        self.inner.update(tree, event, layout, cursor, renderer, clipboard, shell, viewport);
        if let (true, Some(at)) = (moves_cursor(event), before) {
            // Composition modal: a move must not enter the pending run.
            tree.state.downcast_mut::<text_input::State<Paragraph>>().move_cursor_to(at);
        }
    }
}

/// Events that only move the cursor (never edit text).
fn moves_cursor(event: &Event) -> bool {
    match event {
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => true,
        Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) => matches!(
            key.as_ref(),
            keyboard::Key::Named(Named::ArrowLeft | Named::ArrowRight | Named::Home | Named::End)
        ),
        _ => false,
    }
}

impl<Message: Clone> KanaField<'_, Message> {
    /// Cursor (grapheme index) to restore after a move, when the run
    /// at the cursor is a pending mora.
    fn pending_cursor(&self, tree: &Tree) -> Option<usize> {
        let st = tree.state.downcast_ref::<text_input::State<Paragraph>>();
        let value = text_input::Value::new(&self.value);
        let cursor::State::Index(i) = st.cursor().state(&value) else {
            return None;
        };
        let units = ime::u16s(&self.value);
        ime::pending_at(&units, to_utf16(&self.value, i)).then_some(i)
    }

    /// Run the IME step for a typed key; true when the key was taken.
    fn convert(&self, tree: &mut Tree, event: &Event, shell: &mut Shell<'_, Message>) -> bool {
        let Event::Keyboard(keyboard::Event::KeyPressed { modifiers, text, .. }) = event else {
            return false;
        };
        let Some(key) = typed(*modifiers, text.as_deref()) else {
            return false;
        };
        let st = tree.state.downcast_mut::<text_input::State<Paragraph>>();
        let value = text_input::Value::new(&self.value);
        let edit = match st.cursor().state(&value) {
            cursor::State::Index(i) => {
                ime::type_key(&self.value, to_utf16(&self.value, i), &key)
            }
            cursor::State::Selection { start, end } => {
                let (s, e) = (start.min(end), start.max(end));
                ime::replace_selection(
                    &self.value,
                    to_utf16(&self.value, s),
                    to_utf16(&self.value, e),
                    to_utf16(&self.value, end),
                    &key,
                )
            }
        };
        if !edit.handled {
            return false;
        }
        if edit.text != self.value {
            st.move_cursor_to(to_chars(&edit.text, edit.cursor));
            let cursor = edit.cursor;
            shell.publish((self.on_edit)(edit.text, cursor));
        }
        shell.capture_event();
        true
    }
}

impl<'a, Message: Clone + 'a> From<KanaField<'a, Message>> for Element<'a, Message> {
    fn from(field: KanaField<'a, Message>) -> Self {
        Element::new(field)
    }
}
