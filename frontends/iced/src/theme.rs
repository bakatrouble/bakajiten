//! The app's shadcn theme: Mauve base, Orange accent, small radius.

use appcore::settings::Theme as T;
use shadcn_iced_core::theme::{self, Accent, BaseColor, Radius};

/// Theme for the setting (System follows the OS mode).
pub fn build(setting: T, os_light: bool) -> iced::Theme {
    let mode = match setting {
        T::Light => theme::Mode::Light,
        T::System if os_light => theme::Mode::Light,
        _ => theme::Mode::Dark,
    };
    theme::Config::new(BaseColor::Mauve, mode)
        .accent(Accent::Orange)
        .radius_preset(Radius::Small)
        .palette(move |p| {
            // The light borders are barely visible on white; darken them.
            if mode == theme::Mode::Light {
                let black = iced::Color::BLACK;
                p.border = theme::mix(p.border, black, 0.14);
                p.input = theme::mix(p.input, black, 0.14);
            }
        })
        .build()
}
