//! Boards that show designations: a player's, such as the city's blessing, and a permanent's.

use vellum_card_names::names::{
    DARKSTEEL_COLOSSUS, GRIZZLY_BEARS, J_JONAH_JAMESON, MOUNTAIN, OCELOT_PRIDE, PLAINS, SWAMP,
    THE_SOUL_STONE,
};
use vellum_engine::TurnStep;
use vellum_scenario::{Action, P0, P1, Scenario};

use super::shorthand::LANDS;

/// Ocelot Pride and nine lands: ten permanents, so its ascend gives their controller the
/// city's blessing.
const TEN: &[&str] = &[
    OCELOT_PRIDE,
    PLAINS,
    PLAINS,
    PLAINS,
    PLAINS,
    PLAINS,
    PLAINS,
    PLAINS,
    PLAINS,
    PLAINS,
];

/// Boards that show designations.
pub(super) const DESIGNATIONS: &[Scenario] = &[
    // Each player controls ten permanents and Ocelot Pride, so both have the city's blessing
    // at once, and each has a badge of their own.
    Scenario::new("citys-blessing-both")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, TEN)
        .battlefield(P1, TEN)
        .hand(P0, &[PLAINS])
        .library(P0, LANDS)
        .library(P1, LANDS),
    // The power and toughness of the creature to suspect leave its label no room beside them.
    Scenario::new("suspected")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[J_JONAH_JAMESON])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, GRIZZLY_BEARS])
        .battlefield(P1, &[DARKSTEEL_COLOSSUS])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, J_JONAH_JAMESON), Action::Resolve]),
    Scenario::new("harnessed")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
                THE_SOUL_STONE,
                GRIZZLY_BEARS,
            ],
        )
        .library(P0, LANDS)
        .library(P1, LANDS),
];
