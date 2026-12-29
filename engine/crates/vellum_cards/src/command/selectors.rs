//! Card and scenario selectors for scoped oracle dumps.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound::{Included, Unbounded};
use std::process::ExitCode;

use vellum_scenario::Scenario;

use super::{Dump, REPORTED, crew, report, usage, witnesses_of, write_wanted};
use crate::{derive, generate};

fn number<T: std::str::FromStr>(args: &mut Vec<String>, flag: &str, default: T) -> Option<T> {
    let Some(i) = args.iter().position(|a| a == flag) else {
        return Some(default);
    };
    let value = args.get(i + 1)?.parse().ok()?;
    args.drain(i..i + 2);
    Some(value)
}

/// The counts and common starting seed for scenarios filed under "Generated".
pub(super) struct Random {
    generated: usize,
    pairs: usize,
    windows: usize,
    seed: u64,
}

impl Random {
    pub(super) fn take(args: &mut Vec<String>) -> Option<Self> {
        Some(Self {
            generated: number(args, "--generated", 0)?,
            pairs: number(args, "--pairs", 0)?,
            windows: number(args, "--windows", 0)?,
            seed: number(args, "--seed", 1)?,
        })
    }

    pub(super) fn scenarios(&self, wanted: bool) -> Vec<Scenario> {
        let mut scenarios = Vec::new();
        if wanted && self.generated > 0 {
            scenarios = generate::scenarios(self.generated, self.seed);
        }
        if wanted && self.pairs > 0 {
            scenarios.extend(crate::pairs::scenarios(self.pairs, self.seed));
        }
        if wanted && self.windows > 0 {
            scenarios.extend(crate::windows::scenarios(self.windows, self.seed));
        }
        scenarios
    }
}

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

/// All card names in the union of the dump's sources that match `dump`'s card filters,
/// sorted in exact name order.
pub(super) fn all_card_names(dump: &Dump<'_>) -> Vec<&'static str> {
    let table = &crate::CARDS;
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
        .chain(crate::scenarios().iter().map(|&(card, _)| card))
        .chain(crate::library::by_card().map(|(card, _)| card))
        .chain([crate::generate::CARD])
        .filter(|card| dump.wants_card(card))
        .collect();
    names.into_iter().collect()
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
        let names = all_card_names(dump);
        let more = names.len() > offset.saturating_add(size);
        let cards = names.into_iter().skip(offset).take(size).collect();
        Ok(Some(Self { cards, more }))
    }
}

/// Stream consecutive pages starting at `offset`, each with `size` cards and its own
/// `# <rows> <true|false>` trailer, reusing one card enumeration and scenario index.
pub(super) struct PageStream {
    pub offset: usize,
    pub size: usize,
}

impl PageStream {
    pub(super) fn take(args: &mut Vec<String>) -> Result<Option<Self>, ExitCode> {
        let Some(i) = args.iter().position(|a| a == "--pages") else {
            return Ok(None);
        };
        let offset = args.get(i + 1).and_then(|a| a.parse::<usize>().ok());
        let size = args.get(i + 2).and_then(|a| a.parse::<usize>().ok());
        let (Some(offset), Some(size @ 1..)) = (offset, size) else {
            return Err(usage());
        };
        args.drain(i..i + 3);
        Ok(Some(Self { offset, size }))
    }
}

/// Streams consecutive card pages from one process, enumerating card names and indexing
/// definitions and static scenarios once across all pages.
pub(super) fn write_pages(
    dump: &Dump<'_>,
    stream: &PageStream,
    out: &mut impl std::io::Write,
) -> std::io::Result<()> {
    let names = all_card_names(dump);
    if stream.offset >= names.len() {
        writeln!(out, "# 0 false")?;
        return out.flush();
    }
    let mut static_scenarios: BTreeMap<&'static str, Vec<&'static [Scenario]>> = BTreeMap::new();
    for &(card, scenarios) in crate::scenarios() {
        static_scenarios.entry(card).or_default().push(scenarios);
    }
    for (card, of_entry) in crate::library::by_card() {
        static_scenarios.entry(card).or_default().push(of_entry);
    }
    let mut card_defs: BTreeMap<&'static str, Vec<&'static vellum_card::CardDef>> = BTreeMap::new();
    for &def in crate::CARDS.cards() {
        if dump.named.is_empty() || dump.named.contains(def.name) {
            card_defs.entry(def.name).or_default().push(def);
        }
    }
    let mut store_defs: BTreeMap<&'static str, Vec<&'static vellum_card::CardDef>> =
        BTreeMap::new();
    for &def in crate::CARDS.from_store() {
        if dump.named.contains(def.name) {
            store_defs.entry(def.name).or_default().push(def);
        }
    }
    let mut offset = stream.offset;
    loop {
        let end = offset.saturating_add(stream.size).min(names.len());
        let more = end < names.len();
        let page_names = &names[offset..end];
        let mut defs = Vec::new();
        let mut page_store = Vec::new();
        let mut has_generated = false;
        for &card in page_names {
            if card == generate::CARD {
                has_generated = true;
            }
            if let Some(found) = card_defs.get(card) {
                defs.extend_from_slice(found);
            }
            if let Some(found) = store_defs.get(card) {
                page_store.extend_from_slice(found);
            }
        }
        let random = dump.random.scenarios(has_generated);
        let mut derived: Vec<(&'static vellum_card::CardDef, &[Scenario])> = Vec::new();
        for part in defs.chunks(REPORTED) {
            derived.extend(crew().map(part, |&def| (def, derive::of_card(def))));
            report("generated scenarios for", derived.len(), defs.len());
        }
        derived.retain(|(_, scenarios)| !scenarios.is_empty());
        for def in page_store {
            derived.push((def, derive::for_card(def).scenarios.leak()));
        }
        let witnesses = witnesses_of(&derived);
        let mut wanted: Vec<(&str, &Scenario)> = Vec::new();
        for &card in page_names {
            if let Some(groups) = static_scenarios.get(card) {
                for &scenarios in groups {
                    wanted.extend(scenarios.iter().map(|s| (card, s)));
                }
            }
        }
        for (card, scenarios) in &witnesses {
            wanted.extend(scenarios.iter().map(|s| (*card, s)));
        }
        if has_generated {
            wanted.extend(random.iter().map(|s| (generate::CARD, s)));
        }
        wanted.retain(|(card, s)| dump.wants(card, s.name));
        wanted.sort_by(|a, b| (a.0, a.1.name).cmp(&(b.0, b.1.name)));
        let rows = wanted.len();
        write_wanted(&wanted, dump.checkpoints, |line| {
            out.write_all(line.as_bytes())?;
            out.write_all(b"\n")
        })?;
        writeln!(out, "# {rows} {more}")?;
        out.flush()?;
        if !more {
            return Ok(());
        }
        offset = end;
    }
}
