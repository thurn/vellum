//! The mutation check: a neighbouring definition changes what one of the card's
//! scenarios shows.
//!
//! A definition can say a clause while no scenario shows that the clause does anything: Damn
//! once said "can't be regenerated" with no regeneration shield anywhere in its scenarios, so a
//! plain destroy would have passed every check. Each card file's check
//! ([`crate::card_check`]) builds each mutant of the card
//! (`vellum_card_mutants`), plays the card's scenarios with the mutant in place of the card (those in
//! its file, the rules library's for it and its generated ones) in Vellum alone, and calls the
//! mutant killed when a scenario fails or gameplay differs at a scripted position. A mutant that
//! survives is a clause no scenario tells from its neighbour.
//!
//! A survivor has two remedies. Either a witness is missing, a position under which the two
//! values give different outcomes: add it to the generator (`derive::witness`), with a real
//! card implemented for it if the pool has none, or write a scenario for a card-specific
//! interaction. If both definitions always play the same way, list the mutant in
//! `EQUIVALENT` with the reason.

use std::cell::RefCell;
use vellum_engine::card::{CardDef, Types};
use vellum_engine::state::{Derived, Flag, StackEntry};

use vellum_engine::layout::Table;
use vellum_engine::{
    Bitboard, CardTable, Large, LargeSlot, Layout, Relayout, Seat, SlotId, State, Step,
};
use vellum_scenario::{CheckedPositions, Failure, Scenario, outcome_with, without_engine_checks};

use crate::CARDS;
use crate::crew::Crew;

#[cfg(test)]
#[path = "mutation/tests/coverage/mod.rs"]
mod coverage;
#[cfg(test)]
#[path = "mutation/tests/coverage_sequences.rs"]
mod coverage_sequences;
mod equivalent;
mod exported;
/// The mutants of a definition, from `vellum_card_mutants`, and that crate's tests, which need
/// real cards.
mod neighbours {
    pub(super) use vellum_card_mutants::*;

    #[cfg(test)]
    mod tests;
}
mod witnesses;

pub use equivalent::EQUIVALENT;
pub use exported::{witnesses, witnesses_among};

use neighbours::{Mutant, mutants};
pub(crate) use vellum_card_mutants::battlefield_filters;

/// Mutants of cards with no hand-written scenarios that their generated scenarios kill only at
/// scripted positions, which the oracles (`XMage` and Forge) never compare: the card, "node:
/// neighbour" as [`generated`] reports them, and why no oracle-visible fact tells them apart.
/// A definition with one of these neighbours in place of the real value passes every oracle
/// check too. The list may only shrink: a scenario or snapshot fact the oracles compare removes
/// an entry, and its card's check ([`crate::card_check`]) fails for one no longer needed.
pub const ORACLE_BLIND: &[(&str, &str, &str)] = &[
    (
        "Time Spiral",
        "ability 0, step 3: Amount::Fixed(5)",
        "only a run that untaps six lands tells five from six, and the generated runs stop at \
         three picks, where the walk of alternative answers reaches its limit of runs",
    ),
    (
        "Time Spiral",
        "ability 0, step 3: Amount::Fixed(7)",
        "casting Time Spiral taps six lands, so at most six are tapped when it untaps, and \
         seven untaps those six too",
    ),
];

/// Observes transient changes that the final snapshot cannot see, such as a trigger that
/// resolves earlier, or mana that a player spends before the scenario ends.
#[derive(PartialEq, Eq)]
struct Position {
    step: Step<Large>,
    stack: Vec<StackEntry<Large>>,
    mana: [[u8; 6]; 2],
    knowledge: [Bitboard<LargeSlot>; 2],
    permanents: Vec<(LargeSlot, Derived<Large>, bool, u8)>,
    subgame_depth: usize,
}

impl Position {
    fn of<L: Layout>(state: &State<L>, step: &Step<L>) -> Self {
        let permanents = state
            .battlefield()
            .iter()
            .copied()
            .map(|slot| {
                let object = state.object(slot);
                (
                    slot.to().expect("the slot fits in Large"),
                    state.derived(slot).relayout(),
                    object.flags().has(Flag::Tapped),
                    vellum_engine::UnsignedNumber::to_u8_saturating(object.damage()),
                )
            })
            .collect();
        let knowledge = state.knowledge();
        Self {
            step: step.relayout(),
            stack: state.stack().iter().map(Relayout::relayout).collect(),
            subgame_depth: state.subgame_depth(),
            knowledge: [Seat::P0, Seat::P1].map(|seat| {
                let known = knowledge.as_slice()[seat.index()];
                known
                    .one_per_stack()
                    .fold(Bitboard::EMPTY, |mut known, slot| {
                        known.insert(slot.to().expect("the slot fits in Large"));
                        known
                    })
            }),
            mana: [Seat::P0, Seat::P1].map(|seat| state.player(seat).mana().amounts_u8()),
            permanents,
        }
    }
}

#[derive(PartialEq, Eq)]
struct ScenarioResult {
    snapshot: String,
    positions: Vec<Position>,
}

/// `scenario`'s result as the oracles see it: its final snapshot, with no positions. Recording
/// them copies every permanent at each decision, which a caller that compares
/// [`Seen::ByOracles`] never reads.
fn oracle_result(
    cards: &'static CardTable,
    scenario: &Scenario,
) -> Result<ScenarioResult, Failure> {
    let snapshot = outcome_with(cards, scenario, |_, _| {}, |_, _| {})?;
    Ok(ScenarioResult {
        snapshot: format!("{snapshot:?}"),
        positions: Vec::new(),
    })
}

fn result(cards: &'static CardTable, scenario: &Scenario) -> Result<ScenarioResult, Failure> {
    let positions = RefCell::new(Vec::new());
    let snapshot = outcome_with(
        cards,
        scenario,
        |state, step| positions.borrow_mut().push(Position::of(state, step)),
        |state, step| positions.borrow_mut().push(Position::of(state, step)),
    )?;
    Ok(ScenarioResult {
        snapshot: format!("{snapshot:?}"),
        positions: positions.into_inner(),
    })
}

/// What the check found for one card.
pub struct Report {
    pub card: &'static str,
    pub mutants: usize,
    /// Each survivor as "node: neighbour".
    pub survivors: Vec<String>,
    /// Each survivor that [`ORACLE_BLIND`] lists, as "node: neighbour".
    pub blind: Vec<String>,
    /// The kind of node each survivor changed (`Amount`, `Keyword`), by "node: neighbour",
    /// which `just card ingest` groups rejected cards by.
    pub kinds: std::collections::BTreeMap<String, String>,
    /// Each node no mutant changes, as `neighbours::unmutated` lists them.
    pub unmutated: Vec<String>,
}

/// Checks a card against its generated scenarios, counting only the kills the oracles
/// could see.
///
/// A generated scenario has no assertions of its own: what it shows about the card is the
/// final snapshot that the oracles compare. Its kill stands for "an oracle playing the real
/// card would disagree with this neighbour" only when the mutant fails the scenario or ends it
/// with another snapshot. A difference at a scripted position, such as which land paid an
/// equip cost, is one the oracles never compare. A Leonin Scimitar written with "Equip {0}"
/// passed every behavior check, because its generated scenarios told the `generic 0`
/// neighbour from the card only by a tapped land.
///
/// Survivors listed in [`ORACLE_BLIND`] move to [`Report::blind`].
pub fn generated(def: &'static CardDef, scenarios: &[Scenario], crew: &Crew) -> Report {
    let expected = expected_with(scenarios.iter().collect(), crew);
    let all = mutants(def);
    let killed = crew.map(&all, |m| killed_as(m.def, &expected, Seen::ByOracles));
    generated_report(def, &all, &killed)
}

/// The report of [`generated`], given which of `def`'s mutants its generated scenarios kill.
fn generated_report(def: &'static CardDef, all: &[Mutant], killed: &[bool]) -> Report {
    let mut report = report_of(def, all, killed);
    let listed = |survivor: &String| {
        ORACLE_BLIND
            .iter()
            .any(|&(card, mutant, _)| card == def.name && mutant == survivor)
    };
    (report.blind, report.survivors) = report.survivors.into_iter().partition(listed);
    report
}

/// [`expected_with`] on this thread alone.
#[cfg(test)]
fn expected(scenarios: Vec<&Scenario>) -> Vec<(&Scenario, ScenarioResult)> {
    expected_with(scenarios, &Crew::new(1))
}

/// Each scenario that passes with the real card, with its result. The plays skip the engine's
/// checks of itself: a card's check plays each of these scenarios with them too, in the same
/// layout and with the same choices, when it compares the layouts, and reports what they find.
fn expected_with<'a>(
    scenarios: Vec<&'a Scenario>,
    crew: &Crew,
) -> Vec<(&'a Scenario, ScenarioResult)> {
    // A scenario that fails with the real card is reported by the card's check
    // (`crate::card_check`); it tells no mutant apart.
    let results = crew.map(&scenarios, |s| {
        without_engine_checks(|| result(&CARDS, s).ok())
    });
    (scenarios.into_iter().zip(results))
        .filter_map(|(s, result)| result.map(|result| (s, result)))
        .collect()
}

/// Which differences between a mutant's play and its card's count as a kill.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Seen {
    /// Any difference Vellum can observe, at a scripted position or in the final snapshot.
    ByVellum,
    /// Only a failed scenario or a different final snapshot, which the oracles compare.
    ByOracles,
}

/// Whether `scenario` fails or plays differently from `expected` with the cards of `table`.
fn differs(
    table: &'static CardTable,
    scenario: &Scenario,
    expected: &ScenarioResult,
    seen: Seen,
) -> bool {
    std::panic::catch_unwind(|| match seen {
        Seen::ByVellum => result(table, scenario).map_or(true, |result| result != *expected),
        Seen::ByOracles => oracle_result(table, scenario)
            .map_or(true, |result| result.snapshot != expected.snapshot),
    })
    .unwrap_or(true)
}

/// Whether some scenario fails or plays differently with `mutant` in place of its card.
#[cfg(test)]
fn killed(mutant: &'static CardDef, expected: &[(&Scenario, ScenarioResult)]) -> bool {
    killed_as(mutant, expected, Seen::ByVellum)
}

/// Whether some scenario kills `mutant`, as `seen` counts it. A play that breaks one of the
/// engine's checks of itself kills the mutant too, but those checks cost several times what the
/// play does, and most mutants die without them. So only a mutant that every scenario leaves
/// alive is played again with the checks. They change nothing a scenario does, so the answer is
/// the same as if every play had them.
fn killed_as(
    mutant: &'static CardDef,
    expected: &[(&Scenario, ScenarioResult)],
    seen: Seen,
) -> bool {
    let table = cards_with_mutant(mutant);
    any_differs(table, expected, seen) || breaks_the_engine(table, expected)
}

/// Whether some scenario plays differently with the cards of `table`, in plays without the
/// engine's checks of itself.
fn any_differs(
    table: &'static CardTable,
    expected: &[(&Scenario, ScenarioResult)],
    seen: Seen,
) -> bool {
    without_engine_checks(|| expected.iter().any(|(s, r)| differs(table, s, r, seen)))
}

/// Whether some scenario fails with the cards of `table` in plays with the engine's checks of
/// itself. Scenarios that share an opening have its positions checked once.
fn breaks_the_engine(table: &'static CardTable, expected: &[(&Scenario, ScenarioResult)]) -> bool {
    CheckedPositions::default().sharing(|| {
        expected.iter().any(|(scenario, _)| {
            std::panic::catch_unwind(|| oracle_result(table, scenario).is_err()).unwrap_or(true)
        })
    })
}

/// Which of a mutant's plays kill it.
struct Fate {
    /// Some scenario kills it, as Vellum sees it.
    killed: bool,
    /// A generated scenario kills it, as the oracles see it. Only when the caller asked.
    by_oracles: bool,
}

/// The fate of `mutant` against the `generated` scenarios and the `others`. A difference that
/// the oracles see is one that Vellum sees, and a play that breaks the engine's checks counts
/// for both, so no scenario is played with those checks more than once.
fn fate_of(
    mutant: &'static CardDef,
    generated: &[(&Scenario, ScenarioResult)],
    others: &[(&Scenario, ScenarioResult)],
    by_oracles: bool,
) -> Fate {
    let table = cards_with_mutant(mutant);
    if by_oracles && any_differs(table, generated, Seen::ByOracles) {
        return Fate {
            killed: true,
            by_oracles: true,
        };
    }
    let differs =
        any_differs(table, others, Seen::ByVellum) || any_differs(table, generated, Seen::ByVellum);
    if differs && !by_oracles {
        return Fate {
            killed: true,
            by_oracles: false,
        };
    }
    let breaks = breaks_the_engine(table, generated);
    Fate {
        killed: differs || breaks || breaks_the_engine(table, others),
        by_oracles: by_oracles && breaks,
    }
}

/// A dungeon usually reaches the game through the card that brings it in.
fn cards_with_mutant(mutant: &'static CardDef) -> &'static CardTable {
    let mut overrides = vec![mutant];
    if mutant.faces[0].types.contains(Types::DUNGEON)
        && let Some(original) = CARDS.get(mutant.name)
    {
        for &maker in CARDS.cards() {
            if let Some(index) = maker
                .tokens
                .iter()
                .position(|&made| std::ptr::eq(made, original))
            {
                overrides.push(neighbours::making(maker, index, mutant));
            }
        }
    }
    Box::leak(Box::new(CardTable::overriding(
        &CARDS,
        Vec::leak(overrides),
    )))
}

/// What [`check`] found of one card's mutants.
pub struct Checked {
    /// The mutants against all of the card's scenarios, counting any difference Vellum sees.
    pub report: Report,
    /// The mutants against the generated scenarios alone, as [`generated`] reports them, when
    /// the caller asked for it.
    pub generated: Option<Report>,
}

/// Plays every mutant of `def` against its scenarios: those of its file, its `generated`
/// ones and the rules library's for it. With `by_oracles`, it also reports the mutants that
/// the generated scenarios alone kill as the oracles see it ([`generated`]).
pub fn check(
    def: &'static CardDef,
    generated: &[Scenario],
    by_oracles: bool,
    crew: &Crew,
) -> Checked {
    let all = mutants(def);
    let generated = expected_with(generated.iter().collect(), crew);
    let witnesses = witnesses::for_card(def);
    let written = crate::written_scenarios_for(def.name);
    // A shared scenario for a created card can exercise its creator's copy of the
    // definition. The scenario must name the creator as part of the interaction.
    let shared = crate::library::by_card()
        .filter(|&(card, _)| card == def.name || def.tokens.iter().any(|token| token.name == card))
        .flat_map(|(card, cases)| {
            cases
                .iter()
                .filter(move |case| card == def.name || case.interaction.contains(&def.name))
        });
    let mut others = expected_with(written.iter().chain(shared).collect(), crew);
    others.extend(witnesses.iter().map(|scenario| {
        let result = result(&CARDS, scenario)
            .unwrap_or_else(|error| panic!("{}: invalid witness: {error}", def.name));
        (scenario, result)
    }));

    let fates = crew.map(&all, |m| fate_of(m.def, &generated, &others, by_oracles));
    let killed: Vec<bool> = fates.iter().map(|fate| fate.killed).collect();
    let by_generated: Vec<bool> = fates.iter().map(|fate| fate.by_oracles).collect();
    Checked {
        report: report_of(def, &all, &killed),
        generated: by_oracles.then(|| generated_report(def, &all, &by_generated)),
    }
}

/// The report of which of `def`'s mutants, `all`, were killed.
fn report_of(def: &'static CardDef, all: &[Mutant], killed: &[bool]) -> Report {
    let survived: Vec<(String, String)> = all
        .iter()
        .zip(killed)
        .filter(|&(_, &killed)| !killed)
        .map(|(m, _)| {
            (
                format!("{}: {}", m.node, m.neighbour),
                format!("{:?}", m.kind),
            )
        })
        .collect();
    Report {
        card: def.name,
        mutants: all.len(),
        survivors: survived
            .iter()
            .map(|(survivor, _)| survivor.clone())
            .collect(),
        blind: Vec::new(),
        kinds: survived.into_iter().collect(),
        unmutated: neighbours::unmutated(def),
    }
}

/// A Damn whose destruction lets creatures regenerate, the clause it once shipped without,
/// is told from Damn by its generated scenarios alone: the regeneration witness gives them a
/// creature with a shield.
#[test]
fn damn_that_allows_regeneration_is_killed_by_its_generated_scenarios() {
    let damn = CARDS.get(crate::names::DAMN).expect("Damn has a file");
    let expected = expected(crate::derive::of_card(damn).iter().collect());
    let allowing: Vec<_> = mutants(damn)
        .into_iter()
        .filter(|m| m.neighbour == "Regeneration::Allowed")
        .collect();
    // Its spell and its overloaded spell each destroy.
    assert_eq!(allowing.len(), 2);
    for mutant in allowing {
        assert!(killed(mutant.def, &expected), "{} survives", mutant.node);
    }
}

/// Teferi, Hero of Dominaria's emblem is a card of its own, listed among what Teferi creates:
/// a Teferi whose emblem's trigger may target nothing is a mutant of Teferi, and its scenarios
/// tell it from Teferi.
#[test]
fn a_mutant_of_an_emblem_is_a_mutant_of_its_card() {
    let teferi = CARDS
        .get(crate::names::TEFERI_HERO_OF_DOMINARIA)
        .expect("Teferi has a file");
    let emblem = teferi.tokens[0];
    let expected = expected(crate::library::emblems::SCENARIOS.iter().collect());
    let optional: Vec<_> = mutants(teferi)
        .into_iter()
        .filter(|m| m.node == format!("{}: ability 0, target 0", emblem.name))
        .collect();
    assert_eq!(optional.len(), 1);
    let mutant = &optional[0];
    let mut made = Vec::new();
    mutant.def.creates(&mut |token| made.push(token));
    assert!(made.iter().all(|&t| std::ptr::eq(t, mutant.def.tokens[0])));
    assert!(!std::ptr::eq(mutant.def.tokens[0], emblem));
    assert!(killed(mutant.def, &expected));
}

/// A mutant only changes something a game can read. Show and Tell links what it puts onto the
/// battlefield, but nothing of a sorcery reads the link, so it has no `linked` mutant, while
/// Animate Dead, whose granted enchant ability needs the link, keeps its own. And Animate
/// Dead's granted enchant ability is never cast, so it has no mutants.
#[test]
fn mutants_change_only_what_a_game_reads() {
    let named = |card: &str| -> Vec<String> {
        let def = CARDS.get(card).expect("the card has a file");
        mutants(def)
            .into_iter()
            .map(|m| format!("{}: {}", m.node, m.neighbour))
            .collect()
    };
    let show_and_tell = named(crate::names::SHOW_AND_TELL);
    assert!(!show_and_tell.iter().any(|m| m.contains("linked")));
    let animate_dead = named(crate::names::ANIMATE_DEAD);
    assert!(animate_dead.iter().any(|m| m.ends_with("linked false")));
    assert!(
        !animate_dead
            .iter()
            .any(|m| m.starts_with("granted ability"))
    );
}

/// Shark Typhoon's token is made by an instruction that sizes it, so a mutant of the token
/// has to replace it there as well as in what the card lists, or a game's table lacks the
/// token the mutant creates.
#[test]
fn a_mutant_of_a_sized_token_creates_the_altered_token() {
    let typhoon = CARDS
        .get(crate::names::SHARK_TYPHOON)
        .expect("Shark Typhoon has a file");
    let shark = typhoon.tokens[0];
    let altered: Vec<_> = mutants(typhoon)
        .into_iter()
        .filter(|m| !std::ptr::eq(m.def.tokens[0], shark))
        .collect();
    assert!(!altered.is_empty());
    for mutant in altered {
        mutant.def.creates(&mut |made| {
            assert!(
                std::ptr::eq(made, mutant.def.tokens[0]),
                "{}: {}",
                mutant.node,
                mutant.neighbour
            );
        });
    }
}

/// An Archaeological Dig that adds any color but white, or colorless: asked which color, it
/// offers only the colors it names, so a scenario that wants white fails rather than asking
/// the engine for mana no ability makes.
#[test]
fn a_mana_ability_asks_only_for_the_colors_it_names() {
    let dig = CARDS
        .get(crate::names::ARCHAEOLOGICAL_DIG)
        .expect("Archaeological Dig has a file");
    let whiteless = mutants(dig)
        .into_iter()
        .find(|m| m.neighbour == "White to Colorless")
        .expect("a mutant of the colors it makes");
    let table = cards_with_mutant(whiteless.def);
    let scenarios = crate::derive::of_card(dig);
    let failed = scenarios
        .iter()
        .filter(|scenario| result(table, scenario).is_err())
        .count();
    assert!(failed > 0);
}

/// A card's check plays its mutants without the engine's checks of itself first, and only the
/// ones left alive with them. It reports the same mutants as playing every one with those checks
/// does, for cards whose scenarios kill every mutant and for cards that leave some alive.
#[test]
fn the_fates_of_mutants_are_those_of_plays_with_every_engine_check() {
    let alive = EQUIVALENT[0].0;
    let mut survivors = 0;
    for name in [
        crate::names::DAMN,
        crate::names::LEONIN_SCIMITAR,
        crate::names::ARCHAEOLOGICAL_DIG,
        alive,
    ] {
        let def = CARDS.get(name).expect("the card has a file");
        let generated = crate::derive::of_card(def);
        let checked = |scenarios: &[(&Scenario, ScenarioResult)], seen| -> Vec<String> {
            mutants(def)
                .into_iter()
                .filter(|m| {
                    let table = cards_with_mutant(m.def);
                    !scenarios.iter().any(|(s, r)| differs(table, s, r, seen))
                })
                .map(|m| format!("{}: {}", m.node, m.neighbour))
                .collect()
        };
        let generated_results = expected(generated.iter().collect());
        let crew = Crew::new(1);
        let witnesses = witnesses::for_card(def);
        let shared = crate::library::by_card()
            .filter(|&(card, _)| card == name)
            .flat_map(|(_, cases)| cases);
        let written = crate::written_scenarios_for(name).iter();
        let everything = expected(
            (written.chain(shared).chain(generated))
                .chain(&witnesses)
                .collect(),
        );
        let found = check(def, generated, true, &crew);
        let by_oracles = found.generated.expect("the check was asked for it");
        assert_eq!(
            [by_oracles.survivors, by_oracles.blind].concat(),
            checked(&generated_results, Seen::ByOracles),
            "{name}"
        );
        let left = checked(&everything, Seen::ByVellum);
        assert_eq!(found.report.survivors, left, "{name}");
        survivors += left.len();
    }
    assert!(survivors > 0, "no card leaves a mutant alive");
}
