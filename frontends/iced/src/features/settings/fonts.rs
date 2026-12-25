//! Settings > Fonts: the downloadable catalog and the installed
//! system families (FontsPage parity). Choices are drafted by the
//! Settings dialog and applied with Apply/OK.

use std::collections::HashSet;

use appcore::fonts::{self, FONTS};
use appcore::settings::Settings;
use iced::widget::{column, row, text};
use iced::{Element, Fill, Task};

use crate::app::Msg as App;
use super::{Msg as S, msg};
use crate::ui::button;
use crate::ui::checkbox::checkbox;
use shadcn_iced_core::icon::lucide;
use crate::ui::combobox::combobox;

#[derive(Clone, Debug)]
pub enum Msg {
    Download(String),
    Progress(String, f32),
    Downloaded(String, Result<(), String>),
    Remove(String),
}

#[derive(Default)]
pub struct Fonts {
    pub busy: HashSet<String>,
    pub progress: std::collections::HashMap<String, f32>,
    pub info: String,
    pub system: Vec<String>,
    pub all: Vec<String>,
    pub query: [String; 2],
}

impl Fonts {
    /// Re-read installed state and the system family list.
    pub fn refresh(&mut self) {
        self.all = crate::platform::fonts::cjk::system_families();
        self.system = crate::platform::fonts::cjk::japanese_families();
        self.query = Default::default();
    }

    pub fn update(&mut self, m: Msg) -> Task<Msg> {
        match m {
            Msg::Download(id) => {
                let Some(spec) = fonts::find(&id).filter(|_| !self.busy.contains(&id)) else {
                    return Task::none();
                };
                self.busy.insert(id.clone());
                self.info = format!("Downloading {}…", spec.label);
                let (tx, rx) = iced::futures::channel::mpsc::unbounded::<Msg>();
                let key = id.clone();
                let done = tx.clone();
                std::thread::spawn(move || {
                    let r = fonts::download(spec, |got, total| {
                        let _ = tx.unbounded_send(Msg::Progress(key.clone(), got as f32 / total.max(1) as f32));
                    });
                    let _ = done.unbounded_send(Msg::Downloaded(key, r));
                });
                Task::stream(rx)
            }
            Msg::Progress(id, f) => {
                self.progress.insert(id, f);
                Task::none()
            }
            Msg::Remove(id) => {
                if let Some(spec) = fonts::find(&id) {
                    let _ = std::fs::remove_file(fonts::path_of(spec));
                }
                Task::none()
            }
            Msg::Downloaded(id, r) => {
                self.busy.remove(&id);
                self.progress.remove(&id);
                self.info = match r {
                    Ok(()) => format!("{id} installed."),
                    Err(e) => format!("Download failed: {e}"),
                };
                Task::none()
            }
        }
    }
}

pub fn catalog() -> &'static [fonts::FontSpec] {
    FONTS
}

/// Letter headers over a sorted family list.
fn grouped<'a>(mut cb: crate::ui::combobox::Combobox<'a, String, App>, first: &str, families: &'a [String]) -> crate::ui::combobox::Combobox<'a, String, App> {
    cb = cb.option(String::new(), first);
    let mut last = None;
    for f in families {
        let c = f.chars().next().map(|c| c.to_uppercase().next().unwrap_or(c));
        if c != last {
            if let Some(c) = c {
                cb = cb.group(c.to_string());
            }
            last = c;
        }
        cb = cb.option(f.clone(), f.as_str());
    }
    cb.preview_fonts(true)
}

/// Settings > Fonts: primary and CJK pickers (filter, letter groups,
/// per-family preview) and the scrolling list of downloadable fonts.
pub fn page<'a>(s: &'a Settings, f: &'a Fonts) -> Element<'a, App> {
    let cjk_family = s.font.strip_prefix(fonts::SYSTEM_PREFIX).map(|x| x.trim().to_string()).unwrap_or_default();
    let primary = grouped(
        combobox(Some(s.latin_font.clone()), |v| msg(S::LatinPick(v)), &f.query[0], |q| msg(S::FontQuery(0, q))),
        "Default",
        &f.all,
    )
    .placeholder("Default")
    .empty("No matching font")
    .width(320.0);
    let system = grouped(
        combobox(Some(cjk_family), |v| msg(S::FontPick(if v.is_empty() { v } else { format!("{}{v}", fonts::SYSTEM_PREFIX) })), &f.query[1], |q| msg(S::FontQuery(1, q))),
        "System default",
        &f.system,
    )
    .placeholder("System default")
    .empty("No matching font")
    .width(320.0);
    let mut list = column![].spacing(10);
    for spec in FONTS {
        let installed = fonts::is_installed(spec);
        let busy = f.busy.contains(spec.id);
        let id = spec.id.to_string();
        let on = s.font == spec.id;
        let used = {
            let c = checkbox(on);
            if installed { c.on_toggle(move |v| msg(S::FontPick(if v { id.clone() } else { String::new() }))) } else { c }
        };
        let action: Element<'a, App> = if installed {
            button::icon_button(lucide::TRASH)
                .variant(button::Variant::Destructive)
                .on_press(msg(S::Fonts(Msg::Remove(spec.id.to_string()))))
                .into()
        } else if busy {
            button::Button::new(crate::ui::spinner::spinner().size(16.0)).size(button::Size::Icon).variant(button::Variant::Secondary).into()
        } else {
            button::icon_button(lucide::DOWNLOAD)
                .variant(button::Variant::Secondary)
                .on_press(msg(S::Fonts(Msg::Download(spec.id.to_string()))))
                .into()
        };
        let mut item = column![row![
            used,
            column![
                text(spec.label).size(14),
                text(format!("{} · {} · {:.1} MB", spec.note, spec.license, spec.size as f64 / 1_048_580.0)).size(11),
            ]
            .width(Fill),
            action,
        ]
        .spacing(10)
        .align_y(iced::Center)]
        .spacing(4);
        if busy {
            item = item.push(crate::ui::progress::progress(100.0 * f.progress.get(spec.id).copied().unwrap_or(0.0)));
        }
        list = list.push(item);
    }
    column![
        text("Primary font").size(13),
        primary,
        text("CJK font").size(13),
        system,
        text("Download CJK fonts").size(13),
        crate::ui::scroll_area::scroll_area(list).height(Fill),
    ]
    .spacing(8)
    .into()
}
