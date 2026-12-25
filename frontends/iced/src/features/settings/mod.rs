use crate::app::Msg as App;
use crate::ui::button::{Button, Variant};
use crate::ui::separator::separator;
use shadcn_iced_core::{font, style};
use appcore::settings::Settings;
use iced::widget::{column, container, row, text};
use shadcn_iced_core::icon::lucide;
use iced::{Element, Task};

pub mod fonts;
pub mod general;
pub mod dictionaries;
pub mod apply;
pub mod required;


/// Largest the dialog grows to (logical px); smaller windows shrink it.
pub const MAX_WIDTH: f32 = 640.0;
pub const MAX_HEIGHT: f32 = 520.0;
/// Window height the dialog's frame, title and footer take beyond its content.
const CHROME: f32 = 160.0;

/// Edits land in the draft and are applied (and saved) right away, except
/// the scale, which waits for the slider's release.
#[derive(Clone, Debug)]
pub enum Msg {
    Theme(appcore::settings::Theme),
    Reading(appcore::settings::Reading),
    Scale(u32),
    ScaleRelease,
    CheckUpdates(bool),
    FontPick(String),
    LatinPick(String),
    FontQuery(usize, String),
    Page(SettingsPage),
    Fonts(fonts::Msg),
}

pub fn msg(m: Msg) -> App {
    App::Settings(m)
}

/// The dialog's own state.
#[derive(Default)]
pub struct Ui {
    pub draft: Settings,
    pub page: SettingsPage,
    pub fonts: fonts::Fonts,
}

impl Ui {
    /// Start a fresh draft from the applied settings.
    pub fn open(&mut self, applied: &Settings) {
        self.draft = applied.clone();
        self.page = SettingsPage::General;
        self.fonts.refresh();
    }

    /// Edits the draft; the app applies it (see `apply`).
    pub fn update(&mut self, m: Msg) -> Task<Msg> {
        match m {
            Msg::Theme(t) => self.draft.theme = t,
            Msg::Reading(r) => self.draft.reading = r,
            Msg::Scale(v) => self.draft.scale = v,
            Msg::CheckUpdates(on) => self.draft.check_updates = on,
            Msg::FontPick(v) => {
                self.draft.font = v;
                self.fonts.query = Default::default();
            }
            Msg::LatinPick(v) => {
                self.draft.latin_font = v;
                self.fonts.query = Default::default();
            }
            Msg::FontQuery(i, q) => self.fonts.query[i.min(1)] = q,
            Msg::Page(p) => self.page = p,
            Msg::Fonts(fonts::Msg::Remove(id)) => {
                if self.draft.font == id {
                    self.draft.font.clear();
                }
                return self.fonts.update(fonts::Msg::Remove(id)).map(Msg::Fonts);
            }
            Msg::Fonts(m) => return self.fonts.update(m).map(Msg::Fonts),
            Msg::ScaleRelease => {}
        }
        Task::none()
    }
}

impl SettingsPage {
    const ALL: [SettingsPage; 3] = [SettingsPage::General, SettingsPage::Fonts, SettingsPage::Dictionaries];

    fn title(self) -> &'static str {
        match self {
            SettingsPage::General => "General",
            SettingsPage::Fonts => "Fonts",
            SettingsPage::Dictionaries => "Dictionaries",
        }
    }

    fn icon(self) -> shadcn_iced_core::icon::Icon {
        match self {
            SettingsPage::General => lucide::SETTINGS,
            SettingsPage::Fonts => lucide::TYPE,
            SettingsPage::Dictionaries => lucide::DATABASE,
        }
    }
}

/// Nav and section side by side (the settings example of shadcn-iced): a
/// ghost button per page, the open one secondary; the section has its title
/// and description over a separator, then the page.
pub fn settings<'a>(ui: &'a Ui, manager: &'a dictionaries::Manager, window_height: f32) -> Element<'a, App> {
    let (draft, page, fonts) = (&ui.draft, ui.page, &ui.fonts);
    let nav = SettingsPage::ALL.into_iter().fold(column![].spacing(4).width(150), |nav, p| {
        nav.push(
            Button::new(
                row![p.icon().sized(16), text(p.title()).size(style::text::SM).font(font::medium())].spacing(8).align_y(iced::Center).width(iced::Fill),
            )
            .variant(if p == page { Variant::Secondary } else { Variant::Ghost })
            .width(iced::Fill)
            .on_press(msg(Msg::Page(p))),
        )
    });
    let body = match page {
        SettingsPage::General => general::page(draft),
        SettingsPage::Fonts => fonts::page(draft, fonts),
        SettingsPage::Dictionaries => dictionaries::page::page(manager),
    };
    let section = column![
        text(page.title()).size(style::text::LG).font(font::medium()),
        separator(),
        container(body).height(iced::Fill),
    ]
    .spacing(16)
    .width(iced::Fill)
    .height(iced::Fill);
    // A fixed height (a max would be filled by the dialog), clamped to the window.
    let height = if window_height > 0.0 { (window_height - CHROME).clamp(200.0, MAX_HEIGHT) } else { MAX_HEIGHT };
    container(row![nav, section].spacing(32)).height(iced::Length::Fixed(height)).into()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SettingsPage {
    #[default]
    General,
    Fonts,
    Dictionaries,
}
