// SPDX-License-Identifier: GPL-3.0-only

use antheos_ui::color::hex;
use antheos_ui::{El, Icon, el, icon};

use super::theme::BRAND_MARK_SIZE;

const MONOGRAM: Icon = Icon {
    name: "antheos-mark",
    view: 464.0,
    body: r#"<g transform="translate(-24 -24)"><path d="M145 352 239 155a19 19 0 0 1 34 0l94 197M190 282h132" fill="none" stroke="currentColor" stroke-width="27" stroke-linecap="round" stroke-linejoin="round"/></g>"#,
};

pub(super) fn mark() -> El {
    let tile_size = BRAND_MARK_SIZE * 464.0 / 512.0;
    el().size(BRAND_MARK_SIZE, BRAND_MARK_SIZE)
        .center()
        .a11y_hidden()
        .child(
            icon(&MONOGRAM, tile_size)
                .fill(hex("#252525").expect("valid brand tile color"))
                .color(hex("#f3f3f3").expect("valid brand stroke color"))
                .radius(BRAND_MARK_SIZE * 108.0 / 512.0),
        )
}
