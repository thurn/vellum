//! Ways to cast cards of some types from a graveyard: retrace ([CR 702.81a]) and escape
//! ([CR 702.138a]) that a permanent gives them, and a card's own permission that asks about the
//! battlefield. The Saga that becomes one of those permanents is here too.
//!
//! [CR 702.81a]: https://yawgatog.com/resources/magic-rules/#R70281a
//! [CR 702.138a]: https://yawgatog.com/resources/magic-rules/#R702138a

use vellum_card::{Castings, FaceIx, Subtype};
use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::names;

const HISTORIAN: &str = names::DEEPROOT_HISTORIAN;
const INDOMITABLE: &str = names::THE_INDOMITABLE;
/// The Saga whose back face is Jurassic Park.
const WELCOME: &str = names::WELCOME_TO;
const PARK: &str = "Jurassic Park";
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const BEARS: &str = names::GRIZZLY_BEARS;
/// A 1/1 Merfolk for {U}.
const MERFOLK: &str = names::MERFOLK_OF_THE_PEARL_TRIDENT;
/// A 1/1 Elf Druid for {G}.
const DRUID: &str = names::LLANOWAR_ELVES;
/// A Human Pirate.
const PIRATE: &str = names::DIRE_FLEET_HOARDER;
/// A Vehicle.
const VEHICLE: &str = names::SMUGGLERS_COPTER;
/// A 3/1 Dinosaur for {1}{W}.
const DINOSAUR: &str = names::RAPTOR_COMPANION;
const STONE: &str = names::MIND_STONE;
const RING: &str = names::SOL_RING;
const WALL: &str = names::WALL_OF_OMENS;
/// A creature that costs {0}: with it in hand, player 0 has priority when nothing else can be cast.
const THOPTER: &str = names::ORNITHOPTER;
const DISENCHANT: &str = names::DISENCHANT;

/// Whether player 0 is offered a cast of `card` from their graveyard.
const fn castable(card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Graveyard,
        card,
        available,
    })
}

/// Whether the permanent named `card` of `player` is a Wall.
const fn is_wall(player: Player, card: &'static str, has: bool) -> Action {
    Action::assert(Assertion::Subtype {
        player: player.seat(),
        card,
        subtype: Subtype::Wall,
        has,
    })
}

/// Player 0 casts `card` from their graveyard with the retrace it is given.
const fn retraces(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::NONE.with_retrace(),
    }
}

/// "Merfolk and Druid cards in your graveyard have retrace."
pub const RETRACE_FOR_TYPES: &[Scenario] =
    &[
        Scenario::new("a Merfolk and a Druid card are retraced and a Bear card is not")
            .interaction(&[MERFOLK, DRUID])
            .battlefield(P0, &[HISTORIAN, ISLAND, FOREST, FOREST])
            .hand(P0, &[PLAINS, PLAINS])
            .graveyard(P0, &[MERFOLK, DRUID, BEARS])
            .graveyard(P1, &[MERFOLK])
            .actions(&[
                castable(BEARS, false),
                retraces(MERFOLK),
                Resolve,
                ME.controls(MERFOLK, 1),
                ME.has(Zone::Graveyard, PLAINS, 1),
                retraces(DRUID),
                Resolve,
                ME.controls(DRUID, 1),
                ME.has(Zone::Graveyard, PLAINS, 2),
                ME.has_cards(Zone::Hand, 0),
            ]),
    ];

/// "You may cast this card from your graveyard as long as you control three or more tapped Pirates
/// and/or Vehicles."
pub const THREE_TAPPED: &[Scenario] = &[
    Scenario::new(
        "two tapped Pirates and a tapped Vehicle let the card be cast from the graveyard",
    )
    .interaction(&[PIRATE, VEHICLE])
    .battlefield(P0, &[ISLAND; 4])
    .permanents(
        P0,
        &[
            Permanent::new(PIRATE).tapped(),
            Permanent::new(PIRATE).tapped(),
            Permanent::new(VEHICLE).tapped(),
        ],
    )
    .graveyard(P0, &[INDOMITABLE])
    .actions(&[
        ME.casts(INDOMITABLE),
        Resolve,
        ME.controls(INDOMITABLE, 1),
        ME.tapped(ISLAND, 4),
    ]),
    // An untapped Vehicle, a tapped Bear and another player's tapped Pirate count for nothing.
    Scenario::new("two tapped Pirates among other permanents are too few")
        .interaction(&[PIRATE, VEHICLE])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, VEHICLE])
        .permanents(
            P0,
            &[
                Permanent::new(PIRATE).tapped(),
                Permanent::new(PIRATE).tapped(),
                Permanent::new(BEARS).tapped(),
            ],
        )
        .permanents(P1, &[Permanent::new(PIRATE).tapped()])
        .graveyard(P0, &[INDOMITABLE])
        .hand(P0, &[THOPTER])
        .actions(&[castable(INDOMITABLE, false)]),
];

/// "Each Dinosaur card in your graveyard has escape."
pub const ESCAPE_FOR_DINOSAURS: &[Scenario] = &[
    Scenario::new("a Dinosaur card escapes by exiling the three other cards in the graveyard")
        .interaction(&[DINOSAUR])
        .battlefield(P0, &[PLAINS, PLAINS])
        .permanents(P0, &[Permanent::new(WELCOME).transformed()])
        .graveyard(P0, &[DINOSAUR, BEARS, BEARS, BEARS])
        .actions(&[
            castable(BEARS, false),
            ME.escapes(DINOSAUR),
            Resolve,
            ME.controls(DINOSAUR, 1),
            ME.has(Zone::Exile, BEARS, 3),
            ME.has_cards(Zone::Graveyard, 0),
        ]),
    Scenario::new("the Dinosaur card cast is not one of the three other cards")
        .interaction(&[DINOSAUR])
        .battlefield(P0, &[PLAINS, PLAINS])
        .permanents(P0, &[Permanent::new(WELCOME).transformed()])
        .graveyard(P0, &[DINOSAUR, BEARS, BEARS])
        .hand(P0, &[THOPTER])
        .actions(&[castable(DINOSAUR, false)]),
];

/// The Saga's three chapters.
pub const SAGA: &[Scenario] = &[
    Scenario::new("an artifact is a 0/4 Wall until its opponent destroys the Saga")
        .interaction(&[STONE, DISENCHANT])
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .hand(P0, &[WELCOME])
        .battlefield(P1, &[STONE, PLAINS, PLAINS])
        .hand(P1, &[DISENCHANT])
        .actions(&[
            ME.casts(WELCOME),
            Resolve,
            ME.target_count(1),
            Resolve,
            is_wall(THEM, STONE, true),
            THEM.pt(STONE, 0, 4),
            ME.passes(),
            THEM.casts(DISENCHANT),
            THEM.targets(WELCOME),
            ME.has(Zone::Graveyard, WELCOME, 1),
            is_wall(THEM, STONE, false),
        ]),
    // Player 0's own Wall is destroyed with the opponent's.
    Scenario::new("the third chapter destroys all Walls and returns the Saga as a land")
        .interaction(&[WALL])
        .permanents(
            P0,
            &[Permanent::new(WELCOME).counters(CounterKind::Lore, 2)],
        )
        .battlefield(P0, &[WALL])
        .battlefield(P1, &[WALL, BEARS])
        .library(P0, &[PLAINS; 3])
        .at(1, P0, TurnStep::Upkeep)
        .actions(&[
            advance_to(1, TurnStep::PrecombatMain),
            Resolve,
            ME.has(Zone::Graveyard, WALL, 1),
            THEM.has(Zone::Graveyard, WALL, 1),
            THEM.controls(BEARS, 1),
            ME.controls(PARK, 1),
        ]),
    // "For each opponent, up to one": of the two opponents only one is chosen from.
    Scenario::new("an artifact of one opponent of two becomes a Wall")
        .seats(3)
        .interaction(&[STONE, RING])
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .hand(P0, &[WELCOME])
        .battlefield(P1, &[STONE])
        .battlefield(P2, &[RING])
        .actions(&[
            ME.casts(WELCOME),
            Resolve,
            ME.target_count(1),
            ME.targets(STONE),
            Resolve,
            is_wall(Player(P1), STONE, true),
            is_wall(Player(P2), RING, false),
        ]),
];

/// This module's scenarios by the card that has the ability.
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (HISTORIAN, RETRACE_FOR_TYPES),
    (INDOMITABLE, THREE_TAPPED),
    (WELCOME, ESCAPE_FOR_DINOSAURS),
    (WELCOME, SAGA),
];
