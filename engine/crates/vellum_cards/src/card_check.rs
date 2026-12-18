//! One card file's check: everything Vellum asserts about a card's scenarios, for that card
//! alone, so that an edit to one card file reruns only that card's check (the `card-scenarios`
//! family in `ignite/checks/rust.toml`, through `vellum_scenario check`).
//!
//! For the card, the check asserts that:
//!
//! - its hand-written scenarios and the rules library's for it, and the rules library's listed
//!   under the name of something it creates that has no card file, such as a Treasure, pass in
//!   the strict runner under each numbering of the decks' slots, and play out the same under
//!   each and in both layouts;
//! - its generated scenarios ([`crate::derive`]) could all be played, and play out the same in
//!   both layouts;
//! - it has some scenario, and a card with no hand-written or rules-library scenario has
//!   generated ones that the oracles can tell from each of its mutants, but those
//!   [`mutation::ORACLE_BLIND`] lists, each of which still needs its entry;
//! - each of its abilities, granted abilities and casting options, and those of what it
//!   creates that has no card file, is exercised by one of those scenarios (architecture §17.3: "every one of its
//!   abilities is exercised by at least one scenario");
//! - each of its mutants ([`mutation`]) is killed by its scenarios, but those
//!   [`mutation::EQUIVALENT`] lists, each of which is still a survivor.
//!
//! Debug builds check the engine's invariants at every position, and record what the
//! scenarios exercise (`vellum_engine::coverage`): in a build without debug assertions, the
//! check finds every part unexercised.

use std::panic::{AssertUnwindSafe, catch_unwind};

use vellum_engine::card::CardDef;
use vellum_engine::coverage;
use vellum_scenario::{Scenario, Slots};

use crate::{CARDS, derive, library, mutation};

/// The name `vellum_scenario check` runs [`library`] under, which no card has.
pub const LIBRARY: &str = "(rules library)";

/// What the check of the rules library's scenarios that no card's check plays found: those
/// listed under a card with no file that no card file creates, such as a prop complete from
/// the card store. Each passes under each numbering of the decks' slots and in both layouts.
pub fn library() -> Vec<String> {
    let files = CARDS.cards();
    library::by_card()
        .filter(|&(of, _)| {
            !files
                .iter()
                .any(|def| def.name == of || def.tokens.iter().any(|token| token.name == of))
        })
        .flat_map(|(of, scenarios)| {
            scenarios.iter().flat_map(move |scenario| {
                plays_alike_in_every_slot_order(of, scenario)
                    .into_iter()
                    .chain(layout_failure(of, scenario))
            })
        })
        .collect()
}

/// What one card's check found: nothing when it passes.
pub fn check(def: &'static CardDef) -> Vec<String> {
    check_with(def, mutation::EQUIVALENT, mutation::ORACLE_BLIND)
}

/// [`check`] with the given lists of equivalent and oracle-blind mutants in place of
/// [`mutation::EQUIVALENT`] and [`mutation::ORACLE_BLIND`].
pub fn check_with(
    def: &'static CardDef,
    equivalent: &[(&str, &str, &str, &str)],
    oracle_blind: &[(&str, &str, &str)],
) -> Vec<String> {
    let card = def.name;
    let mut failures = Vec::new();
    let written = crate::written_scenarios_for(card);
    let shared: Vec<&'static Scenario> = library::by_card()
        .filter(|&(of, _)| of == card)
        .flat_map(|(_, scenarios)| scenarios)
        .collect();
    // What the card creates may be shared with other cards, whose scenarios this check does not
    // play, so the rules library lists scenarios under the name of a token or emblem, which
    // every card that creates it plays. A token with a card file of its own has its own check.
    let created: Vec<&'static Scenario> = library::by_card()
        .filter(|&(of, _)| {
            def.tokens.iter().any(|token| token.name == of)
                && !CARDS.cards().iter().any(|file| file.name == of)
        })
        .flat_map(|(_, scenarios)| scenarios)
        .collect();
    let generated = if derive::has_custom_body(def) {
        Vec::new()
    } else {
        let made = derive::for_card(def);
        failures.extend(
            made.failures
                .iter()
                .map(|why| format!("{card}: a generated run could not be played: {why}")),
        );
        made.scenarios
    };

    // The engine records what the scenarios exercise while they play in every slot order.
    coverage::start();
    for scenario in written.iter().chain(shared.iter().chain(&created).copied()) {
        failures.extend(plays_alike_in_every_slot_order(card, scenario));
        failures.extend(layout_failure(card, scenario));
    }
    for scenario in &generated {
        failures.extend(layout_failure(card, scenario));
    }
    let hits = coverage::take();
    for (what, address) in parts(def) {
        if !hits.contains(&address) {
            failures.push(format!("{card}: no scenario exercises {what}"));
        }
    }

    failures.extend(generated_failures(
        def,
        written,
        &shared,
        &generated,
        oracle_blind,
    ));

    let report = mutation::check(def, &generated);
    let mut listed: Vec<String> = equivalent
        .iter()
        .filter(|&&(of, ..)| of == card)
        .map(|&(_, node, neighbour, _)| format!("{node}: {neighbour}"))
        .collect();
    for survivor in report.survivors {
        if let Some(i) = listed.iter().position(|l| *l == survivor) {
            listed.swap_remove(i);
        } else {
            failures.push(format!(
                "{card}: a mutant survives every scenario: {survivor}. Add a witness that tells \
                 it from the card (engine/crates/vellum_cards/src/derive/witness.rs), or list it \
                 in `EQUIVALENT` with why the two definitions always do the same."
            ));
        }
    }
    for killed in listed {
        failures.push(format!(
            "{card}: a scenario now kills {killed}, so drop it from `EQUIVALENT`"
        ));
    }
    failures
}

/// The parts of `def` its scenarios must exercise, each described and with its coverage
/// address: its abilities, granted abilities and casting options, and those of what it creates
/// that has no card file. A created card with a file of its own, such as a dungeon, is
/// exercised in its own check.
pub(crate) fn parts(def: &'static CardDef) -> Vec<(String, usize)> {
    let own = |made: &&'static CardDef| !CARDS.cards().iter().any(|file| file.name == made.name);
    std::iter::once(def)
        .chain(def.tokens.iter().copied().filter(own))
        .flat_map(crate::parts_of)
        .collect()
}

/// What a card with no hand-written scenario needs of its generated ones: that it has some
/// scenario, and, with none from the rules library either, that its generated scenarios tell
/// each mutant from the card where the oracles see it, but those `oracle_blind` lists, each
/// still needed.
fn generated_failures(
    def: &'static CardDef,
    written: &[Scenario],
    shared: &[&Scenario],
    generated: &[Scenario],
    oracle_blind: &[(&str, &str, &str)],
) -> Vec<String> {
    let card = def.name;
    let mut failures = Vec::new();
    let mut blind = Vec::new();
    if written.is_empty() {
        if generated.is_empty() {
            if shared.is_empty() {
                failures.push(format!("{card} has no scenario"));
            }
        } else {
            let report = mutation::generated(def, generated);
            if shared.is_empty() {
                failures.extend(
                    report
                        .survivors
                        .iter()
                        .map(|survivor| format!("{card}: generated scenarios miss {survivor}")),
                );
            }
            blind = report.blind;
        }
    }
    for &(of, mutant, _) in oracle_blind {
        if of == card && !blind.iter().any(|m| m == mutant) {
            failures.push(format!(
                "{card}: {mutant} is no longer oracle-blind, so drop it from `ORACLE_BLIND`"
            ));
        }
    }
    failures
}

/// Why `scenario` of `card` plays otherwise in the two layouts, if it does, even if an engine
/// invariant panics.
pub fn layout_failure(card: &str, scenario: &Scenario) -> Option<String> {
    match catch_unwind(AssertUnwindSafe(|| {
        vellum_scenario::plays_alike_in_both_layouts(&CARDS, scenario)
    })) {
        Ok(Ok(())) => None,
        Ok(Err(error)) => Some(format!("{card} (both layouts): {error}")),
        Err(_) => Some(format!("{card} (both layouts): {} panicked", scenario.name)),
    }
}

/// Why `scenario` of `card` fails in the strict runner under some slot order, or plays out
/// otherwise under one than under the dealt slots, if it does.
pub fn plays_alike_in_every_slot_order(card: &str, scenario: &Scenario) -> Option<String> {
    let mut dealt = None;
    for slots in Slots::ALL {
        // An invariant violation panics; report it with the rest.
        let run = catch_unwind(AssertUnwindSafe(|| {
            vellum_scenario::trace_with(&CARDS, scenario, slots)
        }));
        let positions = match run {
            Ok(Ok(positions)) => format!("{positions:?}"),
            Ok(Err(e)) => return Some(format!("{card} ({slots:?} slots): {e}")),
            Err(_) => {
                let name = scenario.name;
                return Some(format!("{card} ({slots:?} slots): {name} panicked"));
            }
        };
        match &dealt {
            None => dealt = Some(positions),
            Some(d) if *d != positions => {
                return Some(format!(
                    "{card} ({slots:?} slots): {} plays out otherwise than with the dealt slots",
                    scenario.name
                ));
            }
            Some(_) => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::check_with;
    use crate::CARDS;
    use crate::mutation::EQUIVALENT;

    /// A card whose scenarios leave a mutant alive fails its own check, and passes once the
    /// mutant is listed as equivalent; a listed mutant that a scenario kills fails it too.
    #[test]
    fn a_surviving_mutant_fails_its_cards_check() {
        let &(card, node, neighbour, _) = EQUIVALENT.first().expect("an equivalent mutant");
        let def = CARDS.get(card).expect("the card has a file");
        let theirs: Vec<_> = EQUIVALENT.iter().copied().filter(|e| e.0 == card).collect();
        assert_eq!(check_with(def, &theirs, &[]), Vec::<String>::new());
        let others: Vec<_> = theirs.iter().copied().skip(1).collect();
        let failures = check_with(def, &others, &[]);
        assert_eq!(failures.len(), 1, "{failures:?}");
        assert!(
            failures[0].contains(&format!("survives every scenario: {node}: {neighbour}")),
            "{failures:?}"
        );
        let killed = [(card, "ability 0", "no such neighbour", "")];
        let failures = check_with(def, &[theirs.as_slice(), &killed].concat(), &[]);
        assert_eq!(failures.len(), 1, "{failures:?}");
        assert!(failures[0].contains("drop it from `EQUIVALENT`"));
    }
}
