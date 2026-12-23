//! Boards that discard cards with mayhem, which their owner may cast from the graveyard for the
//! rest of the turn.

use vellum_card_names::names::{
    GRIZZLY_BEARS, ISLAND, LIGHTNING_BOLT, MOUNTAIN, ONE_WITH_NOTHING, RAGING_GOBLINOIDS,
    ROMANTIC_RENDEZVOUS, SMUGGLERS_COPTER, SWAMP,
};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};

use super::shorthand::{ISLAND_, LANDS, PLAINS_, choose};

const MOUNTAIN_: Permanent = Permanent::new(MOUNTAIN);

/// The human's Romantic Rendezvous discards Raging Goblinoids in their main phase, with the
/// mana left to cast it for its mayhem cost.
const MAIN_PHASE: Scenario = Scenario::new("mayhem-discard")
    .at(3, P0, TurnStep::PrecombatMain)
    .permanents(P0, &[MOUNTAIN_, MOUNTAIN_, MOUNTAIN_, MOUNTAIN_, MOUNTAIN_])
    .hand(P0, &[ROMANTIC_RENDEZVOUS, RAGING_GOBLINOIDS, ISLAND])
    .library(P0, LANDS)
    .permanents(P1, &[PLAINS_, ISLAND_])
    .library(P1, LANDS)
    .actions(&[
        Action::cast(P0, ROMANTIC_RENDEZVOUS),
        Action::Resolve,
        choose(P0, DecisionKind::ChooseObject, RAGING_GOBLINOIDS),
    ]);

/// The human's One with Nothing discards two Raging Goblinoids at once. Neither is cast, so both
/// leave the hand fan as the turn ends.
const TURN_END: Scenario = Scenario::new("mayhem-turn-end")
    .at(3, P0, TurnStep::PrecombatMain)
    .permanents(
        P0,
        &[Permanent::new(SWAMP), MOUNTAIN_, MOUNTAIN_, MOUNTAIN_],
    )
    .hand(
        P0,
        &[ONE_WITH_NOTHING, RAGING_GOBLINOIDS, RAGING_GOBLINOIDS],
    )
    .library(P0, LANDS)
    .permanents(P1, &[PLAINS_, ISLAND_])
    .library(P1, LANDS)
    .actions(&[Action::cast(P0, ONE_WITH_NOTHING)]);

/// The human's Smuggler's Copter attacks and its trigger discards Raging Goblinoids, which
/// waits in the hand fan until the second main phase. Lightning Bolt gives the human something
/// to do in combat, without which the game never stops for them there.
const IN_COMBAT: Scenario = Scenario::new("mayhem-combat")
    .at(3, P0, TurnStep::PrecombatMain)
    .permanents(
        P0,
        &[
            Permanent::new(SMUGGLERS_COPTER),
            Permanent::new(GRIZZLY_BEARS),
            MOUNTAIN_,
            MOUNTAIN_,
            MOUNTAIN_,
            MOUNTAIN_,
        ],
    )
    .hand(P0, &[RAGING_GOBLINOIDS, LIGHTNING_BOLT])
    .library(P0, LANDS)
    .permanents(P1, &[PLAINS_, ISLAND_])
    .library(P1, LANDS)
    .actions(&[
        Action::activate(P0, SMUGGLERS_COPTER, 2),
        Action::Resolve,
        choose(P0, DecisionKind::Attacker, SMUGGLERS_COPTER),
        Action::Resolve,
        Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
        choose(P0, DecisionKind::ChooseObject, RAGING_GOBLINOIDS),
    ]);

/// Boards that discard cards with mayhem.
pub(super) const MAYHEM: &[Scenario] = &[MAIN_PHASE, TURN_END, IN_COMBAT];
