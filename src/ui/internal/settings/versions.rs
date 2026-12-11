// SPDX-License-Identifier: GPL-3.0-only

//! The Antheos version and the engine revision it was built from, which
//! `build.rs` records.

const ANTHEOS_VERSION: &str = env!("ANTHEOS_BUILD_VERSION");
const ANTHEOS_COMMIT: &str = env!("ANTHEOS_COMMIT");
const LADYBIRD_COMMIT: &str = env!("ANTHEOS_LADYBIRD_COMMIT");
const LADYBIRD_DATE: &str = env!("ANTHEOS_LADYBIRD_DATE");

/// One line naming each version, such as
/// `Antheos 0.1.0 (7c51eb7860) · Ladybird fb59d9637b (2026-11-23) `.
pub(super) fn summary() -> String {
    let mut parts = vec![with_detail(
        format!("Antheos {ANTHEOS_VERSION}"),
        short(ANTHEOS_COMMIT),
    )];
    if let Some(commit) = short(LADYBIRD_COMMIT) {
        let date = Some(LADYBIRD_DATE).filter(|date| !date.is_empty());
        parts.push(with_detail(format!("Ladybird {commit}"), date));
    }
    parts.join(" · ")
}

fn with_detail(label: String, detail: Option<&str>) -> String {
    match detail {
        Some(detail) => format!("{label} ({detail})"),
        None => label,
    }
}

/// The abbreviated form of a full commit hash, or `None` when it's unknown.
fn short(commit: &str) -> Option<&str> {
    commit
        .get(..10)
        .or(Some(commit))
        .filter(|commit| !commit.is_empty())
}

#[cfg(test)]
mod tests {
    use super::short;

    #[test]
    fn shortens_commits() {
        assert_eq!(short("fb59d9637ba02998db1c"), Some("fb59d9637b"));
        assert_eq!(short("abc"), Some("abc"));
        assert_eq!(short(""), None);
    }
}
