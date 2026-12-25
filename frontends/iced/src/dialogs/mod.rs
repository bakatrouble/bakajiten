//! Dialog contents: About and the update notice; Settings lives in `settings/`.

pub mod update;
pub mod settings;
pub mod kanji;

use crate::app::Msg;
use crate::ui::button::{self, button};
use iced::widget::{column, row, text};
use iced::Element;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Dialog {
    #[default]
    None,
    About,
    Settings,
}

/// Labels as the Qt settings dialog shows them, in `Theme` / `Reading` order.
const THEMES: [&str; 3] = ["System default", "Light", "Dark"];
const READINGS: [&str; 3] = ["Kana", "R\u{14d}maji (Hepburn)", "Romaji (Kunrei)"];

/// The About text of the Qt dialog: plain runs and links.
const ABOUT: [(&str, &str); 21] = [
    ("", "Japanese dictionary lookup with handwriting recognition.\n\nDictionaries: "),
    ("http://www.edrdg.org/", "JMdict"),
    ("", ", "),
    ("http://www.edrdg.org/", "JMnedict"),
    ("", " and "),
    ("http://www.edrdg.org/", "KANJIDIC2"),
    ("", " (Electronic Dictionary Research and Development Group, CC-BY-SA); kokugo entries from "),
    ("https://kaikki.org/jawiktionary/rawdata.html", "Japanese Wiktionary"),
    ("", " (CC-BY-SA 4.0) and the "),
    ("https://bond-lab.github.io/wnja/", "Japanese WordNet"),
    ("", " (CC-BY 4.0); JLPT levels by Jonathan Waller ("),
    ("http://www.tanos.co.uk/jlpt/", "Tanos"),
    ("", ", CC-BY).\n\nKanji: stroke data from "),
    ("https://kanjivg.tagaini.net/", "KanjiVG"),
    ("", " (CC-BY-SA 3.0).\n\nInspiration: deinflection, relevance ranking \u{2014} and the interface itself \u{2014} follow "),
    ("https://github.com/z1dev/zkanji", "zkanji"),
    ("", " by S\u{f3}lyom Zoltán (see the "),
    ("https://zkanji.wordpress.com/2011/01/09/zkanji-under-the-hood-handwriting-recognition/", "under-the-hood writeup"),
    ("", "). Handwriting recognition is a clean-room reimplementation of Google's ML Kit Digital Ink Recognition ("),
    ("https://github.com/anchpop/mlkit-ink", "mlkit-ink"),
    ("", "), derived by reverse engineering its shipped models.\n\nLicensed under the MIT License (see the LICENSE file)."),
];

pub fn about<'a>(theme: &iced::Theme) -> Element<'a, Msg> {
    use crate::widgets::selectable::{selectable_text, selection_area};
    use iced::widget::span;
    let pal = shadcn_iced_core::tokens(theme).palette;
    let mut spans = vec![
        span("bakajiten ".to_string() + env!("CARGO_PKG_VERSION") + " by ").size(13.0).color(pal.foreground),
        span("bakatrouble").size(13.0).color(pal.primary).underline(true).link("https://github.com/bakatrouble/".to_string()),
        span("\n").size(13.0),
    ];
    for (url, label) in ABOUT.iter().filter(|(_, l)| !l.is_empty()) {
        let s = span(label.to_string()).size(13.0);
        spans.push(if url.is_empty() { s.color(pal.foreground) } else { s.color(pal.primary).underline(true).link(url.to_string()) });
    }
    selection_area(
        selectable_text::<String, Msg>(spans).width(iced::Fill).wrapping(iced::widget::text::Wrapping::Word).on_link_click(Msg::OpenUrl),
    )
    .on_copy(Msg::Copy)
    .into()
}

/// Opens `url` in the system browser.
pub fn open_url(url: &str) {
    let opener = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    let _ = std::process::Command::new(opener).arg(url).spawn();
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SettingsPage {
    #[default]
    General,
    Fonts,
    Dictionaries,
}


pub fn update(u: &crate::update::Update) -> Element<'_, Msg> {
    use crate::update::{Msg as U, Status, current};
    match &u.status {
        Status::Newer(f) => {
            let intro = if f.asset.is_some() {
                format!("bakajiten {} is available (you have {}).", f.version, current())
            } else {
                format!("bakajiten {} is available (you have {}), but it has no build for this platform yet.", f.version, current())
            };
            let mut actions = row![
                button("Do not notify about this version")
                    .variant(button::Variant::Ghost)
                    .on_press(Msg::Update(U::Skip)),
                iced::widget::space::horizontal(),
                button("Later").variant(button::Variant::Secondary).on_press(Msg::Update(U::Later)),
            ]
            .spacing(8);
            if f.asset.is_some() {
                actions = actions.push(button("Update now").on_press(Msg::Update(U::Install)));
            }
            column![
                text(intro),
                crate::ui::scroll_area::scroll_area(text(f.notes.as_str()).size(12)).height(200),
                actions,
            ]
            .spacing(10)
            .into()
        }
        Status::Installing(f, percent) => column![
            crate::ui::progress::progress_with_label(format!("Downloading bakajiten {}", f.version), *percent),
            text("bakajiten restarts when the download is done.").size(12),
        ]
        .spacing(10)
        .into(),
        Status::Message(_, t) => text(t.as_str()).into(),
        _ => text("").into(),
    }
}
