//! Boards that show designations: a player's, such as the city's blessing, and a permanent's.

use vellum_card_names::names::{
    BURNOUT_BASHTRONAUT, DARKSTEEL_COLOSSUS, FOREST, GRISELBRAND, GRIZZLY_BEARS, ISLAND,
    J_JONAH_JAMESON, LIGHTNING_BOLT, MOUNTAIN, NULL_ROD, OCELOT_PRIDE, PLAINS,
    REKI_THE_HISTORY_OF_KAMIGAWA, SWAMP, THE_SOUL_STONE, URZA_LORD_HIGH_ARTIFICER,
    WALKING_SARCOPHAGUS,
};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, Pick, Scenario};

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
    // The Bolt that just resolved cost the opponent life, so the ability that raises the first
    // player's speed from 2 to 3 is on the stack.
    Scenario::new("speed-rising")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                SWAMP,
                WALKING_SARCOPHAGUS,
                BURNOUT_BASHTRONAUT,
            ],
        )
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, FOREST, BURNOUT_BASHTRONAUT])
        .speed(P0, 2)
        .speed(P1, 1)
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT, MOUNTAIN])
        .hand(P1, &[FOREST, GRIZZLY_BEARS])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, LIGHTNING_BOLT),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
            Action::Resolve,
        ]),
    // Both players' rows of lands, creatures and other permanents are full beside their speeds.
    Scenario::new("speed-max")
        .at(9, P0, TurnStep::PrecombatMain)
        .battlefield(P0, RACED)
        .battlefield(P1, RACED)
        .speed(P0, 4)
        .speed(P1, 3)
        .hand(P0, &[MOUNTAIN, LIGHTNING_BOLT])
        .hand(P1, &[MOUNTAIN, FOREST])
        .library(P0, LANDS)
        .library(P1, LANDS),
    // Each player has a speed of their own at a table of three.
    Scenario::new("speed-three-players")
        .seats(3)
        .format(GameFormat::Commander)
        .at(7, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[GRISELBRAND])
        .command_zone(P1, &[URZA_LORD_HIGH_ARTIFICER])
        .command_zone(P2, &[REKI_THE_HISTORY_OF_KAMIGAWA])
        .battlefield(P0, RACING)
        .battlefield(P1, RACING)
        .battlefield(P2, RACING)
        .speed(P0, 3)
        .speed(P1, 2)
        .speed(P2, 4)
        .hand(P0, &[MOUNTAIN, LIGHTNING_BOLT])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .library(P2, LANDS),
];

/// Lands of four names and a creature that gives its controller a speed.
const RACING: &[&str] = &[
    MOUNTAIN,
    MOUNTAIN,
    FOREST,
    PLAINS,
    ISLAND,
    WALKING_SARCOPHAGUS,
    BURNOUT_BASHTRONAUT,
];

/// A row of lands, a row of creatures and three other permanents, each too full to leave the
/// table's left edge free.
const RACED: &[&str] = &[
    MOUNTAIN,
    MOUNTAIN,
    FOREST,
    FOREST,
    PLAINS,
    PLAINS,
    ISLAND,
    ISLAND,
    SWAMP,
    SWAMP,
    WALKING_SARCOPHAGUS,
    WALKING_SARCOPHAGUS,
    BURNOUT_BASHTRONAUT,
    BURNOUT_BASHTRONAUT,
    GRIZZLY_BEARS,
    GRIZZLY_BEARS,
    DARKSTEEL_COLOSSUS,
    J_JONAH_JAMESON,
    NULL_ROD,
    NULL_ROD,
    THE_SOUL_STONE,
];
