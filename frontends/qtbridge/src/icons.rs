//! Theme-tinted toolbar icons (ports `ButtonIcon`).
//!
//! The Widgets buttons are icon-only (text cleared) with `currentColor`
//! SVG artwork re-tinted at render time in the `ButtonText` pen.
//! Same contract here: [`icon_data_url`] embeds the SVG with
//! `currentColor` replaced by the caller's ink as a data URL, so QML
//! `Image` elements need no extra effect modules.

/// Tint `name` (`kebab-case`, files under `src/icons/`) with `ink`
/// (`#rrggbb`) and return it as an image data URL.
pub fn icon_data_url(name: &str, ink: &str) -> String {
    let raw: Option<&str> = match name {
        "close" => Some(include_str!("icons/close.svg")),
        "dictionary" => Some(include_str!("icons/dictionary.svg")),
        "erase" => Some(include_str!("icons/erase.svg")),
        "grid" => Some(include_str!("icons/grid.svg")),
        "kana" => Some(include_str!("icons/kana.svg")),
        "latin" => Some(include_str!("icons/latin.svg")),
        "pen" => Some(include_str!("icons/pen.svg")),
        "prefix" => Some(include_str!("icons/prefix.svg")),
        "redo" => Some(include_str!("icons/redo.svg")),
        "suffix" => Some(include_str!("icons/suffix.svg")),
        "undo" => Some(include_str!("icons/undo.svg")),
        _ => None,
    };
    let Some(svg) = raw else {
        return String::new();
    };
    let tinted = svg.replace("currentColor", ink);
    let encoded: String = tinted
        .replace('#', "%23")
        .replace('<', "%3C")
        .replace('>', "%3E")
        .replace('\n', "");
    format!("data:image/svg+xml;utf8,{encoded}")
}
