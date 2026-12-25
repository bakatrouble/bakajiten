//! Settings > Dictionaries: a row per data file with its status and an
//! icon button to download, update or remove it, and the bulk actions.

use appcore::store;
use iced::widget::{column, row, text};
use iced::{Element, Fill};
use shadcn_iced_core::icon::{Icon, lucide};
use shadcn_iced_core::tokens;

use super::{self as dictionaries, Manager, Status};
use crate::app::Msg;
use crate::ui::button::{self, button};
use crate::widgets::vendored::selectable::{selectable_text, selection_area};
use iced::widget::span;

pub fn page(m: &Manager) -> Element<'_, Msg> {
    let mut col = column![].spacing(8);
    for r in &m.rows {
        let busy = m.busy.contains(&r.file);
        let gz = m.download_size(&r.file);
        let act = |icon: Icon, v: button::Variant, msg: dictionaries::Msg| {
            if busy {
                button::Button::new(crate::ui::spinner::spinner().size(16.0)).size(button::Size::Icon).variant(v)
            } else {
                button::icon_button(icon).variant(v).on_press(Msg::Data(msg))
            }
        };
        let dim = |t: &str| text(t.to_string()).size(12).style(|th: &iced::Theme| iced::widget::text::Style { color: Some(tokens(th).palette.muted_foreground) });
        let current = if !r.present {
            "Not installed".to_string()
        } else if r.version.is_empty() {
            "Installed".to_string()
        } else {
            format!("Installed: {}", r.version)
        };
        let mut info = column![text(r.label.as_str()), dim(&current)].spacing(2);
        if !r.update.is_empty() || (!r.present && gz > 0) {
            let sep = if !r.update.is_empty() && gz > 0 { " · " } else { "" };
            let mb = |n: u64| format!("{:.1} MB", n as f64 / 1_048_576.0);
            let mut t = if r.update.is_empty() { String::new() } else { format!("{} available", r.update) };
            if gz > 0 {
                t.push_str(sep);
                t.push_str(&format!("{} download", mb(gz)));
            }
            info = info.push(dim(&t));
        } else if r.present {
            info = info.push(dim("✔ Up to date"));
        }
        if busy {
            info = info.push(crate::ui::progress::progress(m.progress.get(&r.file).copied().unwrap_or(0.0)));
        }
        let mut line = row![info.width(Fill)].spacing(8).align_y(iced::Center);
        if !r.present || !r.update.is_empty() {
            line = line.push(act(lucide::DOWNLOAD, button::Variant::Secondary, dictionaries::Msg::Download(r.file.clone())));
        }
        if r.present {
            let remove = button::icon_button(lucide::TRASH).variant(button::Variant::Destructive);
            line = line.push(if busy { remove } else { remove.on_press(Msg::Data(dictionaries::Msg::Remove(r.file.clone()))) });
        }
        col = col.push(line);
    }
    let footer = column![
        row![
            if m.checking {
                button::Button::new(crate::ui::spinner::spinner().size(16.0)).size(button::Size::Icon).variant(button::Variant::Outline)
            } else {
                button::icon_button(lucide::REFRESH_CW).variant(button::Variant::Outline).on_press(Msg::Data(dictionaries::Msg::Check))
            }.tooltip("Check for updates")
        ]
            .push(if m.missing_required() { Some(button("Download required").variant(button::Variant::Outline).on_press(Msg::Data(dictionaries::Msg::DownloadRequired))) } else { None })
            .push(if m.rows.iter().any(|r| !r.update.is_empty()) { Some(button("Update all").variant(button::Variant::Outline).on_press(Msg::Data(dictionaries::Msg::UpdateAll))) } else { None })
            .spacing(8),
        row![
            button("Clear cached files").variant(button::Variant::Outline).on_press(Msg::Data(dictionaries::Msg::ClearCached)),
            button("Open data directory").variant(button::Variant::Outline).on_press(Msg::Data(dictionaries::Msg::OpenDir)),
        ]
            .spacing(8)
    ]
        .spacing(8);
    // Only the list scrolls; the status and the actions stay in place.
    column![
        crate::ui::scroll_area::scroll_area(col).height(Fill),
        status(m),
        row![
            text("Data directory:").size(12),
            selection_area(selectable_text::<String, Msg>(vec![span(store::data_dir().display().to_string()).size(12.0)])).on_copy(Msg::Copy),
        ]
        .spacing(4),
        footer,
    ]
        .spacing(8)
        .height(Fill)
        .into()
}

/// The status line as an alert: destructive for a failure.
fn status(m: &Manager) -> Element<'_, Msg> {
    use crate::ui::alert::{Variant, alert};
    if m.status == Status::Idle {
        return iced::widget::space().height(0).into();
    }
    let a = alert(m.status.message());
    if m.status.is_failure() {
        a.icon(lucide::CIRCLE_ALERT.into()).variant(Variant::Destructive).into()
    } else {
        a.icon(lucide::INFO.into()).into()
    }
}
