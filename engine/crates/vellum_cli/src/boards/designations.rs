//! Boards that show designations: a player's, such as the city's blessing, and a permanent's.

use vellum_card_names::names::{
    AJANI_STEADFAST, BURNOUT_BASHTRONAUT, CASE_OF_THE_CRIMSON_PULSE, CONTAMINATED_DRINK,
    CONTROL_MAGIC, DARK_RITUAL, DARKSTEEL_CITADEL, DARKSTEEL_COLOSSUS, DICTATE_OF_THE_TWIN_GODS,
    DOOMED_TRAVELER, FLUX_CHANNELER, FOREST, GRISELBRAND, GRIZZLY_BEARS, ISLAND, J_JONAH_JAMESON,
    JACE_VRYNS_PRODIGY, LIGHTNING_BOLT, LOOT_THE_PATHFINDER, MOUNTAIN, NULL_ROD, OCELOT_PRIDE,
    ORI_KEEPER_OF_SONGS, PLAINS, REKI_THE_HISTORY_OF_KAMIGAWA, SANCTUM_OF_STONE_FANGS, SHOCK,
    SOL_RING, SWAMP, THE_SOUL_STONE, UNDERGROUND_SEA, URZA_LORD_HIGH_ARTIFICER, VITALIZE,
    WALKING_SARCOPHAGUS,
};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::prelude::{ME, Resolve, THEM, advance_to};
use vellum_scenario::{Action, Counters, GameFormat, P0, P1, P2, Permanent, Pick, Scenario};

use super::shorthand::{ISLAND_, LANDS, SPIRIT_TOKEN};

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

/// Ori, Keeper of Songs with two artifacts: three permanents that are artifacts or legendary, so
/// its storied gives their controller an enduring story.
const STORY: &[&str] = &[
    ORI_KEEPER_OF_SONGS,
    SOL_RING,
    DARKSTEEL_CITADEL,
    PLAINS,
    PLAINS,
];

/// Loot, the Pathfinder and the lands that pay for its three exhaust abilities.
const LOOT_AND_LANDS: &[&str] = &[LOOT_THE_PATHFINDER, FOREST, ISLAND, MOUNTAIN, MOUNTAIN];

/// Boards that show designations.
pub(super) const DESIGNATIONS: &[Scenario] = &[
    // The two triggers need distinct faces before either reaches the stack.
    Scenario::new("radiation-order")
        .at(3, P0, TurnStep::Upkeep)
        .battlefield(P0, &[SANCTUM_OF_STONE_FANGS])
        .hand(P0, &[CONTAMINATED_DRINK])
        .player_counters(
            P0,
            &[Counters {
                kind: CounterKind::Rad,
                count: 1,
            }],
        )
        .library(P0, &[ISLAND, GRIZZLY_BEARS])
        .library(P1, LANDS)
        .actions(&[advance_to(3, TurnStep::PrecombatMain)]),
    // The stolen Channeler triggers above the Drink and Radiation. Proliferating both
    // players adds energy and rad to one and only rad to the other. The opponent then
    // mills their last three cards, two of them nonlands.
    Scenario::new("radiation-proliferate")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[UNDERGROUND_SEA; 7])
        .permanents(
            P0,
            &[
                Permanent::token(SPIRIT_TOKEN).counters(CounterKind::PlusOne, 1),
                Permanent::new(JACE_VRYNS_PRODIGY)
                    .tapped()
                    .counters(CounterKind::PlusOne, 1),
            ],
        )
        .hand(P0, &[CONTROL_MAGIC, CONTAMINATED_DRINK])
        .library(P0, LANDS)
        .player_counters(
            P0,
            &[
                Counters {
                    kind: CounterKind::Energy,
                    count: 3,
                },
                Counters {
                    kind: CounterKind::Rad,
                    count: 1,
                },
            ],
        )
        .permanents(
            P1,
            &[
                Permanent::new(FLUX_CHANNELER).counters(CounterKind::PlusOne, 1),
                Permanent::new(JACE_VRYNS_PRODIGY)
                    .transformed()
                    .counters(CounterKind::Loyalty, 5),
                ISLAND_.counters(CounterKind::Charge, 1),
            ],
        )
        .player_counters(
            P1,
            &[Counters {
                kind: CounterKind::Rad,
                count: 2,
            }],
        )
        .library(P1, &[ISLAND, DOOMED_TRAVELER, ISLAND, GRIZZLY_BEARS])
        .actions(&[
            ME.casts(CONTROL_MAGIC),
            ME.targets(FLUX_CHANNELER),
            Resolve,
            advance_to(4, TurnStep::PrecombatMain),
            ME.casts(CONTAMINATED_DRINK),
            ME.x(1),
        ]),
    // Each player controls ten permanents and Ocelot Pride, so both have the city's blessing
    // at once, and each has a badge of their own.
    Scenario::new("citys-blessing-both")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, TEN)
        .battlefield(P1, TEN)
        .hand(P0, &[PLAINS])
        .library(P0, LANDS)
        .library(P1, LANDS),
    // Each player controls Ori, Sol Ring and Darksteel Citadel, so both have an enduring story,
    // and each has a badge of their own.
    Scenario::new("enduring-story-both")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, STORY)
        .battlefield(P1, STORY)
        .hand(P0, &[PLAINS])
        .library(P0, LANDS)
        .library(P1, LANDS),
    // You have the emblem of Ajani Steadfast beside Dictate of the Twin Gods and deal damage to
    // yourself: you choose which of the two changes the damage first, one of them no permanent.
    Scenario::new("emblem-before-doubler")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(AJANI_STEADFAST).counters(CounterKind::Loyalty, 7),
                Permanent::new(DICTATE_OF_THE_TWIN_GODS),
                Permanent::new(MOUNTAIN),
            ],
        )
        .hand(P0, &[SHOCK])
        .library(P0, LANDS)
        .battlefield(P1, &[ISLAND, PLAINS])
        .library(P1, LANDS)
        .actions(&[
            Action::activate(P0, AJANI_STEADFAST, 2),
            Action::Resolve,
            Action::cast(P0, SHOCK),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
        ]),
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
    // The first player solved one Case with an empty hand, drew two cards for it and cast the
    // other, so their badges differ. The second player's Case is not solved.
    Scenario::new("cases")
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                CASE_OF_THE_CRIMSON_PULSE,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P1, &[CASE_OF_THE_CRIMSON_PULSE, MOUNTAIN])
        .hand(P1, &[FOREST, GRIZZLY_BEARS])
        .library(
            P0,
            &[
                CASE_OF_THE_CRIMSON_PULSE,
                MOUNTAIN,
                MOUNTAIN,
                CASE_OF_THE_CRIMSON_PULSE,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                CASE_OF_THE_CRIMSON_PULSE,
                MOUNTAIN,
                MOUNTAIN,
                CASE_OF_THE_CRIMSON_PULSE,
            ],
        )
        .library(P1, LANDS)
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(CASE_OF_THE_CRIMSON_PULSE),
            Resolve,
            Resolve,
        ]),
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
