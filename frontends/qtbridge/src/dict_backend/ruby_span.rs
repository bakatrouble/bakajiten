//! One furigana span (base text + ruby reading) as a QObject.

use qtbridge::qobject;

/// One furigana span (base text + ruby reading) as a QObject.
#[derive(Default)]
pub struct RubySpan {
    text: String,
    ruby: String,
}

#[qobject]
impl RubySpan {
    qproperty!("text", Member = text, Notify = text_changed);
    qproperty!("ruby", Member = ruby, Notify = ruby_changed);

    #[qsignal]
    fn text_changed(&mut self);
    #[qsignal]
    fn ruby_changed(&mut self);

    pub fn new(text: String, ruby: String) -> Self {
        Self { text, ruby }
    }
}
