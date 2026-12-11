// SPDX-License-Identifier: GPL-3.0-only

//! Search and navigation share the ordinary address editor.

use antheos_ui::tok::space;
use antheos_ui::{El, col, text};
use antheos_ui_kit::{Button, ControlSize};

use crate::app::{self, APP_NAME};
use crate::ui::{brand, icons, theme};

pub(crate) fn view(theme: &theme::Theme) -> El {
    col()
        .key("new-tab-page")
        .w_full()
        .h_full()
        .px(space::S3)
        .center()
        .gap(space::S3)
        .child(brand::mark())
        .child(
            text(APP_NAME)
                .font(theme::NEW_TAB_TITLE)
                .color(theme.text)
                .role("heading"),
        )
        .child(
            Button::new("Search or enter an address")
                .icon(&icons::SEARCH)
                .control_size(ControlSize::Large)
                .on_press_tx(app::open_from_launcher)
                .build(&theme.kit(theme.settings_surface))
                .key("new-tab-search")
                .w_full()
                .max_w(theme::NEW_TAB_SEARCH_WIDTH),
        )
}
