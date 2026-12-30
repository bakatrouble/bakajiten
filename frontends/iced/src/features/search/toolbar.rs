//! Toolbar: affix and handwriting toggles, search field, mode, scope.

use iced::widget::row;
use iced::{Element, Fill};
use crate::ui::input::{input, ring};
use crate::ui::select;
use crate::ui::button_group::button_group;
use shadcn_iced_core::primitive::{composition, FocusWithin};
use crate::app::{Msg, State};
use crate::features::search::Msg as S;
use crate::features::search::Scope;
use crate::widgets::icons::AppIcon;
use crate::ui::button::{self, Size, Variant};
use shadcn_iced_core::icon::{lucide};
use crate::widgets::kana_field::KanaField;

pub fn toolbar(state: &State) -> Element<'_, Msg> {
    row![button_group([
        button::icon_button(AppIcon::SearchSuffix)
            .active(state.search.suffix)
            .on_press(Msg::Search(S::Suffix(!state.search.suffix)))
            .size(Size::Lg)
            .tooltip("Suffix match"),
        button::icon_button(AppIcon::SearchPrefix)
            .active(state.search.prefix)
            .on_press(Msg::Search(S::Prefix(!state.search.prefix)))
            .size(Size::Lg)
            .tooltip("Prefix match"),
    ])]
        // Handwriting input is for Japanese search only.
        .extend(state.search.japanese.then(|| {
            button::icon_button(AppIcon::Handwriting)
                .active(state.recognizer.open)
                .on_press(Msg::Recognizer(crate::features::recognizer::Msg::Toggle))
                .size(Size::Lg)
                .tooltip("Handwriting")
                .into()
        }))
        .push(search_field(state))
        .push(button_group([
            button::icon_button(AppIcon::TransJaToEn)
                .active(state.search.japanese)
                .on_press(Msg::Search(S::Mode(true)))
                .size(Size::Lg)
                .tooltip("Japanese search"),
            button::icon_button(AppIcon::TransEnToJa)
                .active(!state.search.japanese)
                .on_press(Msg::Search(S::Mode(false)))
                .size(Size::Lg)
                .tooltip("Meaning search"),
        ]))
        .push(scope_select(state))
        .spacing(8)
        .align_y(iced::Center)
        .into()
}

/// The scope select: a dictionary that is not downloaded is disabled.
fn scope_select(state: &State) -> Element<'_, Msg> {
    let present = |scope: Scope| {
        let file = ["jmdict.bin", "jmnedict.bin", "kokugo.bin"][scope.index()];
        state.manager.rows.iter().find(|r| r.file == file).is_none_or(|r| r.present)
    };
    let mut select = select::select(Some(state.search.scope), |s| Msg::Search(S::Scope(s)))
        .size(select::Size::Default)
        .width(140)
        .disabled_tip("Dictionary is not downloaded");
    for scope in Scope::ALL {
        select = if present(scope) { select.option(scope, scope.to_string()) } else { select.disabled_option(scope, scope.to_string()) };
    }
    select.into()
}

pub const SEARCH_ID: &str = "search";

fn search_field<'a>(state: &'a State) -> Element<'a, Msg> {
    // As tall as the `Size::Lg` buttons beside it (36 px: 20 px line + padding).
    let raw = input("", &state.search.text)
        .padding([8, 11])
        .text_size(16)
        .on_input(|t| Msg::Search(S::Edited(t)))
        .on_submit(Msg::Search(S::Submit))
        .id(SEARCH_ID)
        .width(Fill)
        .into_text_input();
    let keep = state.dialog == crate::app::dialog::Dialog::None;
    let field: Element<'a, Msg> = if state.search.japanese {
        let field = KanaField::new(raw, &state.search.text, |t, c| Msg::Search(S::Kana(t, c)))
            .keep_focus(keep)
            .on_caret(state.search.caret, state.search.selection, |c, s| Msg::Search(S::Selection(c, s)))
            .on_space(Msg::Recognizer(crate::features::recognizer::Msg::Toggle));
        FocusWithin::new(composition(field), |theme, status| ring(theme, status, false)).into()
    } else {
        composition(KanaField::new(raw, &state.search.text, |t, c| Msg::Search(S::Kana(t, c)))
            .plain()
            .keep_focus(keep)
            .on_caret(state.search.caret, state.search.selection, |c, s| Msg::Search(S::Selection(c, s)))).into()
    };
    // Always a stack, so the field keeps its state (focus) when the clear
    // button appears with the first character.
    if state.search.text.is_empty() {
        return iced::widget::stack![field, iced::widget::space()].into();
    }
    let clear = button::icon_button(lucide::X)
        .variant(Variant::Ghost)
        .size(button::Size::IconSm)
        .on_press(Msg::Search(S::Edited(String::new())))
        .tooltip("Clear");
    let clear = iced::widget::container(clear)
        .width(Fill)
        .align_x(iced::alignment::Horizontal::Right)
        .center_y(Fill)
        .padding([0, 4]);
    iced::widget::stack![field, clear].into()
}
