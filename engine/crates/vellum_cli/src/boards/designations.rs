//! Boards that show designations: a player's, such as the city's blessing, and a permanent's.

use vellum_card_names::names::{
    DARK_RITUAL, DARKSTEEL_COLOSSUS, FOREST, GRIZZLY_BEARS, ISLAND, J_JONAH_JAMESON,
    LOOT_THE_PATHFINDER, MOUNTAIN, OCELOT_PRIDE, PLAINS, SHOCK, SWAMP, THE_SOUL_STONE, VITALIZE,
};
use vellum_engine::TurnStep;
use vellum_scenario::prelude::{ME, Resolve, THEM, advance_to};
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

/// Loot, the Pathfinder and the lands that pay for its three exhaust abilities.
const LOOT_AND_LANDS: &[&str] = &[LOOT_THE_PATHFINDER, FOREST, ISLAND, MOUNTAIN, MOUNTAIN];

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
    // The first player has used one of the three exhaust abilities of their Loot, the
    // Pathfinder and the second player none, so their badges say 2 and 3.
    Scenario::new("exhaust-unused")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, LOOT_AND_LANDS)
        .battlefield(P1, LOOT_AND_LANDS)
        .library(P0, &[ISLAND; 12])
        .library(P1, LANDS)
        .actions(&[
            ME.activates(LOOT_THE_PATHFINDER, 1),
            Resolve,
            advance_to(5, TurnStep::PrecombatMain),
        ]),
    // The last exhaust ability of the first player's Loot, the Pathfinder is on the stack, so
    // its badge is gone, and the second player's still says 3. Loot's own mana, which it can
    // make once, paid for the Dark Ritual, and each Vitalize untapped it.
    Scenario::new("exhaust-on-stack")
        .at(3, P0, TurnStep::Upkeep)
        .hand(P0, &[DARK_RITUAL, VITALIZE, VITALIZE, SHOCK])
        .battlefield(
            P0,
            &[
                LOOT_THE_PATHFINDER,
                FOREST,
                FOREST,
                FOREST,
                ISLAND,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .battlefield(P1, LOOT_AND_LANDS)
        .library(P0, &[ISLAND; 12])
        .library(P1, LANDS)
        .actions(&[
            ME.casts(DARK_RITUAL),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(VITALIZE),
            Resolve,
            ME.activates(LOOT_THE_PATHFINDER, 1),
            Resolve,
            ME.casts(VITALIZE),
            Resolve,
            ME.activates(LOOT_THE_PATHFINDER, 2),
            ME.targets_player(THEM),
        ]),
];
