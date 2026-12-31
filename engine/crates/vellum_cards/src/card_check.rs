//! One card file's check: everything Vellum asserts about a card's scenarios, for that card
//! alone, so that an edit to one card file reruns only that card's check (the `card-scenarios`
//! family in `ignite/checks/rust.toml`, through `vellum_scenario check`).
//!
//! For the card, the check asserts that:
//!
//! - its definition and its tokens' pass the definition check ([`derive::malformed`]);
//! - a game can hold each of its emblems without the card ([`sourceless_emblems`]);
//! - its hand-written scenarios and the rules library's for it, and the rules library's listed
//!   under the name of something it creates that has no card file, such as a Treasure, pass in
//!   the strict runner under each numbering of the decks' slots, and play out the same under
//!   each, in both layouts, and whether or not identical tokens share a slot
//!   ([`plays_alike_with_batches`]);
//! - each of those scenarios, and each generated one, names only the cards it may
//!   ([`scenario_names`]);
//! - its generated scenarios ([`crate::derive`]) could all be played, and play out the same in
//!   both layouts and whether or not identical tokens share a slot;
//! - its generated scenarios start with no card that its plan lacks ([`derive::unplanned`]), since
//!   the listing of these checks reads the plan to say which edits rerun which check;
//! - it has some scenario, and a card with no hand-written or rules-library scenario has
//!   generated ones that the oracles can tell from each of its mutants, but those
//!   [`mutation::ORACLE_BLIND`] lists, each of which still needs its entry;
//! - each of its abilities, granted abilities and casting options, and those of what it
//!   creates that has no card file, is exercised by one of those scenarios (architecture §17.3: "every one of its
//!   abilities is exercised by at least one scenario");
//! - each of its mutants ([`mutation`]) is killed by its scenarios, but those
//!   [`mutation::EQUIVALENT`] lists, each of which is still a survivor.
//!
//! The last two, and generated scenarios that miss a mutant, say that the scenarios show too
//! little, not that the card is wrong, so [`Findings`] keeps them apart from the failures. A card
//! file with a `// Provisional` line (`tools/src/vellum_tools/provisional.py`) may land with them.
//!
//! Debug builds check the engine's invariants at every position, and record what the
//! scenarios exercise (`vellum_engine::coverage`): in a build without debug assertions, the
//! check finds every part unexercised.

use std::collections::BTreeSet;
use std::panic::{AssertUnwindSafe, catch_unwind};

use vellum_engine::card::CardDef;
use vellum_engine::{Format, GameTable, TableError, coverage};
use vellum_scenario::{CheckedPositions, Failure, Scenario, Slots, plays_alike_with_batches};

use crate::crew::Crew;
use crate::{CARDS, derive, library, mutation, scenario_names};

/// What a card's check found. The check passes when both lists are empty.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Findings {
    /// What is wrong: a scenario that fails or plays differently in one layout, a card with no
    /// scenario at all, or a stale entry in a list of mutants.
    pub failures: Vec<String>,
    /// What the card's scenarios do not show: a mutant none of them tells from the card, or an
    /// ability none of them exercises.
    pub unproven: Vec<String>,
}

/// The name `vellum_scenario check` runs [`library`] under, which no card has.
pub const LIBRARY: &str = "(rules library)";

/// The name `vellum_scenario check` runs [`scenario_names::hand_written_problems`] under, which no
/// card has. A card's own check applies the same rule, but only to that card's scenarios, and
/// another card's change can break them.
pub const NAMES: &str = "(scenario names)";

/// The name `vellum_scenario check` runs [`definitions`] under, which no card has.
pub const DEFINITIONS: &str = "(definitions)";

/// What the definition check refuses in any card, with a file or complete from the card store,
/// and in the tokens they create. A card's own check asks this of that card, but an edit to the
/// vocabulary or to the definition check can make any card malformed, and a build does not say so
/// (`Face::card` in `vellum_card`).
pub fn definitions() -> Vec<String> {
    (CARDS.cards().iter().chain(CARDS.from_store()))
        .flat_map(|def| derive::malformed(def))
        .collect()
}

/// What the check of the rules library's scenarios that no card's check plays found: those
/// listed under a card with no file that no card file creates, such as a prop complete from
/// the card store. Each names only the cards it may, and passes under each numbering of the
/// decks' slots and in both layouts.
pub fn library() -> Vec<String> {
    let files = CARDS.cards();
    library::by_card()
        .filter(|&(of, _)| {
            !files
                .iter()
                .any(|def| def.name == of || def.tokens.iter().any(|token| token.name == of))
        })
        .flat_map(|(of, scenarios)| {
            let played = scenarios.iter().flat_map(move |scenario| {
                plays_alike_in_every_slot_order(of, scenario)
                    .into_iter()
                    .chain(layout_failure(of, scenario))
            });
            scenario_names::problems(of, scenarios)
                .into_iter()
                .chain(played)
        })
        .collect()
}

/// What one card's check found: nothing when it passes. The threads of `crew` share the card's
/// scenarios and mutants, and the findings and their order are the same however many there are.
pub fn check(def: &'static CardDef, crew: &Crew) -> Findings {
    check_with(def, mutation::EQUIVALENT, mutation::ORACLE_BLIND, crew)
}

/// [`check`] with the given lists of equivalent and oracle-blind mutants in place of
/// [`mutation::EQUIVALENT`] and [`mutation::ORACLE_BLIND`].
pub fn check_with(
    def: &'static CardDef,
    equivalent: &[(&str, &str, &str, &str)],
    oracle_blind: &[(&str, &str, &str)],
    crew: &Crew,
) -> Findings {
    let mut failures = Vec::new();
    // Making the scenarios plays them, and checking them plays them again.
    let positions = CheckedPositions::default();
    let generated = if derive::has_custom_body(def) {
        failures.extend(derive::malformed(def));
        Vec::new()
    } else {
        let made = positions.sharing(|| derive::for_card(def));
        failures.extend(
            made.failures
                .iter()
                .map(|why| format!("{}: a generated run could not be played: {why}", def.name)),
        );
        failures.extend(derive::unplanned(def, &made.scenarios));
        made.scenarios
    };
    let written = crate::written_scenarios_for(def.name);
    let mut found = check_scenarios(
        def,
        written,
        &generated,
        equivalent,
        oracle_blind,
        &positions,
        crew,
    );
    failures.append(&mut found.failures);
    Findings { failures, ..found }
}

/// [`check_with`] on the given hand-written and generated scenarios of `def`, with those the
/// rules library lists for it. The positions of `positions` have been checked against the
/// engine's references already.
fn check_scenarios(
    def: &'static CardDef,
    written: &[Scenario],
    generated: &[Scenario],
    equivalent: &[(&str, &str, &str, &str)],
    oracle_blind: &[(&str, &str, &str)],
    positions: &CheckedPositions,
    crew: &Crew,
) -> Findings {
    let card = def.name;
    let mut failures = sourceless_emblems(def);
    let mut unproven = Vec::new();
    let shared: Vec<&'static Scenario> = library::by_card()
        .filter(|&(of, _)| of == card)
        .flat_map(|(_, scenarios)| scenarios)
        .collect();
    // What the card creates may be shared with other cards, whose scenarios this check does not
    // play, so the rules library lists scenarios under the name of a token or emblem, which
    // every card that creates it plays. A token with a card file of its own has its own check.
    let created: Vec<(&str, &'static [Scenario])> = library::by_card()
        .filter(|&(of, _)| {
            def.tokens.iter().any(|token| token.name == of)
                && !CARDS.cards().iter().any(|file| file.name == of)
        })
        .collect();
    let own = written
        .iter()
        .chain(shared.iter().copied())
        .chain(generated);
    failures.extend(scenario_names::problems(card, own));
    for &(of, scenarios) in &created {
        failures.extend(scenario_names::problems(of, scenarios));
    }

    // Each scenario, and whether it is one to play in every slot order.
    let plays: Vec<(&Scenario, bool)> = written
        .iter()
        .chain(shared.iter().copied())
        .chain(created.iter().flat_map(|&(_, scenarios)| scenarios))
        .map(|scenario| (scenario, true))
        .chain(generated.iter().map(|scenario| (scenario, false)))
        .collect();
    // The engine records what a scenario exercises on the thread that plays it.
    let played = crew.map(&plays, |&(scenario, every_slot_order)| {
        coverage::start();
        let (slots, layouts) = positions.sharing(|| {
            let slots = every_slot_order
                .then(|| plays_alike_in_every_slot_order(card, scenario))
                .flatten();
            (slots, layout_failure(card, scenario))
        });
        (slots.into_iter().chain(layouts), coverage::take())
    });
    let mut hits = BTreeSet::new();
    for (found, exercised) in played {
        failures.extend(found);
        hits.extend(exercised);
    }
    for (what, address) in parts(def) {
        if !hits.contains(&address) {
            unproven.push(format!("{card}: no scenario exercises {what}"));
        }
    }

    // Only a card with no hand-written or rules-library scenario depends on its generated ones
    // alone, and only an entry of `oracle_blind` asks more of them.
    let by_oracles = written.is_empty()
        && !generated.is_empty()
        && (shared.is_empty() || oracle_blind.iter().any(|&(of, ..)| of == card));
    let mutation::Checked {
        report,
        generated: of_generated,
    } = mutation::check(def, generated, by_oracles, crew);
    if written.is_empty() && generated.is_empty() && shared.is_empty() {
        failures.push(format!("{card} has no scenario"));
    }
    let of_generated = generated_findings(card, !shared.is_empty(), of_generated, oracle_blind);
    failures.extend(of_generated.failures);
    unproven.extend(of_generated.unproven);

    let mut listed: Vec<String> = equivalent
        .iter()
        .filter(|&&(of, ..)| of == card)
        .map(|&(_, node, neighbour, _)| format!("{node}: {neighbour}"))
        .collect();
    for survivor in report.survivors {
        if let Some(i) = listed.iter().position(|l| *l == survivor) {
            listed.swap_remove(i);
        } else {
            unproven.push(format!(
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
    Findings { failures, unproven }
}

/// Why a game can't hold an emblem of `def`, or of what it creates, without that card: an
/// emblem is its player's, not its source's (CR 114.2: "The emblem is both owned and
/// controlled by that player."), so it lists what it creates itself, with `.creating(..)`.
fn sourceless_emblems(def: &'static CardDef) -> Vec<String> {
    let mut emblems: Vec<&'static CardDef> = Vec::new();
    for made in std::iter::once(def).chain(def.tokens.iter().copied()) {
        made.emblems(&mut |emblem| {
            if !emblems.iter().any(|&seen| std::ptr::eq(seen, emblem)) {
                emblems.push(emblem);
            }
        });
    }
    let mut failures = Vec::new();
    for emblem in emblems {
        // The emblem and everything it lists, and no more.
        let mut held = vec![emblem];
        let mut i = 0;
        while i < held.len() {
            for &made in held[i].tokens {
                if !held.iter().any(|&seen| std::ptr::eq(seen, made)) {
                    held.push(made);
                }
            }
            i += 1;
        }
        let table = GameTable::with_extra(Format::constructed(), &CARDS, [&[], &[]], &held);
        match table.err() {
            None => {}
            Some(TableError::Unlisted { card, creates }) => failures.push(format!(
                "{}: {card} creates {creates} and does not list it, so a game that holds the \
                 emblem without {} can't be built. Add it to `.creating(&[..])` on {card}.",
                def.name, def.name
            )),
            Some(error) => failures.push(format!(
                "{}: a game can't hold {} without its card: {error:?}",
                def.name, emblem.name
            )),
        }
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

/// What a card with no hand-written scenario needs of its generated ones, whose mutants
/// `report` has: with no scenario from the rules library either (`shared`), that they tell each
/// mutant from the card where the oracles see it, but those `oracle_blind` lists, each still
/// needed. Any other card has no `report`, and needs no entry in `oracle_blind`.
fn generated_findings(
    card: &str,
    shared: bool,
    report: Option<mutation::Report>,
    oracle_blind: &[(&str, &str, &str)],
) -> Findings {
    let mut failures = Vec::new();
    let mut unproven = Vec::new();
    let mut blind = Vec::new();
    if let Some(report) = report {
        if !shared {
            unproven.extend(
                report
                    .survivors
                    .iter()
                    .map(|survivor| format!("{card}: generated scenarios miss {survivor}")),
            );
        }
        blind = report.blind;
    }
    for &(of, mutant, _) in oracle_blind {
        if of == card && !blind.iter().any(|m| m == mutant) {
            failures.push(format!(
                "{card}: {mutant} is no longer oracle-blind, so drop it from `ORACLE_BLIND`"
            ));
        }
    }
    Findings { failures, unproven }
}

/// Scenarios whose script names one of several identical tokens after something has happened to
/// one of them, each with that token. A script finds a permanent by its name, and which of the
/// tokens it finds first depends on whether they shared a slot, so the script goes wrong where
/// they did though the game is right. Each entry must still fail.
const ONE_OF_ALIKE: &[(&str, &str)] = &[
    (
        "Cass returns the Aura of a token that ceased to exist",
        "the Soldier that has the Aura",
    ),
    (
        "Ten Rebels are offered one Equipment once",
        "the Rebel that has the Equipment",
    ),
    (
        "a token creature can host an encoded card and unlinks when it leaves",
        "the Soldier that has the encoded card",
    ),
];

/// Why `scenario` of `card` plays otherwise in the two layouts, or otherwise where identical
/// tokens share one slot, as they do in every game of three or more players
/// ([`plays_alike_with_batches`]), if it does, even if an engine invariant panics.
pub fn layout_failure(card: &str, scenario: &Scenario) -> Option<String> {
    played_alike(card, "both layouts", scenario, || {
        vellum_scenario::plays_alike_in_both_layouts(&CARDS, scenario)
    })
    .or_else(|| {
        let failure = played_alike(card, "token stacks", scenario, || {
            plays_alike_with_batches(&CARDS, scenario).map(|_| ())
        });
        let listed = ONE_OF_ALIKE.iter().any(|&(name, _)| name == scenario.name);
        match (failure, listed) {
            (Some(_), true) => None,
            (None, true) => Some(format!(
                "{card}: {} now plays alike with token stacks, so drop it from `ONE_OF_ALIKE`",
                scenario.name
            )),
            (failure, false) => failure,
        }
    })
}

/// Why `play` of `scenario` failed, if it did, or that it panicked. `how` says what it compares.
fn played_alike(
    card: &str,
    how: &str,
    scenario: &Scenario,
    play: impl FnOnce() -> Result<(), Failure>,
) -> Option<String> {
    match catch_unwind(AssertUnwindSafe(play)) {
        Ok(Ok(())) => None,
        Ok(Err(error)) => Some(format!("{card} ({how}): {error}")),
        Err(_) => Some(format!("{card} ({how}): {} panicked", scenario.name)),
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
            Ok(Ok(positions)) => positions,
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
    use vellum_card::definition::card;
    use vellum_card::effect::build::{create_tokens, get_emblem, you};
    use vellum_card::{Ability, CardDef, Effect, Face, Players, Trigger, Types};
    use vellum_engine::TurnStep;
    use vellum_scenario::{CheckedPositions, P0, Scenario};

    use super::{Findings, check_scenarios, check_with};
    use crate::crew::Crew;
    use crate::mutation::EQUIVALENT;
    use crate::{CARDS, names, props};

    /// Enum tags serialized by `vellum_scenario::Json` (such as `assert: "Library"` and
    /// `zone: "Library"`) share spellings with card names without naming those cards.
    #[test]
    fn a_scenario_using_library_zone_or_assertion_does_not_name_the_card_library() {
        use vellum_engine::Zone;
        use vellum_scenario_types::ME;
        const LIBRARY_CHECK: &[Scenario] = &[Scenario::new("checks library")
            .library(P0, &[names::ISLAND])
            .actions(&[
                ME.has_cards(Zone::Library, 1),
                ME.library_top(&[names::ISLAND]),
            ])];
        let def = CARDS
            .get(names::JAYEMDAE_TOME)
            .expect("the card has a file");
        let crew = Crew::new(1);
        let found = check_scenarios(
            def,
            LIBRARY_CHECK,
            &[],
            &[],
            &[],
            &CheckedPositions::default(),
            &crew,
        );
        assert!(found.failures.is_empty(), "{found:?}");
    }

    /// A card's check fails for a scenario, hand-written or generated, that names another
    /// card without declaring it, or that lists a prop in `interaction`.
    #[test]
    fn a_scenario_naming_cards_it_may_not_fails_its_cards_check() {
        const STRAY: &[Scenario] =
            &[Scenario::new("names another card").battlefield(P0, &[names::MILLSTONE])];
        const PROP: &[Scenario] = &[Scenario::new("lists a prop")
            .interaction(&[props::GREEN_CREATURE.card])
            .battlefield(P0, &[props::GREEN_CREATURE.card])];
        let def = CARDS
            .get(names::JAYEMDAE_TOME)
            .expect("the card has a file");
        let crew = Crew::new(1);
        for (scenarios, why) in [
            (STRAY, "does not declare"),
            (PROP, "a basic land or a prop"),
        ] {
            for (written, generated) in [(scenarios, &[][..]), (&[][..], scenarios)] {
                let found = check_scenarios(
                    def,
                    written,
                    generated,
                    &[],
                    &[],
                    &CheckedPositions::default(),
                    &crew,
                );
                assert!(
                    found.failures.iter().any(|failure| failure.contains(why)),
                    "{found:?}"
                );
            }
        }
    }

    /// A card whose emblem creates a token that only the card lists fails its check: a game
    /// that holds the emblem without the card has no definition for the token.
    #[test]
    fn an_emblem_that_does_not_list_its_token_fails_its_cards_check() {
        static TOKEN: CardDef = card("Test Token", &[Face::EMPTY.types(Types::CREATURE)]);
        static MAKE: Effect = create_tokens(you(), &TOKEN, 1);
        const UPKEEP: &[Ability] =
            &[Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&MAKE)];
        static BARE: CardDef = card("Test Emblem", &[Face::EMPTY.abilities(UPKEEP)]);
        static LISTING: CardDef =
            card("Test Emblem", &[Face::EMPTY.abilities(UPKEEP)]).creating(&[&TOKEN]);
        static GET_BARE: Effect = get_emblem(you(), &BARE);
        static GET_LISTING: Effect = get_emblem(you(), &LISTING);
        // The check looks its card up by name, so these stand in for a real one.
        static OMITS: CardDef = card(
            names::JAYEMDAE_TOME,
            &[Face::EMPTY.abilities(&[Ability::spell().effect(&GET_BARE)])],
        )
        .creating(&[&TOKEN, &BARE]);
        static LISTS: CardDef = card(
            names::JAYEMDAE_TOME,
            &[Face::EMPTY.abilities(&[Ability::spell().effect(&GET_LISTING)])],
        )
        .creating(&[&TOKEN, &LISTING]);

        let crew = Crew::new(1);
        let unlisted = |def| {
            let found =
                check_scenarios(def, &[], &[], &[], &[], &CheckedPositions::default(), &crew);
            (found.failures.into_iter())
                .filter(|failure| failure.contains(".creating("))
                .collect::<Vec<_>>()
        };
        let omitted = unlisted(&OMITS);
        assert_eq!(omitted.len(), 1, "{omitted:?}");
        assert!(omitted[0].contains("Test Emblem creates Test Token"));
        assert_eq!(unlisted(&LISTS), Vec::<String>::new());
    }

    /// A card whose scenarios leave a mutant alive fails its own check, and passes once the
    /// mutant is listed as equivalent; a listed mutant that a scenario kills fails it too. Only
    /// the first is something a provisional card may land with.
    #[test]
    fn a_surviving_mutant_fails_its_cards_check() {
        let &(card, node, neighbour, _) = EQUIVALENT.first().expect("an equivalent mutant");
        let def = CARDS.get(card).expect("the card has a file");
        let crew = Crew::new(1);
        let theirs: Vec<_> = EQUIVALENT.iter().copied().filter(|e| e.0 == card).collect();
        assert_eq!(check_with(def, &theirs, &[], &crew), Findings::default());
        let others: Vec<_> = theirs.iter().copied().skip(1).collect();
        let found = check_with(def, &others, &[], &crew);
        assert_eq!(found.failures, Vec::<String>::new());
        assert_eq!(found.unproven.len(), 1, "{found:?}");
        assert!(
            found.unproven[0].contains(&format!("survives every scenario: {node}: {neighbour}")),
            "{found:?}"
        );
        let killed = [(card, "ability 0", "no such neighbour", "")];
        let found = check_with(def, &[theirs.as_slice(), &killed].concat(), &[], &crew);
        assert_eq!(found.unproven, Vec::<String>::new());
        assert_eq!(found.failures.len(), 1, "{found:?}");
        assert!(found.failures[0].contains("drop it from `EQUIVALENT`"));
    }

    /// The threads of a crew share one card's scenarios and mutants, and find the same as one
    /// thread does, in the same order: here every mutant the card lists as equivalent, reported
    /// because no list names them, then the entries of a list that no survivor matches.
    #[test]
    fn threads_sharing_one_card_find_what_one_thread_does() {
        let count = |card: &str| EQUIVALENT.iter().filter(|e| e.0 == card).count();
        let &(card, ..) = (EQUIVALENT.iter())
            .max_by_key(|e| count(e.0))
            .expect("an equivalent mutant");
        let def = CARDS.get(card).expect("the card has a file");
        let stale = [
            (card, "ability 0", "no such neighbour", ""),
            (card, "ability 0", "nor this one", ""),
        ];
        let (alone, four) = (Crew::new(1), Crew::new(4));
        let found = check_with(def, &stale, &[], &alone);
        assert!(found.unproven.len() > 1, "{found:?}");
        assert_eq!(found.failures.len(), 2, "{found:?}");
        assert_eq!(check_with(def, &stale, &[], &four), found);
        assert_eq!(alone.started(), 0);
        assert!(four.started() > 0);
    }
}
