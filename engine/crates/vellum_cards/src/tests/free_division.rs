//! Butcher Orgg's combat damage divided among the defending player and creatures they control, as
//! its controller chooses, whatever blocks it. The oracles' scripts can't name such a division.

use vellum_card::{TurnStep, Zone};
use vellum_engine::DecisionKind;
use vellum_scenario::Scenario;
use vellum_scenario_types::prelude::{Action, ME, P0, P1, Pick, THEM, advance_to};

use crate::props::Prop;
use crate::{CARDS, names};

const ORGG: &str = names::BUTCHER_ORGG;
const GIANT: &str = names::HILL_GIANT;
const BEARS: &str = Prop::GreenCreature;

/// Assigns `n` damage to the next creature.
const fn share(n: u64) -> Action {
    ME.answers(DecisionKind::DamageDivision, Pick::Number { n })
}

/// The Orgg faces Grizzly Bears (a 2/2) and Hill Giant (a 3/3).
const fn facing(name: &'static str) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, &[ORGG])
        .battlefield(P1, &[BEARS, GIANT])
}

const NO_MORE_BLOCKS: Action = THEM.answers(DecisionKind::Blocker, Pick::Done);

const DIVISIONS: &[Scenario] = &[
    facing("An unblocked Butcher Orgg divides its damage").actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(ORGG),
        NO_MORE_BLOCKS,
        ME.yes(),
        share(2),
        share(3),
        advance_to(1, TurnStep::EndOfCombat),
        THEM.has(Zone::Graveyard, BEARS, 1),
        THEM.has(Zone::Graveyard, GIANT, 1),
        THEM.life(19),
    ]),
    facing("A blocked Butcher Orgg deals all its damage to the player").actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(ORGG),
        THEM.chooses(DecisionKind::Blocker, BEARS),
        NO_MORE_BLOCKS,
        ME.yes(),
        share(0),
        share(0),
        advance_to(1, TurnStep::EndOfCombat),
        THEM.controls(BEARS, 1),
        THEM.controls(GIANT, 1),
        THEM.life(14),
    ]),
    facing("A blocked Butcher Orgg that divides nothing damages its blocker").actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(ORGG),
        THEM.chooses(DecisionKind::Blocker, BEARS),
        NO_MORE_BLOCKS,
        ME.no(),
        advance_to(1, TurnStep::EndOfCombat),
        THEM.has(Zone::Graveyard, BEARS, 1),
        THEM.controls(GIANT, 1),
        THEM.life(20),
    ]),
];

#[test]
fn butcher_orgg_divides_its_damage_as_its_controller_chooses() {
    for scenario in DIVISIONS {
        vellum_scenario::run(&CARDS, scenario).unwrap_or_else(|e| panic!("{e}"));
    }
}
