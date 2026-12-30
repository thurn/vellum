//! Scenarios for a keyword that only the first matching spell of a turn has: convoke
//! ([CR 702.51a]), casualty ([CR 702.153a]) and demonstrate ([CR 702.144a]), each counting the
//! spells cast before the permanent that gives it arrived and those that were countered.
//!
//! [CR 702.51a]: https://yawgatog.com/resources/magic-rules/#R70251a
//! [CR 702.144a]: https://yawgatog.com/resources/magic-rules/#R702144a
//! [CR 702.153a]: https://yawgatog.com/resources/magic-rules/#R702153a

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{Action, Assertion, ME, Player, Resolve, THEM, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::{names, props};

const ASHAD: &str = names::ASHAD_THE_LONE_CYBERMAN;
const PERI: &str = names::PERI_BROWN;
const DOCTOR: &str = names::THE_TWELFTH_DOCTOR;
const BEARS: &str = props::GREEN_CREATURE.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const COUNTERSPELL: &str = names::COUNTERSPELL;
const STONE: &str = names::MIND_STONE;
const SCEPTER: &str = names::ISOCHRON_SCEPTER;
const THINK: &str = names::THINK_TWICE;
const ISLAND: &str = names::ISLAND;

/// The Ornithopter cast before Ashad arrived was the first nonlegendary artifact spell of the turn.
const CASUALTY_COUNTS_EARLIER_CASTS: &[Scenario] = &[Scenario::new(
    "a matching spell cast before the permanent arrived was the first of the turn",
)
.battlefield(
    P0,
    &[
        BEARS,
        ISLAND,
        names::SWAMP,
        names::MOUNTAIN,
        names::MOUNTAIN,
    ],
)
.hand(P0, &[THOPTER, ASHAD, THOPTER])
.actions(&[
    ME.casts(THOPTER),
    Resolve,
    ME.casts(ASHAD),
    Resolve,
    ME.casts(THOPTER),
    stack(1),
    Resolve,
    ME.controls(THOPTER, 2),
    ME.controls(BEARS, 1),
    ME.counters(ASHAD, CounterKind::PlusOne, 0),
])];

/// A countered spell was cast all the same.
const CONVOKE_COUNTS_COUNTERED_CASTS: &[Scenario] =
    &[
        Scenario::new("a countered historic spell was the first of the turn")
            .interaction(&[STONE])
            .battlefield(P0, &[PERI, BEARS])
            .battlefield(P1, &[ISLAND, ISLAND])
            // The land keeps a play open, so that the turn does not move on by itself.
            .hand(P0, &[THOPTER, STONE, ISLAND])
            .hand(P1, &[COUNTERSPELL])
            .actions(&[
                ME.casts(THOPTER),
                THEM.casts(COUNTERSPELL),
                ME.has(Zone::Graveyard, THOPTER, 1),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Hand,
                    card: STONE,
                    available: false,
                }),
            ]),
    ];

/// A copy of a card that is cast is a spell cast from outside the hand, and casting it copies
/// no spell. Demonstrate then copies it, once for each player.
const DEMONSTRATE_ON_A_CAST_COPY: &[Scenario] =
    &[
        Scenario::new("a cast copy of a card is the first spell from outside the hand")
            .interaction(&[SCEPTER, THINK])
            .battlefield(P0, &[DOCTOR, ISLAND, ISLAND, ISLAND, ISLAND])
            .hand(P0, &[SCEPTER, THINK])
            .library(P0, &[ISLAND; 4])
            .library(P1, &[ISLAND; 3])
            .actions(&[
                ME.casts(SCEPTER),
                stack(1),
                Resolve,
                Resolve,
                ME.yes(),
                ME.activates(SCEPTER, 1),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, THINK),
                stack(2),
                Resolve,
                ME.yes(),
                stack(4),
                Resolve,
                ME.counters(DOCTOR, CounterKind::PlusOne, 1),
                Resolve,
                Resolve,
                Resolve,
                ME.has_cards(Zone::Hand, 2),
                THEM.has_cards(Zone::Hand, 1),
            ]),
    ];

/// With two opponents, the one that the spell's controller chooses copies it too, and the other
/// does not. A commander cast from the command zone is cast from outside the hand.
const DEMONSTRATE_WITH_TWO_OPPONENTS: &[Scenario] = &[
    POD.titled("one of two opponents copies the first spell from outside the hand")
        .interaction(&[THINK, ADELINE, URZA, REKI])
        .battlefield(P0, &[DOCTOR, ISLAND, ISLAND, ISLAND])
        .graveyard(P0, &[THINK])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 3])
        .library(P2, &[ISLAND; 3])
        .actions(&[
            Action::Cast {
                player: P0,
                card: THINK,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            ME.yes(),
            ME.chooses_player(Player(P2)),
            stack(4),
            Resolve,
            ME.counters(DOCTOR, CounterKind::PlusOne, 1),
            Resolve,
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            THEM.has_cards(Zone::Hand, 0),
            Player(P2).has_cards(Zone::Hand, 1),
        ]),
    POD.titled("a commander cast from the command zone is the first spell from outside the hand")
        .interaction(&[ADELINE, URZA, REKI])
        .battlefield(P0, &[DOCTOR, names::PLAINS, names::PLAINS, names::PLAINS])
        .actions(&[
            ME.casts(ADELINE),
            stack(2),
            Resolve,
            ME.no(),
            Resolve,
            ME.controls(ADELINE, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ASHAD, CASUALTY_COUNTS_EARLIER_CASTS),
    (PERI, CONVOKE_COUNTS_COUNTERED_CASTS),
    (DOCTOR, DEMONSTRATE_ON_A_CAST_COPY),
    (DOCTOR, DEMONSTRATE_WITH_TWO_OPPONENTS),
];
