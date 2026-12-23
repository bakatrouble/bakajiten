//! Row-shape backend (QML `ShapeBackend`).
//!
//! Lazily shapes one result row for the delegate — the `DictionaryModel`
//! on-paint materialization port. Stateless (index in, ShapedCell QObject out) and
//! deliberately separate from `DictionaryBackend`: delegates evaluate
//! bindings while the list model emits reset signals, so shaping must
//! never borrow the model object reentrantly.

use crate::search::{decode, display_reading, is_kana_entry, prefer_keb, prefer_reb};
use qtbridge::qobject;

use crate::store::store;

mod meaning;

pub use meaning::meaning_runs_html;

/// One meaning-tag span (`s`/`e` in rendered-text offsets, tip
/// text) as a QObject item for `tagSpans`.
#[qobject]
pub mod tag_span {
    #[derive(Default)]
    pub struct TagSpan {
        s: i32,
        e: i32,
        tip: String,
    }

    impl TagSpan {
        qproperty!("s", Member = s, Notify = s_changed);
        qproperty!("e", Member = e, Notify = e_changed);
        qproperty!("tip", Member = tip, Notify = tip_changed);

        #[qsignal]
        fn s_changed(&mut self);
        #[qsignal]
        fn e_changed(&mut self);
        #[qsignal]
        fn tip_changed(&mut self);

        pub fn new(s: i32, e: i32, tip: String) -> Self {
            Self { s, e, tip }
        }
    }
}

/// One shaped row as a QObject (the `shape_for` payload):
/// heading/reading in the display script, match-highlighted
/// HTML pair, inline small-tag meaning runs, kana-only flag.
#[qobject]
pub mod shaped_cell {
    #[derive(Default)]
    pub struct ShapedCell {
        heading: String,
        reading: String,
        heading_html: String,
        reading_html: String,
        meaning_html: String,
        tag_spans: Vec<std::rc::Rc<std::cell::RefCell<super::tag_span::TagSpan>>>,
        kana_only: bool,
    }

    impl ShapedCell {
        qproperty!("heading", Member = heading, Notify = heading_changed);
        qproperty!("reading", Member = reading, Notify = reading_changed);
        qproperty!(
            "headingHtml",
            Member = heading_html,
            Notify = heading_html_changed
        );
        qproperty!(
            "readingHtml",
            Member = reading_html,
            Notify = reading_html_changed
        );
        qproperty!(
            "meaningHtml",
            Member = meaning_html,
            Notify = meaning_html_changed
        );
        qproperty!("tagSpans", Member = tag_spans, Notify = tag_spans_changed);
        qproperty!("kanaOnly", Member = kana_only, Notify = kana_only_changed);

        #[qsignal]
        fn heading_changed(&mut self);
        #[qsignal]
        fn reading_changed(&mut self);
        #[qsignal]
        fn heading_html_changed(&mut self);
        #[qsignal]
        fn reading_html_changed(&mut self);
        #[qsignal]
        fn meaning_html_changed(&mut self);
        #[qsignal]
        fn tag_spans_changed(&mut self);
        #[qsignal]
        fn kana_only_changed(&mut self);

        pub fn from_row(row: super::ShapedRow) -> Self {
            Self {
                heading: row.heading,
                reading: row.reading,
                heading_html: row.heading_html,
                reading_html: row.reading_html,
                meaning_html: row.meaning_html,
                tag_spans: row
                    .tag_spans
                    .into_iter()
                    .map(|(s, e, tip)| {
                        std::rc::Rc::new(std::cell::RefCell::new(super::tag_span::TagSpan::new(
                            s as i32, e as i32, tip,
                        )))
                    })
                    .collect(),
                kana_only: row.kana_only,
            }
        }
    }
}

#[qobject]
pub mod backend {
    use crate::settings::Settings as Stored;

    #[derive(Default)]
    pub struct ShapeBackend {}

    impl ShapeBackend {
        /// Toolbar icon glyph (`ButtonIcon` parity): returns the
        /// generated icon font's character for `name`; `ink` is
        /// accepted for call-site compatibility (tint now comes
        /// from the QML text color) and ignored.
        #[qslot]
        fn icon(&self, name: String, ink: String) -> String {
            let _ = &ink;
            crate::icons::icon_char(&name)
        }
        /// Shape one row: heading/reading, match-highlighted HTML
        /// pair, inline meaning runs, kana-only flag. `idx` is the
        /// record index role; `inflection`/`matched` come from the
        /// row's deinflection chain (empty on direct hits). Selected
        /// rows paint every run in `sel_ink` (highlighted-text pen
        /// parity — no per-tag inks when selected).
        #[qslot]
        #[allow(
            clippy::too_many_arguments,
            reason = "QML slot signature is the QML-facing contract"
        )]
        fn shape_for(
            &self,
            idx: i32,
            query: String,
            scope: i32,
            inflection: String,
            matched: String,
            prefix: bool,
            suffix: bool,
            dark: bool,
            selected: bool,
            sel_ink: String,
        ) -> std::rc::Rc<std::cell::RefCell<super::shaped_cell::ShapedCell>> {
            let empty = || {
                std::rc::Rc::new(std::cell::RefCell::new(
                    super::shaped_cell::ShapedCell::default(),
                ))
            };
            let dict = super::store()
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .scope(scope.clamp(0, 2) as usize);
            let Some(dict) = dict else {
                return empty();
            };
            let view = dict.view();
            let blob = dict.blob();
            let Some(entry) = super::decode(view, blob, idx as usize) else {
                return empty();
            };
            // Display script option (readings-setting parity): the
            // table follows kana/Hepburn/Kunrei like the article.
            // The edge comes from the toggle states, same as search.
            let pref = Stored::load().reading;
            let mode = match (prefix, suffix) {
                (true, true) => crate::search::SearchMode::Middle,
                (false, true) => crate::search::SearchMode::Suffix,
                (true, false) => crate::search::SearchMode::Prefix,
                (false, false) => crate::search::SearchMode::Exact,
            };
            let row = super::shape_row(
                view,
                &entry,
                &query,
                mode,
                &inflection,
                &matched,
                &pref,
                dark,
                selected,
                &sel_ink,
            );
            std::rc::Rc::new(std::cell::RefCell::new(
                super::shaped_cell::ShapedCell::from_row(row),
            ))
        }
    }
}

/// One shaped row (the `shape_for` payload): heading and
/// reading in the display script, match-highlighted HTML pair,
/// inline small-tag meaning runs with tip spans, kana-only flag.
/// Split out so tests can pass the reading preference directly
/// (the slot reads it from settings; slot methods stay private).
pub struct ShapedRow {
    pub heading: String,
    pub reading: String,
    pub heading_html: String,
    pub reading_html: String,
    pub meaning_html: String,
    pub tag_spans: Vec<(u32, u32, String)>,
    pub kana_only: bool,
}

#[allow(
    clippy::too_many_arguments,
    reason = "shaping context passed whole from the slot"
)]
pub fn shape_row(
    view: &ArchivedDictIndex,
    entry: &EntryRecord,
    query: &str,
    mode: crate::search::SearchMode,
    inflection: &str,
    matched: &str,
    pref: &crate::settings::Reading,
    dark: bool,
    selected: bool,
    sel_ink: &str,
) -> ShapedRow {
    // Headings always show as packed, readings follow the mode.
    let heading = prefer_keb(view, entry, query, mode).to_string();
    let reading = display_reading(&prefer_reb(view, entry, query, mode), pref);
    let needle = if inflection.is_empty() {
        query
    } else {
        matched
    };
    let theme = RowTheme {
        dark,
        selected,
        sel_ink: sel_ink.to_string(),
    };
    let (sense_html, tag_spans) = meaning_runs_html(view, entry, inflection, &theme);
    ShapedRow {
        heading_html: highlight_html(&heading, needle, &theme),
        reading_html: highlight_html(&reading, needle, &theme),
        heading,
        reading,
        meaning_html: sense_html,
        tag_spans,
        kana_only: is_kana_entry(entry),
    }
}

use dict::gloss::{ArchivedDictIndex, EntryRecord};

/// Escape for inline HTML roles.
pub fn esc(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Theme inks mirroring `MaterialPalette` (dark/light hex pairs).
/// Theme + selection inks (MaterialPalette parity: selected rows
/// paint every run in the highlighted-text pen).
pub struct RowTheme {
    pub dark: bool,
    pub selected: bool,
    pub sel_ink: String,
}

fn inks(theme: &RowTheme) -> (String, String, String, String) {
    if theme.selected {
        let ink = theme.sel_ink.clone();
        return (ink.clone(), ink.clone(), ink.clone(), ink);
    }
    if theme.dark {
        (
            "#81C47F".into(),
            "#8AB4F8".into(),
            "#E57373".into(),
            "#9AA0A6".into(),
        )
    } else {
        (
            "#2E7D32".into(),
            "#0000FF".into(),
            "#C62828".into(),
            "#5F6368".into(),
        )
    }
}

/// First-occurrence match highlight (accent green, like the delegate).
pub fn highlight_html(text: &str, needle: &str, theme: &RowTheme) -> String {
    let (green, _, _, _) = inks(theme);
    if needle.is_empty() {
        return esc(text);
    }
    let Some(byte_at) = text.find(needle) else {
        return esc(text);
    };
    let start = text[..byte_at].encode_utf16().count();
    let len = needle.encode_utf16().count();
    // Re-slice on char boundaries for the escaped halves.
    let chars: Vec<char> = text.chars().collect();
    let char_at_utf16 = |mut units: usize| -> usize {
        let mut i = 0;
        while i < chars.len() && units > 0 {
            units -= chars[i].len_utf16();
            i += 1;
        }
        i
    };
    let s = char_at_utf16(start);
    let e = char_at_utf16(start + len);
    let pre: String = chars[..s].iter().collect();
    let mid: String = chars[s..e].iter().collect();
    let post: String = chars[e..].iter().collect();
    format!(
        "{}<font color=\"{green}\">{}</font>{}",
        esc(&pre),
        esc(&mid),
        esc(&post)
    )
}
