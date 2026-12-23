//! Full article as a QObject (right pane renders it): heading,
//! reading, badges data, ruby spans, senses, plus the global
//! plain-text segment map the cross-block selection runs on.

use qtbridge::qobject;

/// Full article as a QObject (right pane renders it): heading,
/// reading, badges data, ruby spans, senses, plus the global
/// plain-text segment map the cross-block selection runs on.
#[derive(Default)]
pub struct Article {
    heading: String,
    reading: String,
    jlpt: i32,
    common: bool,
    kanji: Vec<String>,
    readings: Vec<String>,
    ruby: Vec<std::rc::Rc<std::cell::RefCell<super::ruby_span::RubySpan>>>,
    senses: Vec<std::rc::Rc<std::cell::RefCell<super::sense::Sense>>>,
    plain_all: String,
    segments: Vec<std::rc::Rc<std::cell::RefCell<super::segment::Segment>>>,
}

#[qobject]
impl Article {
    qproperty!("heading", Member = heading, Notify = heading_changed);
    qproperty!("reading", Member = reading, Notify = reading_changed);
    qproperty!("jlpt", Member = jlpt, Notify = jlpt_changed);
    qproperty!("common", Member = common, Notify = common_changed);
    qproperty!("kanji", Member = kanji, Notify = kanji_changed);
    qproperty!("readings", Member = readings, Notify = readings_changed);
    qproperty!("ruby", Member = ruby, Notify = ruby_changed);
    qproperty!("senses", Member = senses, Notify = senses_changed);
    qproperty!("plainAll", Member = plain_all, Notify = plain_all_changed);
    qproperty!("segments", Member = segments, Notify = segments_changed);

    #[qsignal]
    fn heading_changed(&mut self);
    #[qsignal]
    fn reading_changed(&mut self);
    #[qsignal]
    fn jlpt_changed(&mut self);
    #[qsignal]
    fn common_changed(&mut self);
    #[qsignal]
    fn kanji_changed(&mut self);
    #[qsignal]
    fn readings_changed(&mut self);
    #[qsignal]
    fn ruby_changed(&mut self);
    #[qsignal]
    fn senses_changed(&mut self);
    #[qsignal]
    fn plain_all_changed(&mut self);
    #[qsignal]
    fn segments_changed(&mut self);

    #[allow(
        clippy::too_many_arguments,
        reason = "article payload built whole from the slot"
    )]
    pub fn new(
        heading: String,
        reading: String,
        jlpt: i32,
        common: bool,
        kanji: Vec<String>,
        readings: Vec<String>,
        ruby: Vec<std::rc::Rc<std::cell::RefCell<super::ruby_span::RubySpan>>>,
        senses: Vec<std::rc::Rc<std::cell::RefCell<super::sense::Sense>>>,
    ) -> Self {
        // Segment map in visual order (heading, reading when
        // it differs, senses, forms), newline-joined plain
        // text — the global selection range indexes into it.
        let forms: Vec<String> = kanji.clone();
        let mut segments: Vec<std::rc::Rc<std::cell::RefCell<super::segment::Segment>>> =
            Vec::new();
        let mut parts: Vec<String> = Vec::new();
        let mut off: i32 = 0;
        let add = |kind: &str,
                   n: i32,
                   pos: i32,
                   text: &str,
                   segments: &mut Vec<std::rc::Rc<std::cell::RefCell<super::segment::Segment>>>,
                   parts: &mut Vec<String>,
                   off: &mut i32| {
            let len = text.chars().count() as i32;
            segments.push(std::rc::Rc::new(std::cell::RefCell::new(
                super::segment::Segment::new(kind.to_string(), n, pos, *off, *off + len),
            )));
            parts.push(text.to_string());
            *off += len + 1;
        };
        add(
            "heading",
            0,
            0,
            &heading,
            &mut segments,
            &mut parts,
            &mut off,
        );
        if reading != heading {
            add(
                "reading",
                0,
                0,
                &reading,
                &mut segments,
                &mut parts,
                &mut off,
            );
        }
        for (i, sense) in senses.iter().enumerate() {
            let plain = sense.borrow().plain_text();
            let n = sense.borrow().n();
            add(
                "sense",
                n,
                i as i32,
                &plain,
                &mut segments,
                &mut parts,
                &mut off,
            );
        }
        if !forms.is_empty() {
            let text = forms.join("\n");
            add("forms", 0, 0, &text, &mut segments, &mut parts, &mut off);
        }
        Self {
            heading,
            reading,
            jlpt,
            common,
            kanji,
            readings,
            ruby,
            senses,
            plain_all: parts.join("\n"),
            segments,
        }
    }
}
