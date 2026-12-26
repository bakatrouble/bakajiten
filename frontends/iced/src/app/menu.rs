//! Menu bar: File, Tools and Help.

use iced::Element;
use crate::ui::menu::{item, menu};
use crate::ui::app_menu::app_menubar;

use crate::app::Msg;
use crate::app::dialog::Dialog;

pub fn bar<'a>() -> Element<'a, Msg> {
    let bar: Element<'a, Msg> = app_menubar()
        .menu(
            "File",
            menu()
                .item(item("Settings…").on_select(Msg::OpenDialog(Dialog::Settings)))
                .item(item("Quit").shortcut("Ctrl+Q").on_select(Msg::Quit)),
        )
        .menu("Tools", menu().item(item("Kana tables…").on_select(Msg::OpenDialog(Dialog::Kana))))
        .menu("Help", menu().item(item("Check for updates…").on_select(Msg::Update(crate::features::update::Msg::Check { manual: true }))).item(item("About bakajiten").on_select(Msg::OpenDialog(Dialog::About))))
        .into();
    // Only a bottom border.
    iced::widget::column![bar, crate::ui::separator::separator()].into()
}
