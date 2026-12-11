// SPDX-License-Identifier: GPL-3.0-only

//! A quiet home for new tabs. Search and navigation share the ordinary address editor.

use antheos_ui::tok::space;
use antheos_ui::{El, col, text};
use antheos_ui_kit::Button;

use crate::app::{APP_NAME, AppState};
use crate::omnibox::Mode;
use crate::ui::{icons, theme};

use super::PageContext;

pub(super) fn view(cx: &PageContext<'_>) -> El {
    col()
        .key("new-tab-page")
        .w_full()
        .h_full()
        .center()
        .gap(space::S3)
        .child(
            text(APP_NAME)
                .font(theme::PAGE_TITLE)
                .color(cx.theme.text)
                .role("heading"),
        )
        .child(
            Button::new("Search or enter an address")
                .icon(&icons::SEARCH)
                .on_press(|state: &mut AppState| state.open_omnibox(Mode::Current))
                .build(&cx.kit)
                .key("new-tab-search"),
        )
}
