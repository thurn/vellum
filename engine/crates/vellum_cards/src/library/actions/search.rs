//! Search ([CR 701.23](https://yawgatog.com/resources/magic-rules/#R70123)).

use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, stack};

use crate::{names, props};

const WINDS: &str = names::WINDS_OF_ABANDON;
const JUMPER: &str = names::CLAIM_JUMPER;

/// A player searching a hidden zone may find nothing though a card of the kind is there
/// ([CR 701.23b](https://yawgatog.com/resources/magic-rules/#R70123b)): "that player isn't
/// required to find some or all of those cards even if they're present in that zone." The
/// player whose creature was exiled searches, finds no basic land and puts none onto the
/// battlefield; their library still holds its three cards.
pub const SCENARIOS: &[Scenario] =
    &[
        Scenario::new("A player searching for a basic land card finds none though one is there")
            .permanents(
                P0,
                &[Permanent::new(names::PLAINS), Permanent::new(names::PLAINS)],
            )
            .hand(P0, &[WINDS, names::PLAINS])
            .permanents(P1, &[Permanent::new(props::FLIER.card)])
            .library(P1, &[names::TUNDRA, names::PLAINS, names::ISLAND])
            .actions(&[
                Action::cast(P0, WINDS),
                Action::Resolve,
                Action::answer(P1, DecisionKind::ChooseUpTo, Pick::Done),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(props::FLIER.card),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: names::PLAINS,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Library,
                    card: None,
                    count: 3,
                }),
            ]),
    ];

/// A successful search reveals the chosen card before moving it to hand. The session
/// tests replay the cast and search one step at a time.
pub const FIND_AND_REVEAL: &[Scenario] = &[Scenario::new("Trinket Mage finds Portable Hole")
    .hand(P0, &[names::TRINKET_MAGE])
    .battlefield(P0, &[names::ISLAND; 3])
    .library(
        P0,
        &[
            names::ISLAND,
            props::ARTIFACT.card,
            names::OUST,
            names::PLAINS,
        ],
    )
    .library(P1, &[names::PLAINS])
    .actions(&[
        ME.casts(names::TRINKET_MAGE),
        Resolve,
        Resolve,
        ME.yes(),
        // Finding nothing or the Hole.
        ME.deciding(DecisionKind::ChooseUpTo, 2),
        ME.picks_up_to(names::PORTABLE_HOLE),
        ME.has(Zone::Hand, names::PORTABLE_HOLE, 1),
        ME.has_cards(Zone::Library, 3),
    ])];

/// Accepting the enters trigger's search still lets the player find no Swamp.
pub const TRIGGERED_SEARCH: &[Scenario] =
    &[
        Scenario::new("Liliana's Shade searches for a Swamp and finds none though one is there")
            .hand(P0, &[names::LILIANAS_SHADE])
            .battlefield(P0, &[names::SWAMP; 4])
            .library(P0, &[names::SWAMP, names::ISLAND])
            .actions(&[
                ME.casts(names::LILIANAS_SHADE),
                Resolve,
                Resolve,
                ME.yes(),
                ME.done_picking(),
                ME.has(Zone::Hand, names::SWAMP, 0),
                ME.has(Zone::Library, names::SWAMP, 1),
            ]),
    ];

const HORIZON: &str = names::REACH_THE_HORIZON;

/// "Up to two basic land cards and/or Town cards with different names": the second card found
/// shares no name with the first ([CR 201.2b]), and one card may be found alone
/// (see CR 701.23b).
///
/// [CR 201.2b]: https://yawgatog.com/resources/magic-rules/#R2012b
pub const DIFFERENT_NAMES: &[Scenario] = &[
    Scenario::new("Reach the Horizon finds a basic land and a Town with different names")
        .interaction(&[names::ADVENTURERS_INN])
        .hand(P0, &[HORIZON])
        .battlefield(P0, &[names::FOREST; 4])
        .library(
            P0,
            &[
                names::PLAINS,
                names::PLAINS,
                names::ADVENTURERS_INN,
                props::NONBASIC_LAND.card,
            ],
        )
        .actions(&[
            ME.casts(HORIZON),
            Resolve,
            ME.picks_up_to(names::PLAINS),
            ME.picks_up_to(names::ADVENTURERS_INN),
            ME.tapped(names::PLAINS, 1),
            ME.tapped(names::ADVENTURERS_INN, 1),
            ME.has_cards(Zone::Library, 2),
        ]),
    Scenario::new("Reach the Horizon finds one of two lands with one name")
        .hand(P0, &[HORIZON])
        .battlefield(P0, &[names::FOREST; 4])
        .library(P0, &[names::PLAINS, names::PLAINS, names::PLAINS])
        .actions(&[
            ME.casts(HORIZON),
            Resolve,
            ME.picks_up_to(names::PLAINS),
            ME.controls(names::PLAINS, 1),
            ME.has_cards(Zone::Library, 2),
        ]),
];

/// "You may search your library for a Plains card and put it onto the battlefield tapped. Then if
/// an opponent controls more lands than you, repeat this process once. If you search your library
/// this way, shuffle." The lands are compared again after the first Plains, with each opponent
/// alone.
pub const REPEATED_ONCE: &[Scenario] = &[
    Scenario::new("Claim Jumper finds a second Plains while an opponent is still ahead")
        .battlefield(P0, &[names::PLAINS; 3])
        .battlefield(P1, &[names::ISLAND; 5])
        .hand(P0, &[JUMPER])
        .library(
            P0,
            &[names::PLAINS, names::PLAINS, names::PLAINS, names::ISLAND],
        )
        .actions(&[
            ME.casts(JUMPER),
            Resolve,
            Resolve,
            ME.yes(),
            ME.picks_up_to(names::PLAINS),
            ME.yes(),
            ME.picks_up_to(names::PLAINS),
            ME.controls(names::PLAINS, 5),
            ME.tapped(names::PLAINS, 5),
            ME.has_cards(Zone::Library, 2),
        ]),
    Scenario::new("Claim Jumper stops after one Plains when no opponent is still ahead")
        .battlefield(P0, &[names::PLAINS; 3])
        .battlefield(P1, &[names::ISLAND; 4])
        .hand(P0, &[JUMPER])
        .library(
            P0,
            &[names::PLAINS, names::PLAINS, names::PLAINS, names::ISLAND],
        )
        .actions(&[
            ME.casts(JUMPER),
            Resolve,
            Resolve,
            ME.yes(),
            ME.picks_up_to(names::PLAINS),
            ME.controls(names::PLAINS, 4),
            ME.has_cards(Zone::Library, 3),
        ]),
    Scenario::new("Claim Jumper finds nothing and may search again")
        .battlefield(P0, &[names::PLAINS; 3])
        .battlefield(P1, &[names::ISLAND; 4])
        .hand(P0, &[JUMPER])
        .library(P0, &[names::PLAINS, names::PLAINS, names::ISLAND])
        .actions(&[
            ME.casts(JUMPER),
            Resolve,
            Resolve,
            ME.yes(),
            ME.done_picking(),
            ME.yes(),
            ME.picks_up_to(names::PLAINS),
            ME.controls(names::PLAINS, 4),
        ]),
    Scenario::new("Claim Jumper doesn't trigger when no opponent controls more lands")
        .battlefield(P0, &[names::PLAINS; 3])
        .battlefield(P1, &[names::ISLAND; 3])
        .hand(P0, &[JUMPER])
        .library(P0, &[names::PLAINS, names::PLAINS])
        .actions(&[ME.casts(JUMPER), Resolve, ME.controls(JUMPER, 1), stack(0)]),
    Scenario::new("Claim Jumper compares lands with each opponent alone")
        .seats(3)
        .battlefield(P0, &[names::PLAINS; 3])
        .battlefield(P1, &[names::ISLAND; 2])
        .battlefield(P2, &[names::ISLAND; 2])
        .hand(P0, &[JUMPER])
        .library(P0, &[names::PLAINS, names::PLAINS])
        .actions(&[ME.casts(JUMPER), Resolve, ME.controls(JUMPER, 1), stack(0)]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::TRINKET_MAGE, FIND_AND_REVEAL),
    (names::WINDS_OF_ABANDON, SCENARIOS),
    (names::LILIANAS_SHADE, TRIGGERED_SEARCH),
    (HORIZON, DIFFERENT_NAMES),
    (JUMPER, REPEATED_ONCE),
];
