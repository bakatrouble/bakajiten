//! The dialog selector and the About dialog.

use crate::app::Msg;
use iced::Element;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Dialog {
    #[default]
    None,
    About,
    Settings,
    Kana,
}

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
    use crate::widgets::vendored::selectable::{selectable_text, selection_area};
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
