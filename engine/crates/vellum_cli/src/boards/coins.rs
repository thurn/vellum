//! Boards that flip coins.

use vellum_card_names::names::OKAUN_EYE_OF_CHAOS;
use vellum_engine::TurnStep;
use vellum_scenario::{Action, P0, P1, Scenario};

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

/// Boards that flip coins.
pub(super) const COINS: &[Scenario] = &[TWELVE_WINS];
