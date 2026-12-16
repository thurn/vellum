//! Amounts read over a set of objects as a whole: "the greatest power among creatures you
//! control" and "lands with different names", each value counted once ([CR 107.1b] for a
//! negative greatest power, which sizes no effect below zero).
//!
//! [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b

use vellum_engine::TurnStep;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const BEARS: &str = props::GREEN_CREATURE.card;
const TUNDRA: &str = props::NONBASIC_LAND.card;
const FIELD: &str = names::FIELD_OF_THE_DEAD;

/// Fungal Sprouting with creatures of power 2 and 4 creates four Saprolings: the greatest
/// power, not the total or the count. With a 2/1 Savannah Lions (mana value 1) and a 1/1
/// Raging Goblin it creates two: power, not toughness or mana value.
pub const GREATEST_POWER: &[Scenario] = &[
    Scenario::new(
        "Fungal Sprouting creates as many Saprolings as the greatest power among your creatures",
    )
    .battlefield(
        P0,
        &[
            BEARS,
            names::AIR_ELEMENTAL,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
        ],
    )
    .hand(P0, &[names::FUNGAL_SPROUTING])
    .actions(&[
        ME.casts(names::FUNGAL_SPROUTING),
        Resolve,
        ME.controls("Saproling Token", 4),
    ]),
    Scenario::new("Fungal Sprouting counts power, not toughness or mana value")
        .battlefield(
            P0,
            &[
                names::SAVANNAH_LIONS,
                names::RAGING_GOBLIN,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .hand(P0, &[names::FUNGAL_SPROUTING])
        .actions(&[
            ME.casts(names::FUNGAL_SPROUTING),
            Resolve,
            ME.controls("Saproling Token", 2),
        ]),
];

/// The six lands Field of the Dead's scenarios start with: six different names, its own
/// among them.
const SIX_NAMES: &[&str] = &[
    FIELD,
    names::PLAINS,
    names::ISLAND,
    names::SWAMP,
    names::MOUNTAIN,
    names::FOREST,
];

/// Field of the Dead counts each name once: a second Plains leaves six names and makes no
/// Zombie, and a Tundra makes the seventh and one Zombie.
pub const DIFFERENT_NAMES: &[Scenario] = &[
    Scenario::new("Field of the Dead makes no Zombie when a second Plains enters")
        .battlefield(P0, SIX_NAMES)
        .hand(P0, &[names::PLAINS])
        .actions(&[
            ME.plays(names::PLAINS),
            stack(0),
            ME.controls("Zombie Token", 0),
        ]),
    Scenario::new("Field of the Dead makes a Zombie when a seventh land name enters")
        .battlefield(P0, SIX_NAMES)
        .hand(P0, &[TUNDRA])
        .actions(&[
            ME.plays(TUNDRA),
            stack(1),
            Resolve,
            ME.controls("Zombie Token", 1),
        ]),
    // Its ruling: "Field of the Dead's last ability counts itself and the land entering the
    // battlefield". It triggers for itself as the seventh name, and again for each later land,
    // even one whose name is already counted, and makes its controller's Zombie only.
    Scenario::new("Field of the Dead makes a Zombie for itself and again for each later land")
        .battlefield(
            P0,
            &[
                TUNDRA,
                names::PLAINS,
                names::ISLAND,
                names::SWAMP,
                names::MOUNTAIN,
                names::FOREST,
            ],
        )
        .hand(P0, &[FIELD, names::PLAINS])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.plays(FIELD),
            stack(1),
            Resolve,
            ME.controls("Zombie Token", 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.plays(names::PLAINS),
            stack(1),
            Resolve,
            ME.controls("Zombie Token", 2),
            THEM.controls("Zombie Token", 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::FUNGAL_SPROUTING, GREATEST_POWER),
    (names::FIELD_OF_THE_DEAD, DIFFERENT_NAMES),
];
