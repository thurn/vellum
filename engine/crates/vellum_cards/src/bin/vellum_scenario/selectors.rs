//! Card and scenario selectors for scoped oracle dumps.

use std::collections::BTreeSet;
use std::ops::Bound::{Included, Unbounded};
use std::process::ExitCode;

use super::{Dump, usage};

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

/// Parses an optional `flag FILE` pair from `args` and reads its non-empty lines.
pub(super) fn take_lines_flag<T: FromIterator<String>>(
    args: &mut Vec<String>,
    flag: &str,
) -> Result<Option<T>, ExitCode> {
    let Some(i) = args.iter().position(|a| a == flag) else {
        return Ok(None);
    };
    let Some(file) = args.get(i + 1) else {
        return Err(usage());
    };
    let text = std::fs::read_to_string(file).map_err(|e| {
        eprintln!("vellum_scenario: {file}: {e}");
        ExitCode::FAILURE
    })?;
    let lines = text
        .lines()
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect();
    args.drain(i..i + 2);
    Ok(Some(lines))
}

/// Page over the union of the dump's sources, including cards with no witnesses.
/// Use exact names so a front and a full name cannot select each other across pages.
pub(super) struct Page {
    pub cards: BTreeSet<&'static str>,
    pub more: bool,
}

impl Page {
    pub(super) fn take(args: &mut Vec<String>, dump: &Dump<'_>) -> Result<Option<Self>, ExitCode> {
        let Some(i) = args.iter().position(|a| a == "--page") else {
            return Ok(None);
        };
        let offset = args.get(i + 1).and_then(|a| a.parse::<usize>().ok());
        let size = args.get(i + 2).and_then(|a| a.parse::<usize>().ok());
        let (Some(offset), Some(size @ 1..)) = (offset, size) else {
            return Err(usage());
        };
        args.drain(i..i + 3);
        let table = &vellum_cards::CARDS;
        let names: BTreeSet<_> = table
            .cards()
            .iter()
            .chain(
                table
                    .from_store()
                    .iter()
                    .filter(|def| dump.named.contains(def.name)),
            )
            .map(|def| def.name)
            .chain(vellum_cards::scenarios().iter().map(|&(card, _)| card))
            .chain(vellum_cards::library::by_card().map(|(card, _)| card))
            .chain([vellum_cards::generate::CARD])
            .filter(|card| dump.wants_card(card))
            .collect();
        let more = names.len() > offset.saturating_add(size);
        let cards = names.into_iter().skip(offset).take(size).collect();
        Ok(Some(Self { cards, more }))
    }
}
