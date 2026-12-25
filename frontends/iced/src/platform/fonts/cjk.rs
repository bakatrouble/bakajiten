//! The selected CJK/UI font (Settings > Fonts): a catalog font loaded
//! from the data directory or an installed system family. Text that
//! shows Japanese asks for [`font`]; the default is the bundled sans.

use std::sync::RwLock;

use appcore::fonts::{self, SYSTEM_PREFIX};
use iced::{Font, Task};

static SELECTED: RwLock<Option<Font>> = RwLock::new(None);

/// Font for kana, kanji and Hangul text.
pub fn font() -> Font {
    SELECTED
        .read()
        .ok()
        .and_then(|g| *g)
        .unwrap_or_else(shadcn_iced_core::font::sans)
}

/// Make the primary font the application's sans family (empty: the
/// bundled default). The windows' default font is the generic sans-serif
/// family, which is pointed at it, so every text follows at once.
pub fn apply_latin(family: &str) {
    let family = family.trim();
    let family = if family.is_empty() { shadcn_iced_core::font::GEIST } else { family };
    if let iced::font::Family::Name(name) = family_font(family).family {
        shadcn_iced_core::font::set_sans(name);
    }
    crate::platform::fonts::fallback::set_sans_serif(family);
}

fn set(family: Option<String>) {
    let font = family.map(|f| family_font(&f));
    crate::platform::fonts::fallback::install(font.and_then(|f| match f.family {
        iced::font::Family::Name(n) => Some(n),
        _ => None,
    }));
    if let Ok(mut g) = SELECTED.write() {
        *g = font;
    }
}

/// Apply a `settings.font` value (catalog id, `system:<family>` or
/// empty). Catalog fonts are loaded from disk first.
pub fn apply<M: Send + 'static>(value: &str) -> Task<M> {
    if let Some(family) = value.strip_prefix(SYSTEM_PREFIX).map(str::trim).filter(|f| !f.is_empty()) {
        set(Some(family.to_string()));
        return Task::none();
    }
    let Some(spec) = fonts::find(value).filter(|f| fonts::is_installed(f)) else {
        set(None);
        return Task::none();
    };
    let Ok(bytes) = std::fs::read(fonts::path_of(spec)) else {
        set(None);
        return Task::none();
    };
    set(Some(spec.family.to_string()));
    iced::font::load(bytes).discard()
}

/// Installed system families, per-weight faces collapsed, sorted.
pub fn system_families() -> Vec<String> {
    let mut names: Vec<String> = {
        let Ok(mut sys) = iced::advanced::graphics::text::font_system().write() else {
            return Vec::new();
        };
        sys.raw()
            .db()
            .faces()
            .filter_map(|f| f.families.first().map(|(n, _)| n.clone()))
            .collect()
    };
    names.sort();
    names.dedup();
    fonts::collapse_faces(names)
}

/// Font for a family name, interned (iced wants `&'static str`).
pub fn family_font(name: &str) -> Font {
    use std::collections::HashMap;
    use std::sync::Mutex;
    static NAMES: Mutex<Option<HashMap<String, &'static str>>> = Mutex::new(None);
    let mut g = NAMES.lock().unwrap_or_else(|e| e.into_inner());
    let map = g.get_or_insert_with(HashMap::new);
    let s: &'static str = match map.get(name) {
        Some(s) => s,
        None => {
            let s: &'static str = Box::leak(name.to_string().into_boxed_str());
            map.insert(name.to_string(), s);
            s
        }
    };
    Font::with_name(s)
}

/// Installed families whose face maps あ (Qt's Japanese
/// writing-system query), per-weight faces collapsed, sorted. Probed
/// once per run.
pub fn japanese_families() -> Vec<String> {
    static CACHE: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    CACHE
        .get_or_init(|| {
            let Ok(mut sys) = iced::advanced::graphics::text::font_system().write() else {
                return Vec::new();
            };
            let db = sys.raw().db();
            let mut names: Vec<String> = db
                .faces()
                .filter(|f| {
                    db.with_face_data(f.id, |data, idx| {
                        {
                            use skrifa::MetadataProvider;
                            skrifa::FontRef::from_index(data, idx).is_ok_and(|f| f.charmap().map('あ').is_some())
                        }
                    })
                    .unwrap_or(false)
                })
                .filter_map(|f| f.families.first().map(|(n, _)| n.clone()))
                .collect();
            names.sort();
            names.dedup();
            fonts::collapse_faces(names)
        })
        .clone()
}
