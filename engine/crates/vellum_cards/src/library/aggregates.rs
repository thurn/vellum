//! Amounts read over a set of objects as a whole: "the greatest power among creatures you
//! control" and "lands with different names", each value counted once ([CR 107.1b] for a
//! negative greatest power, which sizes no effect below zero).
//!
//! [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b

use vellum_engine::card::{Colors, ManaColor};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const BEARS: &str = props::GREEN_CREATURE.card;
const TUNDRA: &str = props::NONBASIC_LAND.card;
const FIELD: &str = names::FIELD_OF_THE_DEAD;
const TILE: &str = names::WHITE_LOTUS_TILE;
const COLOSSUS: &str = names::CHAMELEON_COLOSSUS;
const WATCHWOLF: &str = props::GREEN_WHITE_CREATURE.card;
const MATZALANTLI: &str = names::MATZALANTLI_THE_GREAT_DOOR;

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

/// White Lotus Tile counts the creatures of the type the most of them share: of a Human Soldier,
/// an Elf Warrior, a Goblin Warrior and a Human Warrior, the three Warriors. A changeling is
/// every creature type ([CR 702.73a]), so it makes a Human Soldier and an Elf Warrior two pairs
/// and not one group of three.
///
/// [CR 702.73a]: https://yawgatog.com/resources/magic-rules/#R70273a
pub const SHARING_A_CREATURE_TYPE: &[Scenario] = &[
    Scenario::new("White Lotus Tile counts the creatures that share the most common type")
        .battlefield(
            P0,
            &[
                TILE,
                names::EAGER_CADET,
                names::ELVISH_WARRIOR,
                names::GOBLIN_ASSAILANT,
                names::DROMOKA_WARRIOR,
            ],
        )
        .battlefield(P1, &[names::ELVISH_WARRIOR])
        .actions(&[
            ME.activates(TILE, 1),
            ME.chooses_color(Colors::RED),
            ME.mana(ManaColor::Red, 3),
        ]),
    Scenario::new("White Lotus Tile counts a changeling with each creature type")
        .interaction(&[names::UNIVERSAL_AUTOMATON])
        .battlefield(
            P0,
            &[
                TILE,
                names::EAGER_CADET,
                names::ELVISH_WARRIOR,
                names::UNIVERSAL_AUTOMATON,
            ],
        )
        .actions(&[
            ME.activates(TILE, 1),
            ME.chooses_color(Colors::BLUE),
            ME.mana(ManaColor::Blue, 2),
        ]),
    // The Bears become a type no card of the game names, which the changeling has too. The
    // second land pays for Unnatural Selection.
    Scenario::new("White Lotus Tile counts a changeling with a creature type no card names")
        .interaction(&[names::UNNATURAL_SELECTION, COLOSSUS])
        .battlefield(
            P0,
            &[
                TILE,
                names::UNNATURAL_SELECTION,
                names::FOREST,
                BEARS,
                COLOSSUS,
            ],
        )
        .actions(&[
            ME.activates(names::UNNATURAL_SELECTION, 0),
            ME.targets(BEARS),
            ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
            Resolve,
            ME.chooses_named("Another creature type"),
            ME.activates(TILE, 1),
            ME.chooses_color(Colors::BLUE),
            ME.mana(ManaColor::Blue, 2),
        ]),
];

/// Coat of Arms: "Each creature gets +1/+1 for each other creature on the battlefield that
/// shares at least one creature type with it."
const SHARING_WITH_EACH: &[Scenario] = &[
    // The changeling counts both, and neither of them counts the other.
    Scenario::new("Coat of Arms counts a changeling for a creature type that no card names")
        .interaction(&[names::UNNATURAL_SELECTION, COLOSSUS])
        .battlefield(
            P0,
            &[
                names::COAT_OF_ARMS,
                names::UNNATURAL_SELECTION,
                names::FOREST,
                names::FOREST,
                BEARS,
                WATCHWOLF,
                COLOSSUS,
            ],
        )
        .actions(&[
            ME.activates(names::UNNATURAL_SELECTION, 0),
            ME.targets(BEARS),
            Resolve,
            ME.chooses_named("Another creature type"),
            ME.activates(names::UNNATURAL_SELECTION, 0),
            ME.targets(WATCHWOLF),
            Resolve,
            ME.chooses_named("Another creature type"),
            ME.pt(BEARS, 3, 3),
            ME.pt(WATCHWOLF, 4, 4),
            ME.pt(COLOSSUS, 6, 6),
        ]),
];

/// Matzalantli's "Activate only if there are four or more permanent types among cards in your
/// graveyard": the types of [CR 110.4], so an instant adds none.
///
/// [CR 110.4]: https://yawgatog.com/resources/magic-rules/#R1104
pub const PERMANENT_TYPES: &[Scenario] = &[
    Scenario::new("Matzalantli transforms with four permanent types in your graveyard")
        .interaction(&[names::TORMODS_CRYPT, names::PACIFISM])
        .battlefield(
            P0,
            &[
                MATZALANTLI,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .graveyard(
            P0,
            &[BEARS, names::FOREST, names::TORMODS_CRYPT, names::PACIFISM],
        )
        .actions(&[
            ME.activates(MATZALANTLI, 1),
            Resolve,
            ME.controls("The Core", 1),
        ]),
    Scenario::new("Matzalantli does not count an instant card's type")
        .interaction(&[names::LIGHTNING_BOLT, names::TORMODS_CRYPT])
        .battlefield(
            P0,
            &[
                MATZALANTLI,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .graveyard(
            P0,
            &[
                BEARS,
                names::FOREST,
                names::TORMODS_CRYPT,
                names::LIGHTNING_BOLT,
            ],
        )
        // Passing and drawing a card are all P0 can do.
        .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::FUNGAL_SPROUTING, GREATEST_POWER),
    (names::FIELD_OF_THE_DEAD, DIFFERENT_NAMES),
    (names::WHITE_LOTUS_TILE, SHARING_A_CREATURE_TYPE),
    (names::COAT_OF_ARMS, SHARING_WITH_EACH),
    (MATZALANTLI, PERMANENT_TYPES),
];
