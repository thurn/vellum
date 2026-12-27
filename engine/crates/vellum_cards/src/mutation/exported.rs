//! Which of a card's scenarios are exported to the oracles, which play each one in both `XMage`
//! and Forge (architecture §17.2).
//!
//! Every hand-written scenario is exported. Of the generated ones, only the witnesses are: those
//! that tell the card from a mutant the other exported scenarios do not, or exercise an ability
//! or casting option they do not. A generated scenario that adds neither tells an oracle little
//! about the card's definition, and the oracle families play two engines for each one exported.
//! The `oracle-generated` family still plays random scenarios, which is where disagreements
//! across the whole engine turn up.

use std::collections::BTreeSet;

use vellum_engine::card::CardDef;
use vellum_engine::coverage;
use vellum_scenario::Scenario;

use super::{
    ORACLE_BLIND, ScenarioResult, Seen, cards_with_mutant, differs, mutants, oracle_result,
};
use crate::{CARDS, card_check, derive, library};

/// The names of `def`'s scenarios that are exported to the oracles: every hand-written one, of
/// its file and of the rules library's entries listed under its name, and its witnesses among
/// its generated scenarios ([`witnesses_among`]).
pub fn witnesses(def: &'static CardDef) -> Vec<&'static str> {
    // A card with a custom body has no scenarios in `derive::of_card`, but its own export
    // still chooses among the ones it can generate.
    let generated = if derive::has_custom_body(def) {
        derive::for_card(def).scenarios
    } else {
        derive::of_card(def).to_vec()
    };
    let mut names: Vec<&'static str> = written(def).iter().map(|s| s.name).collect();
    names.extend(witnesses_among(def, &generated));
    names
}

/// The hand-written scenarios exported under `def`'s name.
fn written(def: &'static CardDef) -> Vec<&'static Scenario> {
    crate::written_scenarios_for(def.name)
        .iter()
        .chain(
            library::by_card()
                .filter(|&(card, _)| card == def.name)
                .flat_map(|(_, scenarios)| scenarios),
        )
        .collect()
}

/// The names of the scenarios of `generated` that are exported along with `def`'s hand-written
/// ones, in the order of `generated`:
///
/// - a greedy cover of the mutants the generated scenarios kill and the hand-written ones do
///   not, as the oracles see a kill (a failed scenario or another final snapshot). Each round
///   takes the scenario that kills the most mutants still alive, the one with the fewest
///   actions on a tie, then the first by name. A mutant [`ORACLE_BLIND`] lists needs none;
/// - for each ability, granted ability or casting option that a generated scenario exercises
///   and none chosen does, the first such scenario by name;
/// - when `def` has no mutant, or nothing else was chosen, the first generated scenario by name,
///   so that the card still has an oracle check.
///
/// The plays skip the engine's checks of itself: the card's own check ([`crate::card_check`])
/// plays these scenarios with them, and each mutant that they leave alive.
pub fn witnesses_among(def: &'static CardDef, generated: &[Scenario]) -> Vec<&'static str> {
    vellum_scenario::without_engine_checks(|| chosen_among(def, generated))
}

fn chosen_among(def: &'static CardDef, generated: &[Scenario]) -> Vec<&'static str> {
    if generated.is_empty() {
        return Vec::new();
    }
    let written: Vec<_> = written(def).into_iter().map(played).collect();
    // Indexes into `generated`, by name: the order every tie is broken in.
    let mut by_name: Vec<usize> = (0..generated.len()).collect();
    by_name.sort_by_key(|&i| generated[i].name);
    let generated: Vec<_> = generated.iter().map(played).collect();
    let (written_ok, generated_ok) = (passing(&written), passing(&generated));

    let blind = |m: &super::neighbours::Mutant| {
        let named = format!("{}: {}", m.node, m.neighbour);
        ORACLE_BLIND
            .iter()
            .any(|&(card, mutant, _)| card == def.name && mutant == named)
    };
    let all = mutants(def);
    let seeing: Vec<_> = all.iter().filter(|m| !blind(m)).collect();
    // For each mutant the hand-written scenarios leave alive, the generated scenarios that
    // kill it, as indexes into `generated`.
    let mut alive: Vec<BTreeSet<usize>> = seeing
        .iter()
        .filter_map(|m| {
            let table = cards_with_mutant(m.def);
            let seen = Seen::ByOracles;
            if written_ok
                .iter()
                .any(|&(_, (s, r))| differs(table, s, r, seen))
            {
                return None;
            }
            let killers: BTreeSet<usize> = generated_ok
                .iter()
                .filter(|&&(_, (s, r))| differs(table, s, r, seen))
                .map(|&(i, _)| i)
                .collect();
            (!killers.is_empty()).then_some(killers)
        })
        .collect();

    let mut chosen = BTreeSet::new();
    while !alive.is_empty() {
        let kills = |i: usize| alive.iter().filter(|killers| killers.contains(&i)).count();
        // `min_by_key` keeps the first of equals, and `by_name` is in order of name.
        let best = by_name
            .iter()
            .copied()
            .min_by_key(|&i| (std::cmp::Reverse(kills(i)), generated[i].0.actions.len()))
            .expect("a card with generated scenarios has a first");
        chosen.insert(best);
        alive.retain(|killers| !killers.contains(&best));
    }

    let mut hit: BTreeSet<usize> = written
        .iter()
        .chain(chosen.iter().map(|&i| &generated[i]))
        .flat_map(|(_, _, hits)| hits.iter().copied())
        .collect();
    for (_, address) in card_check::parts(def) {
        if hit.contains(&address) {
            continue;
        }
        if let Some(&i) = by_name.iter().find(|&&i| generated[i].2.contains(&address)) {
            chosen.insert(i);
            hit.extend(generated[i].2.iter().copied());
        }
    }

    if seeing.is_empty() || chosen.is_empty() {
        chosen.insert(by_name[0]);
    }
    chosen.into_iter().map(|i| generated[i].0.name).collect()
}

/// A scenario played with the real card: its result, unless it failed, and the coverage
/// addresses of what it exercised.
type Played<'a> = (&'a Scenario, Option<ScenarioResult>, BTreeSet<usize>);

/// Plays `scenario` with the real card, recording what it exercises.
fn played(scenario: &Scenario) -> Played<'_> {
    coverage::start();
    let outcome = oracle_result(&CARDS, scenario).ok();
    (scenario, outcome, coverage::take())
}

/// The scenarios of `all` that passed, each with its index and result.
fn passing<'a>(all: &'a [Played<'a>]) -> Vec<(usize, (&'a Scenario, &'a ScenarioResult))> {
    all.iter()
        .enumerate()
        .filter_map(|(i, (s, r, _))| r.as_ref().map(|r| (i, (*s, r))))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::{expected, killed_as};
    use super::*;

    /// Cards with generated scenarios, with hand-written ones and without.
    const CARDS_TESTED: &[&str] = &[crate::names::DAMN, crate::names::COUNTERSPELL];

    fn generated_of(def: &'static CardDef) -> &'static [Scenario] {
        let generated = derive::of_card(def);
        assert!(!generated.is_empty(), "the card has generated scenarios");
        generated
    }

    /// The exported scenarios kill, as the oracles see it, every mutant that the hand-written and
    /// all the generated scenarios kill together.
    #[test]
    fn the_witnesses_kill_what_all_the_generated_scenarios_kill() {
        for &name in CARDS_TESTED {
            let def = CARDS.get(name).expect("the card has a file");
            let generated = generated_of(def);
            let chosen = witnesses_among(def, generated);
            assert!(!chosen.is_empty(), "{name} exports no generated scenario");
            let survivors = |generated: Vec<&'static Scenario>| {
                let scenarios = written(def).into_iter().chain(generated).collect();
                let expected = expected(scenarios);
                mutants(def)
                    .into_iter()
                    .filter(|m| !killed_as(m.def, &expected, Seen::ByOracles))
                    .map(|m| format!("{}: {}", m.node, m.neighbour))
                    .collect::<Vec<_>>()
            };
            let exported = generated.iter().filter(|s| chosen.contains(&s.name));
            assert_eq!(
                survivors(exported.collect()),
                survivors(generated.iter().collect()),
                "{name}"
            );
        }
    }

    /// Skipping the engine's checks of itself, as the dump does, changes no choice.
    #[test]
    fn the_witnesses_are_the_same_with_the_engine_checks() {
        for &name in CARDS_TESTED {
            let def = CARDS.get(name).expect("the card has a file");
            let generated = generated_of(def);
            assert_eq!(
                chosen_among(def, generated),
                witnesses_among(def, generated),
                "{name}"
            );
        }
    }

    /// The choice is the same each time, and every hand-written scenario is exported.
    #[test]
    fn the_witnesses_are_deterministic_and_keep_every_hand_written_scenario() {
        for &name in CARDS_TESTED {
            let def = CARDS.get(name).expect("the card has a file");
            let first = witnesses(def);
            assert_eq!(first, witnesses(def), "{name}");
            for scenario in written(def) {
                assert!(first.contains(&scenario.name), "{name}: {}", scenario.name);
            }
        }
        let counterspell = CARDS.get(crate::names::COUNTERSPELL).expect("a file");
        assert!(!written(counterspell).is_empty());
    }
}
