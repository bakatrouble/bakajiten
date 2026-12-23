//! One IME edit result as a QObject (per-keystroke payload).

use qtbridge::qobject;

/// One IME edit result as a QObject (per-keystroke payload).
#[derive(Default)]
pub struct ImeResult {
    handled: bool,
    text: String,
    cursor: i32,
}

#[qobject]
impl ImeResult {
    qproperty!("handled", Member = handled, Notify = handled_changed);
    qproperty!("text", Member = text, Notify = text_changed);
    qproperty!("cursor", Member = cursor, Notify = cursor_changed);

    #[qsignal]
    fn handled_changed(&mut self);
    #[qsignal]
    fn text_changed(&mut self);
    #[qsignal]
    fn cursor_changed(&mut self);

    pub fn new(edit: &crate::ime::ImeEdit) -> Self {
        Self {
            handled: edit.handled,
            text: edit.text.clone(),
            cursor: edit.cursor as i32,
        }
    }
}
