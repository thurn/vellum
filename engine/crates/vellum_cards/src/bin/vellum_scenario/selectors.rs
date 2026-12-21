//! Card and scenario selectors for scoped oracle dumps.

use std::collections::BTreeSet;
use std::ops::Bound::{Included, Unbounded};

pub(super) struct Cards<'a> {
    exact: BTreeSet<&'a str>,
    fronts: BTreeSet<&'a str>,
}

impl<'a> Cards<'a> {
    pub(super) fn new(cards: impl IntoIterator<Item = &'a String>) -> Self {
        let mut exact = BTreeSet::new();
        let mut fronts = BTreeSet::new();
        for card in cards {
            exact.insert(card.as_str());
            if let Some((front, _)) = card.split_once(" // ") {
                fronts.insert(front);
            }
        }
        Self { exact, fronts }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.exact.is_empty()
    }

    /// `--card` may give the store name for a card the engine knows by its front face.
    pub(super) fn contains(&self, card: &str) -> bool {
        self.exact.contains(card) || self.fronts.contains(card)
    }

    /// `--cards` also accepts a front for a full name. Only an explicitly listed front
    /// matches here, so two full names with different backs cannot select each other.
    pub(super) fn matches(&self, card: &str) -> bool {
        self.contains(card)
            || card
                .split_once(" // ")
                .is_some_and(|(front, _)| self.exact.contains(front))
    }
}

/// Labels for one card are contiguous. If the first label at or after the prefix
/// lacks that prefix, every later label does too.
pub(super) fn has_label(labels: &BTreeSet<String>, card: &str) -> bool {
    let prefix = format!("{card} / ");
    labels
        .range::<str, _>((Included(prefix.as_str()), Unbounded))
        .next()
        .is_some_and(|label| label.starts_with(&prefix))
}
