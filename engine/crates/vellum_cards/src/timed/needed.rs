//! The load-bearing cards of a test that agrees: those it can't do without. This tells a test of
//! how cards interact from one where all but one card are scenery.

use std::collections::BTreeSet;
use std::sync::OnceLock;

use vellum_card::{Supertypes, Types};
use vellum_engine::CardTable;

use super::setup::named;
use super::{Outcome, Record, Report, payments};
use crate::scenario_names::{hand_written, scenario_strings};

/// Fills in the report of `record`, which agrees, with its load-bearing cards and whether they
/// hold a new pair.
pub(super) fn report(cards: &'static CardTable, record: &Record, report: &mut Report) {
    let in_setup: BTreeSet<&'static str> = (record.setup.iter())
        .filter_map(|entry| named(cards, record, &entry.card))
        .map(|card| card.name)
        .filter(|name| has_rules_text(cards, name))
        .collect();
    report.load_bearing = in_setup
        .into_iter()
        .filter(|&name| {
            let mut without = record.clone();
            without
                .setup
                .retain(|entry| named(cards, record, &entry.card).is_none_or(|c| c.name != name));
            needed(&payments::play(cards, &without))
        })
        .collect();
    report.new_pair = holds_new_pair(&report.load_bearing);
}

/// A line that only says what mana a land taps for. On a land with basic land types that is
/// reminder text for the types' intrinsic abilities (CR 305.6: "The basic land types are Plains,
/// Island, Swamp, Mountain, and Forest. ... an object with the land card type and a basic land type
/// has the intrinsic ability "{T}: Add [mana symbol]," even if the text box doesn't actually
/// contain that text").
fn only_mana(line: &str) -> bool {
    let added = line
        .strip_prefix("{T}: Add ")
        .and_then(|l| l.strip_suffix('.'));
    added.is_some_and(|mana| {
        mana.split(" or ")
            .all(|symbol| symbol.len() == 3 && symbol.starts_with('{'))
    })
}

/// Basic lands have no rules text of their own, nor does a land that only taps for mana, such
/// as a dual land, nor a creature with no abilities.
fn has_rules_text(cards: &CardTable, name: &str) -> bool {
    cards.get(name).is_some_and(|def| {
        !def.front().supertypes.contains(Supertypes::BASIC)
            && vellum_card_text::render(def).lines().any(|line| {
                let land = def.front().types.contains(Types::LAND);
                !line.trim().is_empty() && !(land && only_mana(line.trim()))
            })
    })
}

/// Whether the run without a card shows the test needs it: a check fails, or a scripted action
/// or check can no longer be done.
fn needed(without: &Report) -> bool {
    match without.outcome {
        Outcome::Agrees => false,
        Outcome::Disagrees | Outcome::UnmatchedAbility | Outcome::Unplayable => true,
        Outcome::Leftover => !without.skipped.is_empty(),
        // The run ended early, so what was left undone says nothing.
        Outcome::Unanswered | Outcome::Panicked => !without.failed.is_empty(),
    }
}

/// Whether some two of `names` are in no hand-written scenario together.
fn holds_new_pair(names: &[&str]) -> bool {
    names.iter().enumerate().any(|(i, &first)| {
        names[i + 1..]
            .iter()
            .any(|&second| !known_pairs().contains(&(first.min(second), first.max(second))))
    })
}

/// Every two cards that some hand-written scenario names, the lesser name first. The card a
/// scenario is listed for counts as named.
fn known_pairs() -> &'static BTreeSet<(&'static str, &'static str)> {
    static PAIRS: OnceLock<BTreeSet<(&'static str, &'static str)>> = OnceLock::new();
    PAIRS.get_or_init(|| {
        let mut pairs = BTreeSet::new();
        for (listed, scenarios) in hand_written() {
            for scenario in scenarios {
                let strings = scenario_strings(scenario);
                let names: BTreeSet<&'static str> = (strings.iter().map(String::as_str))
                    .chain([listed])
                    .filter_map(|name| crate::CARDS.get(name))
                    .map(|def| def.name)
                    .collect();
                for &first in &names {
                    pairs.extend(names.range(first..).skip(1).map(|&second| (first, second)));
                }
            }
        }
        pairs
    })
}
