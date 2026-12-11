// SPDX-License-Identifier: GPL-3.0-only

//! Antheos branding, build versions, the Passport and open source acknowledgements.

use std::sync::{Arc, OnceLock};

use antheos_ui::tok::{space, type_};
use antheos_ui::{El, Image, ImageCache, Link, LinkPaint, Span, col, el, rich, row, text};

use crate::app::AppState;
use crate::ui::internal::PageContext;
use crate::ui::theme::{self, Theme};

use super::versions;

const LADYBIRD_URL: &str = "https://ladybird.org";
const LOGO_SIZE: f32 = 48.0;
const BUILD_BADGE_HEIGHT: f32 = 16.0;
const BUILD_BADGE_RIGHT_OVERHANG: f32 = 8.0;
const BUILD_BADGE_BOTTOM_OVERHANG: f32 = 8.0;

pub(super) fn sections(cx: &mut PageContext) -> Vec<El> {
    vec![
        identity(cx.theme),
        crate::ui::updates::section(cx),
        crate::ui::passport::section(cx),
        acknowledgements(cx.theme),
    ]
}

fn identity(theme: &Theme) -> El {
    let channel = BuildChannel::current();
    let brand = row()
        .key("about-brand")
        .w_full()
        .gap(space::S3)
        .center_y()
        .child(brand_mark(channel, theme))
        .child(
            col().grow(1.0).min_w(0.0).child(
                text("Antheos")
                    .font(theme::PAGE_TITLE)
                    .color(theme.text)
                    .wrap()
                    .role("heading"),
            ),
        );
    let version = text(versions::summary())
        .key("about-version")
        .font(type_::BODY)
        .color(theme.text_muted)
        .wrap();

    super::settings_rows(theme, [brand, version])
}

fn brand_mark(channel: BuildChannel, theme: &Theme) -> El {
    let label = channel.badge_label();
    let description = label.map_or_else(
        || "Antheos logo".to_owned(),
        |label| format!("Antheos {label} build logo"),
    );
    let mut mark = el()
        .key("about-logo")
        .size(LOGO_SIZE, LOGO_SIZE)
        .center()
        .pixels(antheos_logo())
        .role("img")
        .label(description);
    if let (Some(label), Some((fill, text_color))) = (label, channel.badge_colors(theme)) {
        mark = mark.child(
            row()
                .key("about-build-badge")
                .pin(
                    None,
                    None,
                    Some(-BUILD_BADGE_RIGHT_OVERHANG),
                    Some(-BUILD_BADGE_BOTTOM_OVERHANG),
                )
                .h(BUILD_BADGE_HEIGHT)
                .px(space::S1)
                .center_y()
                .justify_center()
                .radius(theme::PAGE_GROUP_RADIUS)
                .continuous_corners()
                .fill(fill)
                .border(1.0, theme.build_badge_edge)
                .a11y_hidden()
                .child(
                    text(label)
                        .font(antheos_ui::TextStyle::new(9.0, 700.0).lh(11.0))
                        .color(text_color)
                        .single_line(),
                ),
        );
    }
    mark
}

fn acknowledgements(theme: &Theme) -> El {
    let copy = "Antheos is made possible by the Ladybird open source project and other open source software.";
    let start = copy.find("Ladybird").expect("credit contains Ladybird");
    let end = start + "Ladybird".len();
    let credit = rich(
        copy,
        vec![
            Span::new(start, end)
                .color(theme.accent)
                .underline(theme.accent.alpha(0.45)),
        ],
    )
    .font(type_::BODY)
    .color(theme.text_muted)
    .link(
        Link::new(start..end, LADYBIRD_URL)
            .help("Open Ladybird in your default browser")
            .hover(LinkPaint::new().color(theme.accent).underline(theme.accent)),
    )
    .on_link(|_: &mut AppState, url, tx| {
        let _ = tx.open_url(url);
    });

    super::settings_rows(theme, [credit])
}

fn antheos_logo() -> &'static antheos_ui::Pixels {
    static LOGO: OnceLock<Image> = OnceLock::new();
    LOGO.get_or_init(|| {
        let cache = ImageCache::new(Arc::new(crate::engine::wake_all_windows));
        cache.load_scaled(
            &include_bytes!("../../../../assets/brand-kit/logo/logo-color.svg")[..],
            LOGO_SIZE,
            3.0,
        )
    })
    .pixels()
}

#[derive(Clone, Copy)]
enum BuildChannel {
    Stable,
    Alpha,
    Dev,
    Canary,
}

impl BuildChannel {
    fn current() -> Self {
        #[cfg(target_os = "macos")]
        if let Some(channel) = crate::platform::macos::dock_tag::channel().and_then(Self::from_name)
        {
            return channel;
        }

        Self::from_name(env!("ANTHEOS_CHANNEL")).unwrap_or(Self::Stable)
    }

    fn from_name(channel: &str) -> Option<Self> {
        match channel {
            "stable" => Some(Self::Stable),
            "alpha" => Some(Self::Alpha),
            "dev" => Some(Self::Dev),
            "canary" => Some(Self::Canary),
            _ => None,
        }
    }

    fn badge_label(self) -> Option<&'static str> {
        match self {
            Self::Alpha => Some("ALPHA"),
            Self::Dev => Some("DEV"),
            Self::Stable | Self::Canary => None,
        }
    }

    fn badge_colors(self, theme: &Theme) -> Option<(antheos_ui::Color, antheos_ui::Color)> {
        match self {
            Self::Alpha => Some((theme.build_badge_alpha_fill, theme.build_badge_alpha_text)),
            Self::Dev => Some((theme.build_badge_dev_fill, theme.build_badge_dev_text)),
            Self::Stable | Self::Canary => None,
        }
    }
}

/// What About shows is version, updates and acknowledgements, found by its page name.
pub(super) const ENTRIES: &[&super::entry::Entry] = &[];
