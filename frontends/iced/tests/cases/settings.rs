use iced::advanced::graphics::text::cosmic_text as ct;
use bakajiten_iced::app::Msg;
use bakajiten_iced::app::dialog::Dialog;

use crate::support::{apply, boot, messages, ui};

#[test]
fn settings_save_at_once_and_scale_waits_for_release() {
    use bakajiten_iced::features::settings::Msg as S;
    let mut state = boot();
    let _ = bakajiten_iced::app::update(&mut state, Msg::OpenDialog(Dialog::Settings));
    let flip = !state.settings.check_updates;
    let _ = bakajiten_iced::app::update(&mut state, Msg::Settings(S::CheckUpdates(flip)));
    assert_eq!(state.settings.check_updates, flip, "applied without OK");
    assert_eq!(state.toasts.len(), 1, "saved toast");
    let _ = bakajiten_iced::app::update(&mut state, Msg::Settings(S::CheckUpdates(!flip)));
    assert_eq!(state.toasts.len(), 1, "one toast, replaced");
    let scale = if state.settings.scale == 150 { 125 } else { 150 };
    let _ = bakajiten_iced::app::update(&mut state, Msg::Settings(S::Scale(scale)));
    assert_ne!(state.settings.scale, scale, "dragging only changes the draft");
    assert_eq!(state.settings_ui.draft.scale, scale);
    let _ = bakajiten_iced::app::update(&mut state, Msg::Settings(S::ScaleRelease));
    assert_eq!(state.settings.scale, scale, "release applies it");
    let id = state.toasts[0].id;
    let _ = bakajiten_iced::app::update(&mut state, Msg::CloseToast(id));
    assert!(state.toasts.is_empty());
}

/// The family the engine draws `text` with when asked for the sans font.
fn drawn_with(text: &str) -> String {
    drawn_as(text, ct::Family::Name("Geist"))
}

fn drawn_as(text: &str, family: ct::Family<'_>) -> String {
    drawn(text, family, 400)
}

fn drawn_with_weight(text: &str, family: &str, weight: u16) -> String {
    drawn(text, ct::Family::Name(family), weight)
}

fn drawn(text: &str, family: ct::Family<'_>, weight: u16) -> String {
    use iced::advanced::graphics::text::font_system;
    let mut sys = font_system().write().expect("font system");
    let raw = sys.raw();
    let mut buffer = ct::Buffer::new(raw, ct::Metrics::new(16.0, 20.0));
    let attrs = ct::Attrs::new().family(family).weight(ct::Weight(weight));
    buffer.set_text(raw, text, &attrs, ct::Shaping::Advanced, None);
    buffer.shape_until_scroll(raw, false);
    let id = buffer.layout_runs().next().and_then(|r| r.glyphs.first().map(|g| g.font_id)).expect("a glyph");
    raw.db().face(id).and_then(|f| f.families.first().map(|(n, _)| n.clone())).unwrap_or_default()
}

#[test]
fn picked_cjk_font_is_the_fallback_for_kanji() {
    use bakajiten_iced::platform::fonts::{cjk, fallback};
    let Some(family) = cjk::japanese_families().into_iter().last() else { return };
    let _ = cjk::apply::<()>(&format!("system:{family}"));
    let got = drawn_with("日本語");
    fallback::install(None);
    assert!(got.starts_with(family.split(' ').next().unwrap_or("")) || got == family, "drawn with {got}, picked {family}");
}

#[test]
fn primary_font_is_the_generic_sans_serif() {
    use bakajiten_iced::platform::fonts::cjk;
    let families = cjk::system_families();
    let Some(family) = families.iter().find(|f| f.as_str() != "Geist" && f.contains("Sans")) else { return };
    cjk::apply_latin(family);
    let got = drawn_as("Hello", ct::Family::SansSerif);
    cjk::apply_latin("");
    assert!(got.starts_with(family.as_str()) || family.starts_with(&got), "drawn with {got}, picked {family}");
}

#[test]
fn picked_family_answers_every_weight() {
    use bakajiten_iced::platform::fonts::cjk;
    let Some(family) = cjk::system_families().into_iter().find(|f| f == "DejaVu Serif") else { return };
    cjk::apply_latin(&family);
    let medium = drawn_with_weight("File", &family, 500);
    cjk::apply_latin("");
    assert_eq!(medium, family, "Medium text stays in the picked family");
}

#[test]
fn opening_the_dictionaries_page_checks_for_updates() {
    use bakajiten_iced::features::settings::{Msg as S, SettingsPage};
    let mut state = boot();
    let _ = bakajiten_iced::app::update(&mut state, Msg::OpenDialog(Dialog::Settings));
    state.manager.checking = false;
    state.settings_ui.page = SettingsPage::General;
    let _ = bakajiten_iced::app::update(&mut state, Msg::Settings(S::Page(SettingsPage::Fonts)));
    assert!(!state.manager.checking, "other pages do not check");
    let _ = bakajiten_iced::app::update(&mut state, Msg::Settings(S::Page(SettingsPage::Dictionaries)));
    assert!(state.manager.checking, "the page starts a check");
}

#[test]
fn dictionaries_dialog_lists_files() {
    let mut state = boot();
    state.dialog = Dialog::Settings;
    let mut sim = ui(&state);
    sim.click("Dictionaries").expect("sidebar item");
    let out = messages(sim);
    apply(&mut state, out);
    let mut sim = ui(&state);
    assert!(sim.find("Download required").is_ok());
    assert!(sim.find("Handwriting model").is_ok());
}

#[test]
fn fonts_page_shows_both_pickers_and_downloads() {
    use bakajiten_iced::features::settings::SettingsPage;
    let mut state = boot();
    let _ = bakajiten_iced::app::update(&mut state, Msg::OpenDialog(Dialog::Settings));
    let _ = bakajiten_iced::app::update(&mut state, Msg::Settings(bakajiten_iced::features::settings::Msg::Page(SettingsPage::Fonts)));
    {
        let mut sim = ui(&state);
        assert!(sim.find("Primary font").is_ok());
        assert!(sim.find("CJK font").is_ok());
        assert!(sim.find("Download CJK fonts").is_ok());
    }
    let _ = bakajiten_iced::app::update(&mut state, Msg::Settings(bakajiten_iced::features::settings::Msg::LatinPick("Foo".into())));
    assert_eq!(state.settings_ui.draft.latin_font, "Foo");
    let _ = bakajiten_iced::app::update(&mut state, Msg::Settings(bakajiten_iced::features::settings::Msg::FontQuery(1, "no".into())));
    assert_eq!(state.settings_ui.fonts.query[1], "no");
}

#[test]
fn missing_required_data_is_detected_from_the_rows() {
    let mut state = boot();
    state.manager.rows = vec![bakajiten_iced::features::settings::dictionaries::Row {
        file: "jmdict.bin".into(),
        label: "JMdict".into(),
        present: false,
        optional: false,
        version: String::new(),
        update: String::new(),
    }];
    assert!(state.manager.missing_required());
}
