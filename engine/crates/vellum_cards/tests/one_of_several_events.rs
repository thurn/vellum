//! Triggers whose one event happens several times at once, where `XMage` and Forge both play
//! another game than the rules say, so these are native tests rather than oracle-checked library
//! scenarios.

use vellum_card::CounterKind;
use vellum_cards::{CARDS, names, props};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::prelude::{ME, P0, P1, Resolve, Scenario, THEM, advance_to};
use vellum_scenario_types::stack;

const BEARS: &str = props::GREEN_CREATURE.card;
const ELK: &str = props::VANILLA.card;
const LAGRELLA: &str = names::LAGRELLA_THE_MAGPIE;
const BOLT: &str = names::LIGHTNING_BOLT;
const THEFT: &str = names::CONTROL_MAGIC;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;

/// CR 603.7b: a delayed ability with no duration triggers once, and "if its trigger event occurs
/// more than once simultaneously ... the controller of the delayed triggered ability chooses which
/// event causes the ability to trigger." Player 0 owns both exiled creatures, one of which the
/// opponent had stolen, so both return to them at once. `XMage` and Forge put counters on both.
#[test]
fn one_of_two_cards_that_return_together_gets_the_counters() {
    const SCENARIO: Scenario =
        Scenario::new("of two cards that return to you together, you choose the one with counters")
            .at(2, P1, TurnStep::PrecombatMain)
            .interaction(&[BOLT, THEFT])
            .battlefield(P0, &[BEARS, ELK, PLAINS, FOREST, ISLAND, MOUNTAIN])
            .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND])
            .hand(P0, &[LAGRELLA, BOLT])
            .hand(P1, &[THEFT])
            .library(P0, &[ISLAND, ISLAND])
            .actions(&[
                THEM.casts(THEFT),
                THEM.targets(BEARS),
                Resolve,
                THEM.controls(BEARS, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(LAGRELLA),
                Resolve,
                ME.target_count(2),
                ME.targets(BEARS),
                Resolve,
                ME.casts(BOLT),
                ME.targets(LAGRELLA),
                Resolve,
                // One waiting trigger for each, of which the one chosen goes on the stack.
                ME.chooses(DecisionKind::TriggerOrder, LAGRELLA),
                stack(1),
                Resolve,
                stack(0),
                ME.counters(BEARS, CounterKind::PlusOne, 2),
                ME.counters(ELK, CounterKind::PlusOne, 0),
            ]);
    vellum_scenario::run(&CARDS, &SCENARIO).unwrap();
    vellum_scenario::plays_alike_in_both_layouts(&CARDS, &SCENARIO).unwrap();
}
