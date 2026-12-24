//! The interface tests that a prefix, some groups or the default corpus select.

use std::collections::BTreeSet;

use app_client::settings::FontScale;

use super::options::Usage;
use crate::full_pack::group;
use crate::locale::Locale;
use crate::pages::Windows;
use crate::runner::{self, Test};

/// The interface tests requested by the prefix, full-pack flag or default corpus.
pub(super) fn selected_tests(
    prefix: &str,
    windows: Windows,
    all: bool,
    locale: Locale,
    font_scale: FontScale,
) -> Result<Vec<Test>, Usage> {
    chosen_tests(prefix, None, windows, all, locale, font_scale)
}

/// [`selected_tests`], or only those of the recordings in `groups` when it is given.
pub(super) fn chosen_tests(
    prefix: &str,
    groups: Option<&BTreeSet<String>>,
    windows: Windows,
    all: bool,
    locale: Locale,
    font_scale: FontScale,
) -> Result<Vec<Test>, Usage> {
    let among: Option<BTreeSet<String>> = match groups {
        Some(groups) => Some(
            crate::scene::names("")
                .map_err(Usage)?
                .into_iter()
                .map(|(recording, _)| recording)
                .filter(|recording| groups.contains(group(recording)))
                .collect(),
        ),
        None => None,
    };
    let mut tests = runner::tests_with_options(prefix, among.as_ref(), windows, locale, font_scale)
        .map_err(Usage)?;
    if prefix.is_empty() && !all && !matches!(windows, Windows::Profile(_)) {
        let corpus = crate::corpus::read_groups(groups).map_err(Usage)?;
        tests.retain(|test| {
            corpus.contains(&test.recording)
                || (locale == Locale::English && crate::recordings::standalone(&test.recording))
        });
    }
    if tests.is_empty() && groups.is_none() {
        return Err(super::test::nothing_matches(prefix)?);
    }
    Ok(tests)
}
