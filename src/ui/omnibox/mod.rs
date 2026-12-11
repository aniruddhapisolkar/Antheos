// SPDX-License-Identifier: GPL-3.0-only

//! The shared omnibox: a centred panel for the sidebar layout and an in-place address bar for the
//! toolbar, both drawing the same editor and suggestions.

mod address_bar;
mod editor;
mod panel;
mod results;

pub(in crate::ui) use address_bar::{address_bar, editing};
pub(crate) use panel::view;
pub(in crate::ui) use panel::{
    centered_native_glass_scrim, centered_scrim, scrim, surface, surface_with_glass,
};

pub(in crate::ui) fn tab_search_button(theme: &super::theme::Theme) -> antheos_ui::El {
    super::components::controls::icon_button(
        "search-open-tabs",
        "Search open tabs",
        &super::icons::SEARCH,
        super::theme::ICON_BUTTON,
        theme,
    )
    .on_press_tx(crate::app::search_tabs)
}

fn empty_message(scope: crate::omnibox::Scope) -> Option<&'static str> {
    use crate::omnibox::Scope;
    match scope {
        Scope::All => None,
        Scope::Bookmarks => Some("No matching bookmarks"),
        Scope::Tabs => Some("No matching tabs"),
        Scope::Commands => Some("No matching commands"),
    }
}
