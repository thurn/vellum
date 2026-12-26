//! Playing for ante ([CR 407](https://yawgatog.com/resources/magic-rules/#R407)).

use vellum_engine::Zone;
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM};

use crate::{names, props};

const ATTORNEY: &str = names::DEMONIC_ATTORNEY;
const BEARS: &str = props::GREEN_CREATURE.card;
const SWAMPS: &[&str] = &[names::SWAMP, names::SWAMP, names::SWAMP];

/// A player who casts the card from three Swamps, with two cards in their library.
const CAST: Scenario = Scenario::setup()
    .battlefield(P0, SWAMPS)
    .hand(P0, &[ATTORNEY])
    .library(P0, &[names::PLAINS, names::ISLAND]);

/// To ante an object "is to put that object into the ante zone from whichever zone it’s
/// currently in" ([CR 407.4](https://yawgatog.com/resources/magic-rules/#R4074)). Each card there
/// is still its owner's.
const ANTES: &[Scenario] = &[
    CAST.titled("Each player antes the top card of their library")
        .library(P1, &[BEARS, names::FOREST])
        .actions(&[
            ME.casts(ATTORNEY),
            Resolve,
            ME.has(Zone::Ante, names::PLAINS, 1),
            ME.has_cards(Zone::Ante, 1),
            ME.has_cards(Zone::Library, 1),
            THEM.has(Zone::Ante, BEARS, 1),
            THEM.has_cards(Zone::Ante, 1),
            THEM.has_cards(Zone::Library, 1),
            ME.has(Zone::Graveyard, ATTORNEY, 1),
        ]),
    CAST.titled("A player with an empty library antes nothing")
        .library(P1, &[])
        .actions(&[
            ME.casts(ATTORNEY),
            Resolve,
            ME.has(Zone::Ante, names::PLAINS, 1),
            THEM.has_cards(Zone::Ante, 0),
        ]),
    CAST.titled("Cards join those already in the ante zone")
        .ante(P0, &[names::MOUNTAIN])
        .ante(P1, &[BEARS])
        .library(P1, &[names::FOREST, names::FOREST])
        .actions(&[
            ME.has(Zone::Ante, names::MOUNTAIN, 1),
            THEM.has(Zone::Ante, BEARS, 1),
            ME.casts(ATTORNEY),
            Resolve,
            ME.has(Zone::Ante, names::MOUNTAIN, 1),
            ME.has(Zone::Ante, names::PLAINS, 1),
            THEM.has(Zone::Ante, BEARS, 1),
            THEM.has(Zone::Ante, names::FOREST, 1),
        ]),
    Scenario::new("Each of three players antes a card")
        .seats(3)
        .battlefield(P0, SWAMPS)
        .hand(P0, &[ATTORNEY])
        .library(P0, &[names::PLAINS, names::ISLAND])
        .library(P1, &[BEARS, names::FOREST])
        .library(P2, &[names::MOUNTAIN, names::FOREST])
        .actions(&[
            ME.casts(ATTORNEY),
            Resolve,
            ME.has(Zone::Ante, names::PLAINS, 1),
            THEM.has(Zone::Ante, BEARS, 1),
            Player(P2).has(Zone::Ante, names::MOUNTAIN, 1),
        ]),
];

const DARKPACT: &str = names::DARKPACT;
const TABLET: &str = names::BRONZE_TABLET;

/// "These are the only cards that can ... change a card’s owner"
/// ([CR 407.3](https://yawgatog.com/resources/magic-rules/#R4073)). A card changes owner where it
/// is, and goes to its new owner's zones from then on. "If the entire exchange can’t be completed,
/// no part of the exchange occurs"
/// ([CR 701.12a](https://yawgatog.com/resources/magic-rules/#R70112a)).
const EXCHANGES: &[Scenario] = &[
    Scenario::new("A card in the ante changes owner and places with a library's top card")
        .battlefield(P0, SWAMPS)
        .hand(P0, &[DARKPACT])
        .library(P0, &[names::PLAINS, names::ISLAND])
        .ante(P1, &[BEARS])
        .actions(&[
            ME.casts(DARKPACT),
            Resolve,
            ME.library_top(&[BEARS, names::ISLAND]),
            ME.has(Zone::Ante, names::PLAINS, 1),
            THEM.has_cards(Zone::Ante, 0),
        ]),
    Scenario::new("A card in the ante changes owner with no library card to exchange it with")
        .battlefield(P0, SWAMPS)
        .hand(P0, &[DARKPACT])
        .library(P0, &[])
        .ante(P1, &[BEARS])
        .actions(&[
            ME.casts(DARKPACT),
            Resolve,
            ME.has(Zone::Ante, BEARS, 1),
            ME.has_cards(Zone::Library, 0),
        ]),
];

/// Two players become the owners of each other's card, which stay in exile.
const TRADES: &[Scenario] = &[Scenario::new("Two exiled cards trade owners")
    .for_ante()
    .battlefield(
        P0,
        &[
            TABLET,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
        ],
    )
    .battlefield(P1, &[BEARS])
    .actions(&[
        ME.activates(TABLET, 2),
        Resolve,
        THEM.no(),
        ME.has(Zone::Exile, BEARS, 1),
        THEM.has(Zone::Exile, TABLET, 1),
    ])];

const EFREET: &str = names::TEMPEST_EFREET;
const FIENDS: &str = names::TIMMERIAN_FIENDS;

/// Two cards exchange owners and each goes to its new owner's zone, or neither changes: "if the
/// entire exchange can’t be completed, no part of the exchange occurs"
/// ([CR 701.12a](https://yawgatog.com/resources/magic-rules/#R70112a)).
const REVEALED: &[Scenario] = &[
    Scenario::new("A card in a hand exchanges owners with a sacrificed creature")
        .for_ante()
        .battlefield(P0, &[EFREET])
        .hand(P1, &[BEARS])
        .actions(&[
            ME.activates(EFREET, 1),
            Resolve,
            THEM.no(),
            ME.has(Zone::Hand, BEARS, 1),
            THEM.has(Zone::Graveyard, EFREET, 1),
            ME.has_cards(Zone::Graveyard, 0),
        ]),
    Scenario::new("A sacrificed creature keeps its owner with no card to exchange it for")
        .for_ante()
        .battlefield(P0, &[EFREET])
        .hand(P1, &[])
        .actions(&[
            ME.activates(EFREET, 1),
            Resolve,
            THEM.no(),
            ME.has(Zone::Graveyard, EFREET, 1),
            THEM.has_cards(Zone::Graveyard, 0),
        ]),
];

/// The same exchange with a permanent, which leaves the battlefield for its new owner's graveyard.
const PERMANENTS: &[Scenario] =
    &[
        Scenario::new("A permanent exchanges owners with a sacrificed creature")
            .for_ante()
            .battlefield(P0, &[FIENDS, names::SWAMP, names::SWAMP, names::SWAMP])
            .battlefield(P1, &[props::ARTIFACT.card])
            .actions(&[
                ME.activates(FIENDS, 1),
                Resolve,
                THEM.no(),
                ME.has(Zone::Graveyard, props::ARTIFACT.card, 1),
                THEM.has(Zone::Graveyard, FIENDS, 1),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ATTORNEY, ANTES),
    (DARKPACT, EXCHANGES),
    (TABLET, TRADES),
    (EFREET, REVEALED),
    (FIENDS, PERMANENTS),
];
