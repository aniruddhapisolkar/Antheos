// SPDX-License-Identifier: GPL-3.0-only

use std::sync::{Arc, OnceLock};

use antheos_ui::{Image, ImageCache, Pixels};

use super::theme;

pub(super) fn mark() -> &'static Pixels {
    static LOGO: OnceLock<Image> = OnceLock::new();
    LOGO.get_or_init(|| {
        let cache = ImageCache::new(Arc::new(crate::engine::wake_all_windows));
        cache.load_scaled(
            &include_bytes!("../../assets/brand-kit/logo/logo-color.svg")[..],
            theme::BRAND_MARK_SIZE,
            3.0,
        )
    })
    .pixels()
}
