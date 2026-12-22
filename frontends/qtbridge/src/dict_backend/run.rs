//! One sense run (number/tag/gloss/field/link) as a QObject.

use qtbridge::qobject;

/// One sense run (number/tag/gloss/field/link) as a QObject.
#[derive(Default)]
pub struct Run {
    text: String,
    ink: String,
    bold: bool,
    small: bool,
    href: String,
    tip: String,
}

#[qobject]
impl Run {
    qproperty!("text", Member = text, Notify = text_changed);
    qproperty!("ink", Member = ink, Notify = ink_changed);
    qproperty!("bold", Member = bold, Notify = bold_changed);
    qproperty!("small", Member = small, Notify = small_changed);
    qproperty!("href", Member = href, Notify = href_changed);
    qproperty!("tip", Member = tip, Notify = tip_changed);

    #[qsignal]
    fn text_changed(&mut self);
    #[qsignal]
    fn ink_changed(&mut self);
    #[qsignal]
    fn bold_changed(&mut self);
    #[qsignal]
    fn small_changed(&mut self);
    #[qsignal]
    fn href_changed(&mut self);
    #[qsignal]
    fn tip_changed(&mut self);

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn new(
        text: String,
        ink: String,
        bold: bool,
        small: bool,
        href: String,
        tip: String,
    ) -> Self {
        Self {
            text,
            ink,
            bold,
            small,
            href,
            tip,
        }
    }
}
