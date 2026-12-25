use crate::app::Msg as App;
use super::{Msg, msg};
use crate::ui::field::{Orientation, field};
use crate::ui::select::select;
use appcore::settings::{Reading, Settings, Theme};
use iced::{Element, Fill};
use iced::widget::{row, text};
use crate::ui::checkbox::checkbox;

pub fn page(s: &Settings) -> Element<'_, App> {
    let theme_at = |label: &str| [Theme::System, Theme::Light, Theme::Dark][THEMES.iter().position(|t| *t == label).unwrap_or(0)];
    let reading_at = |label: &str| [Reading::Kana, Reading::Hepburn, Reading::Kunrei][READINGS.iter().position(|r| *r == label).unwrap_or(0)];
    let theme = select(Some(THEMES[s.theme as usize]), move |t: &'static str| msg(Msg::Theme(theme_at(t)))).options(THEMES);
    let reading = select(Some(READINGS[s.reading as usize]), move |r: &'static str| msg(Msg::Reading(reading_at(r)))).options(READINGS);
    let scale = row![
        crate::ui::slider::slider(75.0..=200.0, s.scale as f32, |v| msg(Msg::Scale(Settings::snap_scale(v as u32))))
            .on_release(msg(Msg::ScaleRelease))
            .step(25.0)
            .width(Fill),
        text(format!("{}%", s.scale)).width(48),
    ]
        .spacing(10)
        .align_y(iced::Center);
    iced::widget::column![
        field("Theme", theme.width(160)),
        field("Readings", reading.width(160)),
        field("Interface scale", scale.width(240)),
        field("Check for updates automatically", checkbox(s.check_updates).on_toggle(|on| msg(Msg::CheckUpdates(on))))
            .orientation(Orientation::Horizontal),
    ]
        .spacing(12)
        .into()
}

/// Labels as the Qt settings dialog shows them, in `Theme` / `Reading` order.
const THEMES: [&str; 3] = ["System default", "Light", "Dark"];
const READINGS: [&str; 3] = ["Kana", "R\u{14d}maji (Hepburn)", "Romaji (Kunrei)"];
