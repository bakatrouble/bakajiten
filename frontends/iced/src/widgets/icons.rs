//! The app's own icons. They live in the same font as the Lucide glyphs
//! the code uses (built by `build.rs`, family `lucide`), so an [`AppIcon`]
//! goes wherever a Lucide [`Icon`] does:
//! `button::icon_button(AppIcon::Handwriting)`.

pub const BYTES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/bakajiten-icons.ttf"));

include!(concat!(env!("OUT_DIR"), "/app_icons.rs"));
