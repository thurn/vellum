//! Boards that flip coins or roll dice.

use vellum_card_names::names::{
    BAMBOOZLING_BEEBLE, CENTAUR_OF_ATTENTION, FOREST, INFORMATION_BOOTH, LINE_CUTTER,
    OKAUN_EYE_OF_CHAOS, PICK_A_BEEBLE, SWAMP,
};
use vellum_engine::TurnStep;
use vellum_engine::state::CounterKind;
use vellum_scenario::prelude::ME;
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};

use super::shorthand::{ISLAND_, LANDS};

/// Okaun's combat trigger wins twelve flips before it loses one, so that twelve equal triggers
/// stand on the stack and Okaun ends with a power and toughness of five digits.
const TWELVE_WINS: Scenario = Scenario::new("flips-until-loss")
    .at(3, P0, TurnStep::PrecombatMain)
    .seed(4315)
    .battlefield(P0, &[OKAUN_EYE_OF_CHAOS])
    .library(P0, LANDS)
    .permanents(P1, &[ISLAND_])
    .library(P1, LANDS)
    .actions(&[Action::AdvanceTo {
        turn: 3,
        step: TurnStep::BeginningOfCombat,
    }]);

/// Line Cutter's roll to visit has a die more, and the player picks the one that never happened. A
/// roll of 6 visits both Attractions, and the sixth luck counter claims a prize.
const VISITS: Scenario = Scenario::new("attraction-visits")
    .at(3, P0, TurnStep::PrecombatMain)
    .rolls(&[1, 6, 1])
    .permanents(
        P0,
        &[
            Permanent::new(BAMBOOZLING_BEEBLE),
            Permanent::new(INFORMATION_BOOTH),
            Permanent::new(PICK_A_BEEBLE).counters(CounterKind::Luck, 5),
            Permanent::new(SWAMP),
            Permanent::new(SWAMP),
            Permanent::new(SWAMP),
            Permanent::new(SWAMP),
            Permanent::new(SWAMP),
        ],
    )
    .hand(P0, &[LINE_CUTTER])
    .library(P0, LANDS)
    .permanents(P1, &[ISLAND_])
    .library(P1, LANDS)
    .actions(&[
        ME.activates(BAMBOOZLING_BEEBLE, 1),
        ME.targets_player(ME),
        Action::Resolve,
        ME.casts(LINE_CUTTER),
        Action::Resolve,
        Action::Resolve,
    ]);

/// Centaur of Attention stores five results, two pairs among them, and the player picks some of them
/// to reroll at the beginning of combat.
const REROLLS: Scenario = Scenario::new("dice-reroll")
    .at(3, P0, TurnStep::PrecombatMain)
    .rolls(&[6, 6, 4, 4, 1, 5, 3])
    .battlefield(P0, &[FOREST; 5])
    .hand(P0, &[CENTAUR_OF_ATTENTION])
    .library(P0, LANDS)
    .permanents(P1, &[ISLAND_])
    .library(P1, LANDS)
    .actions(&[
        ME.casts(CENTAUR_OF_ATTENTION),
        Action::Resolve,
        Action::Resolve,
        Action::AdvanceTo {
            turn: 3,
            step: TurnStep::BeginningOfCombat,
        },
        Action::Resolve,
    ]);

/// Boards that flip coins or roll dice.
pub(super) const COINS: &[Scenario] = &[TWELVE_WINS, VISITS, REROLLS];
