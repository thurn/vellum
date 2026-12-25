//! Excess damage that goes on to a controller, a reveal until a counted number of cards, a
//! found card entering under another player's control, piles an opponent separates, lands that
//! enter tapped after the other cards, and a toughness last known from the battlefield.

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use super::piles::takes_face_down;
use crate::names;

const SANCTION: &str = names::GANDALFS_SANCTION;
const SOUTH: &str = names::THE_RING_GOES_SOUTH;
const SMEAGOL: &str = names::SMEAGOL_HELPFUL_GUIDE;
const RANSOM: &str = names::SAURONS_RANSOM;
const HEW: &str = names::HEW_THE_ENTWOOD;
const RIDERS: &str = names::RIDERS_OF_THE_MARK;

const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const BOLT: &str = names::LIGHTNING_BOLT;
/// A 2/2 legendary creature with no abilities.
const HOUND: &str = names::ISAMARU_HOUND_OF_KONDA;
const SOLDIER: &str = "Human Soldier Token";

/// Three instants and sorceries make X 3: 2 damage is lethal to the Bears, and 1 is excess.
const EXCESS: &[Scenario] =
    &[
        Scenario::new("Gandalf's Sanction deals the excess to the creature's controller")
            .interaction(&[BOLT, names::DIVINATION])
            .battlefield(P0, &[names::ISLAND, names::MOUNTAIN, names::MOUNTAIN])
            .battlefield(P1, &[BEARS])
            .hand(P0, &[SANCTION])
            .graveyard(P0, &[BOLT, BOLT, names::DIVINATION])
            .actions(&[
                ME.casts(SANCTION),
                Resolve,
                THEM.has(Zone::Graveyard, BEARS, 1),
                THEM.life(19),
                ME.life(20),
            ]),
    ];

const COUNTED: &[Scenario] =
    &[
        Scenario::new(
            "The Ring Goes South reveals until it has a land for each legendary creature",
        )
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                HOUND,
            ],
        )
        .hand(P0, &[SOUTH])
        .library(P0, &[BEARS, names::ISLAND, GIANT, names::SWAMP])
        .actions(&[
            ME.casts(SOUTH),
            Resolve,
            ME.controls(names::ISLAND, 1),
            ME.tapped(names::ISLAND, 1),
            ME.controls(names::SWAMP, 0),
            ME.library_top(&[GIANT, names::SWAMP]),
        ]),
    ];

const UNDER_YOURS: &[Scenario] = &[
    // The Ring Goes South tempts, and Sméagol is its player's only legendary creature.
    Scenario::new("Sméagol's temptation puts an opponent's land onto the battlefield tapped")
        .interaction(&[SOUTH])
        .battlefield(
            P0,
            &[
                SMEAGOL,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .hand(P0, &[SOUTH])
        .library(P0, &[names::SWAMP])
        .library(P1, &[GIANT, names::ISLAND, names::SWAMP])
        .actions(&[
            ME.casts(SOUTH),
            Resolve,
            Resolve,
            ME.controls(names::ISLAND, 1),
            ME.tapped(names::ISLAND, 1),
            THEM.has(Zone::Graveyard, GIANT, 1),
            THEM.library_top(&[names::SWAMP]),
        ]),
];

const SEPARATED: &[Scenario] = &[Scenario::new(
    "Sauron's Ransom puts the pile you choose of an opponent's two into your hand",
)
.interaction(&[BOLT])
.battlefield(P0, &[names::ISLAND, names::SWAMP, names::SWAMP])
.hand(P0, &[RANSOM])
.library(P0, &[BEARS, GIANT, names::ISLAND, BOLT, names::SWAMP])
.actions(&[
    ME.casts(RANSOM),
    Resolve,
    THEM.picks_up_to(BEARS),
    THEM.done_picking(),
    takes_face_down(ME),
    ME.has(Zone::Hand, BEARS, 1),
    ME.has_cards(Zone::Hand, 1),
    ME.has(Zone::Graveyard, GIANT, 1),
    ME.has(Zone::Graveyard, BOLT, 1),
    ME.has(Zone::Graveyard, names::ISLAND, 1),
    ME.library_top(&[names::SWAMP]),
])];

const LANDS_TAPPED: &[Scenario] =
    &[
        Scenario::new("Hew the Entwood puts the artifacts in untapped and the lands tapped")
            .interaction(&[names::SOL_RING])
            .battlefield(P0, &[names::MOUNTAIN; 5])
            .hand(P0, &[HEW])
            .library(P0, &[names::SOL_RING, names::FOREST, BEARS, names::ISLAND])
            .actions(&[
                ME.casts(HEW),
                Resolve,
                ME.picks_up_to(names::MOUNTAIN),
                ME.picks_up_to(names::MOUNTAIN),
                ME.picks_up_to(names::MOUNTAIN),
                ME.done_picking(),
                ME.picks_up_to(names::SOL_RING),
                ME.picks_up_to(names::FOREST),
                ME.controls(names::SOL_RING, 1),
                ME.tapped(names::SOL_RING, 0),
                ME.tapped(names::FOREST, 1),
                ME.controls(names::MOUNTAIN, 2),
                ME.library_top(&[names::ISLAND, BEARS]),
            ]),
    ];

/// Riders of the Mark has 4 toughness, read once it is back in its owner's hand.
const LAST_TOUGHNESS: &[Scenario] =
    &[
        Scenario::new("Riders of the Mark returns and leaves a Soldier for each toughness it had")
            .battlefield(P0, &[RIDERS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(RIDERS),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has(Zone::Hand, RIDERS, 1),
                ME.controls(SOLDIER, 4),
            ]),
    ];

/// The scenarios of the cards whose clauses these are.
pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SANCTION, EXCESS),
    (SOUTH, COUNTED),
    (SMEAGOL, UNDER_YOURS),
    (RANSOM, SEPARATED),
    (HEW, LANDS_TAPPED),
    (RIDERS, LAST_TOUGHNESS),
];
