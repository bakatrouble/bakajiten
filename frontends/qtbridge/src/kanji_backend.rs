//! Kanji dialog backend (QML `KanjiBackend`).
//!
//! One-to-one port of `KanjiDialog`, `KanjiStrokeView`, `KanjiInfo`,
//! `KanjiTooltip`/`KanjiHover` (under `frontends/qt/src/ui/kanji/`,
//! `core/dictionary/KanjiInfo`, `widgets/tooltip/`), built on the
//! native `dict::kanji` record API: Info tab (stroke-order diagram
//! source, detail rows, playback state lives in QML), Words tab
//! (via `DictionaryBackend`), Parts / Part of strips, hover cards.
//! Data crosses to QML as QObjects (`KanjiInfo`, `Stroke`), never
//! QObjects.

use crate::store::store;

use qtbridge::qobject;

/// One compiled detail row (key + preformatted value).
#[qobject]
pub mod detail_row {
    #[derive(Default)]
    pub struct DetailRow {
        key: String,
        value: String,
    }

    impl DetailRow {
        qproperty!("key", Member = key, Notify = key_changed);
        qproperty!("value", Member = value, Notify = value_changed);

        #[qsignal]
        fn key_changed(&mut self);
        #[qsignal]
        fn value_changed(&mut self);

        pub fn new(key: String, value: String) -> Self {
            Self { key, value }
        }
    }
}

/// Kanji detail card as a QObject (hover tooltip + Info tab).
#[qobject]
pub mod kanji_info {
    #[derive(Default)]
    pub struct KanjiInfo {
        character: String,
        on: Vec<String>,
        kun: Vec<String>,
        meanings: Vec<String>,
        strokes: i32,
        grade: i32,
        jlpt: i32,
        radical: i32,
        radical_glyph: String,
        parts: Vec<String>,
        details: Vec<std::rc::Rc<std::cell::RefCell<super::detail_row::DetailRow>>>,
    }

    impl KanjiInfo {
        qproperty!("character", Member = character, Notify = character_changed);
        qproperty!("on", Member = on, Notify = on_changed);
        qproperty!("kun", Member = kun, Notify = kun_changed);
        qproperty!("meanings", Member = meanings, Notify = meanings_changed);
        qproperty!("strokes", Member = strokes, Notify = strokes_changed);
        qproperty!("grade", Member = grade, Notify = grade_changed);
        qproperty!("jlpt", Member = jlpt, Notify = jlpt_changed);
        qproperty!("radical", Member = radical, Notify = radical_changed);
        qproperty!(
            "radicalGlyph",
            Member = radical_glyph,
            Notify = radical_glyph_changed
        );
        qproperty!("parts", Member = parts, Notify = parts_changed);
        qproperty!("details", Member = details, Notify = details_changed);

        #[qsignal]
        fn character_changed(&mut self);
        #[qsignal]
        fn on_changed(&mut self);
        #[qsignal]
        fn kun_changed(&mut self);
        #[qsignal]
        fn meanings_changed(&mut self);
        #[qsignal]
        fn strokes_changed(&mut self);
        #[qsignal]
        fn grade_changed(&mut self);
        #[qsignal]
        fn jlpt_changed(&mut self);
        #[qsignal]
        fn radical_changed(&mut self);
        #[qsignal]
        fn radical_glyph_changed(&mut self);
        #[qsignal]
        fn parts_changed(&mut self);
        #[qsignal]
        fn details_changed(&mut self);

        pub fn from_record(r: &dict::kanji::KanjiRecord) -> Self {
            use dict::kanji::display::radical_glyph;
            // Detail rows compiled once in Rust (KanjiDialog
            // parity): the FFI entry view feeds kanji_details;
            // the dialog maps keys to captions.
            let entry = dict::ffi::records::KanjiEntry {
                character: r.character.to_string(),
                on: r.on.clone(),
                kun: r.kun.clone(),
                meanings: r.meanings_en.clone(),
                grade: r.grade,
                jlpt: r.jlpt,
                freq: r.freq,
                strokes: r.strokes.len() as u32,
                radical: r.radical,
                parts: r.parts.iter().map(|c| c.to_string()).collect(),
                jis208: r.jis208_code.map(|k| dict::ffi::records::JisKuten {
                    ku: k[0],
                    ten: k[1],
                }),
                nanori: r.nanori.clone(),
                rad_names: r.rad_names.clone(),
                chinese: r.chinese.clone(),
                korean: r.korean.clone(),
                vietnamese: r.vietnamese.clone(),
                skip: r.skip.iter().map(|s| s.to_string()).collect(),
                skip_misgrade: r.skip_misgrade,
                four_corner: r.four_corner.iter().map(|c| c.to_string()).collect(),
                deroo: r.deroo.iter().map(|d| d.to_string()).collect(),
                sh_desc: r.sh_desc.iter().map(|d| d.to_string()).collect(),
                jis208_refs: r.jis208.iter().map(|k| k.to_string()).collect(),
                jis212: r.jis212.iter().map(|k| k.to_string()).collect(),
                jis213: r.jis213.iter().map(|k| k.to_string()).collect(),
                deroo_variant: r.deroo_variant.iter().map(|d| d.to_string()).collect(),
                nelson_c: r.nelson_c.iter().map(|n| n.to_string()).collect(),
                njecd: r.njecd.iter().map(|n| n.to_string()).collect(),
                oneill: r.oneill.iter().map(|o| o.to_string()).collect(),
                s_h: r.s_h.clone(),
            };
            let details = dict::kanji::display::kanji_details(&entry)
                .into_iter()
                .map(|row| {
                    std::rc::Rc::new(std::cell::RefCell::new(super::detail_row::DetailRow::new(
                        format!("{:?}", row.key),
                        row.value,
                    )))
                })
                .collect();
            Self {
                character: r.character.to_string(),
                on: r.on.clone(),
                kun: r.kun.clone(),
                meanings: r.meanings_en.clone(),
                strokes: r.strokes.len() as i32,
                grade: r.grade.map(|g| g as i32).unwrap_or(-1),
                jlpt: r.jlpt.map(|j| j as i32).unwrap_or(-1),
                radical: r.radical.map(|n| n as i32).unwrap_or(-1),
                radical_glyph: radical_glyph(r.radical.unwrap_or(0)),
                parts: r.parts.iter().map(|c| c.to_string()).collect(),
                details,
            }
        }
    }
}

/// One pen-space point (0..255) as a QObject.
#[qobject]
pub mod stroke_point {
    #[derive(Default)]
    pub struct StrokePoint {
        x: f32,
        y: f32,
    }

    impl StrokePoint {
        qproperty!("x", Member = x, Notify = x_changed);
        qproperty!("y", Member = y, Notify = y_changed);

        #[qsignal]
        fn x_changed(&mut self);
        #[qsignal]
        fn y_changed(&mut self);

        pub fn new(x: f32, y: f32) -> Self {
            Self { x, y }
        }
    }
}

/// One stroke polyline as a QObject.
#[qobject]
pub mod stroke {
    #[derive(Default)]
    pub struct Stroke {
        points: Vec<std::rc::Rc<std::cell::RefCell<super::stroke_point::StrokePoint>>>,
    }

    impl Stroke {
        qproperty!("points", Member = points, Notify = points_changed);

        #[qsignal]
        fn points_changed(&mut self);

        pub fn from_stroke(s: &dict::kanji::Stroke) -> Self {
            Self {
                points: s
                    .0
                    .iter()
                    .map(|p| {
                        std::rc::Rc::new(std::cell::RefCell::new(
                            super::stroke_point::StrokePoint::new(p.x, p.y),
                        ))
                    })
                    .collect(),
            }
        }
    }
}

#[qobject]
pub mod backend {
    #[derive(Default)]
    pub struct KanjiBackend {
        character: String,
        info: std::rc::Rc<std::cell::RefCell<super::kanji_info::KanjiInfo>>,
        strokes: Vec<std::rc::Rc<std::cell::RefCell<super::stroke::Stroke>>>,
    }

    impl KanjiBackend {
        qproperty!(
            "character",
            Member = character,
            Write = set_character,
            Notify = character_changed
        );
        qproperty!("info", Member = info, Notify = info_changed);
        qproperty!("strokes", Member = strokes, Notify = strokes_changed);

        fn set_character(&mut self, v: String) {
            self.character = v;
            self.character_changed();
        }

        #[qsignal]
        fn character_changed(&mut self);
        #[qsignal]
        fn info_changed(&mut self);
        #[qsignal]
        fn strokes_changed(&mut self);

        fn find_record(ch: char) -> Option<dict::kanji::KanjiRecord> {
            find_record(ch)
        }

        /// Kanji-only filter for hover cards (KanjiHover parity):
        /// kana, latin and digits never open a card — even when
        /// the bank holds a record for them (KanjiVG ships kana).
        /// Single Han characters pass.
        #[qslot]
        pub fn is_kanji(&self, text: String) -> bool {
            let mut chars = text.chars();
            let (Some(_), None) = (chars.next(), chars.next()) else {
                return false;
            };
            !dict::romaji::is_kana(&text)
        }
        /// First kanji character with a record, for hover cards and
        /// double-click (kana-only text yields nothing).
        #[qslot]
        fn first_kanji(&self, text: String) -> String {
            first_kanji_in(&text)
                .map(|c| c.to_string())
                .unwrap_or_default()
        }

        /// Open one kanji (dialog open / double-click / hover pin).
        /// Multi-char text opens the first character with a kanji
        /// record; kana-only text is ignored (kanji-only filter).
        #[qslot]
        fn open(&mut self, ch: String) {
            let Some(first) = first_kanji_in(&ch) else {
                return;
            };
            let Some(record) = Self::find_record(first) else {
                return;
            };
            self.set_character(first.to_string());
            *self.info.borrow_mut() = super::kanji_info::KanjiInfo::from_record(&record);
            self.info_changed();
            self.strokes = record
                .strokes
                .iter()
                .map(|s| {
                    std::rc::Rc::new(std::cell::RefCell::new(super::stroke::Stroke::from_stroke(
                        s,
                    )))
                })
                .collect();
            self.strokes_changed();
        }

        /// Detail card QObject (hover tooltip + Info tab rows).
        /// Empty (character "") when the char has no record.
        #[qslot]
        fn card_for(
            &self,
            ch: String,
        ) -> std::rc::Rc<std::cell::RefCell<super::kanji_info::KanjiInfo>> {
            single_char(&ch)
                .and_then(find_record)
                .map(|r| {
                    std::rc::Rc::new(std::cell::RefCell::new(
                        super::kanji_info::KanjiInfo::from_record(&r),
                    ))
                })
                .unwrap_or_default()
        }

        /// Characters containing `part` (Part of strip), file order.
        #[qslot]
        fn part_of(&self, part: String) -> Vec<String> {
            let Some(ch) = single_char(&part) else {
                return Vec::new();
            };
            let store = super::store().lock().unwrap_or_else(|e| e.into_inner());
            let chars: Vec<String> = store
                .kanji
                .clone()
                .map(|kanji| {
                    kanji
                        .file
                        .records
                        .iter()
                        .filter(|r| r.parts.contains(&ch))
                        .map(|r| r.character.to_string())
                        .collect()
                })
                .unwrap_or_default();
            drop(store);
            chars
        }
    }

    pub fn single_char(s: &str) -> Option<char> {
        let mut chars = s.chars();
        let ch = chars.next()?;
        chars.next().is_none().then_some(ch)
    }
    /// First character outside the kana range that owns a kanji
    /// record (hover/double-click kanji resolution).
    fn first_kanji_in(text: &str) -> Option<char> {
        text.chars()
            .find(|c| (*c < 'ぁ' || *c > 'ヿ') && find_record(*c).is_some())
    }

    fn find_record(ch: char) -> Option<dict::kanji::KanjiRecord> {
        let store = super::store().lock().unwrap_or_else(|e| e.into_inner());
        let kanji = store.kanji.clone()?;
        drop(store);
        kanji
            .file
            .records
            .iter()
            .find(|r| r.character == ch)
            .cloned()
    }
}
