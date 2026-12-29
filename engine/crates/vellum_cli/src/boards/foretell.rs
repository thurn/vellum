//! The choice to foretell a card and the cards its owner can cast on a later turn.

use vellum_card_names::names::{
    BEHOLD_THE_MULTIVERSE, DREAM_DEVOURER, HILL_GIANT, ISLAND, MIND_STONE,
};
use vellum_engine::TurnStep;
use vellum_scenario::prelude::{ME, advance_to};
use vellum_scenario::{Action, P0, P1, Scenario};

use super::shorthand::LANDS;

pub(super) const FORETELL: &[Scenario] = &[
    // The player can foretell the creature but cannot cast it.
    Scenario::new("casting-foretell-granted")
        .hand(P0, &[HILL_GIANT])
        .battlefield(P0, &[DREAM_DEVOURER, ISLAND, ISLAND])
        .library(P0, LANDS)
        .library(P1, LANDS),
    // The owner can cast both cards next turn, one for {1}{U} and one for {0}.
    Scenario::new("foretold-cards")
        .at(1, P0, TurnStep::PrecombatMain)
        .hand(P0, &[BEHOLD_THE_MULTIVERSE, MIND_STONE])
        .battlefield(P0, &[DREAM_DEVOURER, ISLAND, ISLAND, ISLAND, ISLAND])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::activate(P0, BEHOLD_THE_MULTIVERSE, 1),
            Action::Resolve,
            ME.activates_given(MIND_STONE, 0),
            Action::Resolve,
            advance_to(3, TurnStep::PrecombatMain),
        ]),
];
