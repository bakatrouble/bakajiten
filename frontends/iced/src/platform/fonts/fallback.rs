//! Qt-like font fallback: glyphs the application font lacks come from the
//! picked CJK font first (for Han, kana and Hangul), then from the platform
//! lists. Replaces the text engine's fallback in place.

use std::borrow::Cow;

use iced::advanced::graphics::text::{cosmic_text, font_system};
use cosmic_text::fontdb::{Database, Style, Weight};
use cosmic_text::{Fallback, FontSystem, PlatformFallback};
use unicode_script::Script;

struct Picked {
    cjk: &'static [&'static str],
    platform: PlatformFallback,
}

impl Fallback for Picked {
    fn common_fallback(&self) -> &[&'static str] {
        self.platform.common_fallback()
    }

    fn forbidden_fallback(&self) -> &[&'static str] {
        self.platform.forbidden_fallback()
    }

    fn script_fallback(&self, script: Script, locale: &str) -> &[&'static str] {
        if !self.cjk.is_empty() && matches!(script, Script::Han | Script::Hiragana | Script::Katakana | Script::Hangul) {
            return self.cjk;
        }
        self.platform.script_fallback(script, locale)
    }
}

/// Make `family` the fallback for CJK scripts (`None`: the platform's own).
pub fn install(family: Option<&'static str>) {
    let cjk: &'static [&'static str] = match family {
        Some(f) => Box::leak(Box::new([f])),
        None => &[],
    };
    let Ok(mut sys) = font_system().write() else { return };
    let raw = sys.raw();
    let (locale, mut db) = (raw.locale().to_string(), raw.db().clone());
    if let Some(f) = family {
        fill_weights(&mut db, f);
    }
    *sys.raw() = FontSystem::new_with_locale_and_db_and_fallback(locale, db, Picked { cjk, platform: PlatformFallback });
    // Loading a font is the only way to bump the engine's version, which
    // makes laid out text shape again with the new fallback.
    sys.load_font(Cow::Owned(crate::widgets::icons::BYTES.to_vec()));
}

/// Make `family` what the generic sans-serif font resolves to; the windows'
/// default font is that generic family, so all text follows at once.
pub fn set_sans_serif(family: &str) {
    let Ok(mut sys) = font_system().write() else { return };
    fill_weights(sys.raw().db_mut(), family);
    sys.raw().db_mut().set_sans_serif_family(family);
    sys.load_font(Cow::Owned(crate::widgets::icons::BYTES.to_vec()));
}

/// The engine matches a named family's weight exactly, so text asking for
/// Medium or Semibold would leave a family that has only Regular and Bold.
/// Give every weight a face: a copy of the nearest one (Qt picks the
/// closest weight too).
fn fill_weights(db: &mut Database, family: &str) {
    let own: Vec<_> = db
        .faces()
        .filter(|f| f.style == Style::Normal && f.families.first().is_some_and(|(n, _)| n.eq_ignore_ascii_case(family)))
        .cloned()
        .collect();
    for want in (1..=9).map(|n| n * 100) {
        if own.iter().any(|f| f.weight.0 == want) {
            continue;
        }
        let Some(near) = own.iter().min_by_key(|f| f.weight.0.abs_diff(want)) else { return };
        let mut copy = near.clone();
        copy.weight = Weight(want);
        db.push_face_info(copy);
    }
}
