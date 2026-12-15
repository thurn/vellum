// Generated from the card store by `just card header`: notes go below the end marker.
//! Jacked Rabbit {X}{1}{W}
//! Creature — Rabbit Warrior, 1/2
//!
//! Ravenous (This creature enters with X +1/+1 counters on it. If X is 5 or more, draw a card when
//! it enters.)
//! Whenever this creature attacks, create a number of 1/1 white Rabbit creature tokens equal to
//! this creature's power.
// End of the generated card header.

use crate::prelude::*;
use crate::tokens::RABBIT;

pub static CARD: CardDef = Printed::JackedRabbit
    .abilities(&[
        Ability::RAVENOUS[0],
        Ability::RAVENOUS[1],
        whenever_attacks(&create_tokens_arriving(
            you(),
            &RABBIT,
            Amount::Power(Objects::This),
            Arrival::NONE,
        )),
    ])
    .card()
    .creating(&[&RABBIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::RABBIT_TOKEN;

    const JACKED: &str = Card::JackedRabbit;
    const PLAINS: &[&str] = &[Card::Plains; 4];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Jacked Rabbit enters as a 3/4 and attacks for three Rabbits")
            .hand(P0, &[JACKED])
            .battlefield(P0, PLAINS)
            .actions(&[
                ME.casts(JACKED),
                ME.x(2),
                Resolve,
                ME.counters(JACKED, CounterKind::PlusOne, 2),
                ME.pt(JACKED, 3, 4),
                stack(0),
                ME.has_cards(Zone::Hand, 0),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(JACKED),
                Resolve,
                ME.controls(RABBIT_TOKEN, 3),
                ME.token_pt(RABBIT_TOKEN, 1, 1),
                ME.colored(Zone::Battlefield, RABBIT_TOKEN, Colors::WHITE),
                ME.has_subtype(RABBIT_TOKEN, Subtype::Rabbit, true),
            ]),
        Scenario::new(
            "Jacked Rabbit already has its counters when Irreverent Gremlin checks its power",
        )
        .interaction(&[Card::IrreverentGremlin])
        .hand(P0, &[JACKED])
        .battlefield(P0, PLAINS)
        .permanents(P0, &[Permanent::new(Card::IrreverentGremlin)])
        .actions(&[
            ME.casts(JACKED),
            ME.x(2),
            Resolve,
            ME.pt(JACKED, 3, 4),
            stack(0),
        ]),
        Scenario::new("Jacked Rabbit draws a card when cast for X equal to five")
            .hand(P0, &[JACKED])
            .battlefield(P0, &[Card::Plains; 7])
            .library(P0, &[Card::Island, Card::Plains])
            .actions(&[
                ME.casts(JACKED),
                ME.x(5),
                Resolve,
                ME.counters(JACKED, CounterKind::PlusOne, 5),
                stack(1),
                Resolve,
                ME.has(Zone::Hand, Card::Island, 1),
            ]),
        Scenario::new("Jacked Rabbit makes tokens using its last known power")
            .interaction(&[Card::GetLost])
            .hand(P0, &[JACKED])
            .battlefield(P0, PLAINS)
            .hand(P1, &[Card::GetLost])
            .battlefield(P1, &[Card::Plains; 2])
            .actions(&[
                ME.casts(JACKED),
                ME.x(2),
                Resolve,
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(JACKED),
                THEM.casts(Card::GetLost),
                Resolve,
                ME.has(Zone::Graveyard, JACKED, 1),
                ME.controls(RABBIT_TOKEN, 3),
            ]),
        Scenario::new("A token copy of Jacked Rabbit enters without counters or a draw")
            .interaction(&[Card::KikiJikiMirrorBreaker])
            .hand(P0, &[JACKED])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::KikiJikiMirrorBreaker,
                ],
            )
            .library(P0, &[Card::Island, Card::Forest])
            .actions(&[
                ME.casts(JACKED),
                ME.x(5),
                Resolve,
                Resolve,
                ME.activates(Card::KikiJikiMirrorBreaker, 0),
                Resolve,
                ME.controls(JACKED, 2),
                ME.token_pt(JACKED, 1, 2),
                stack(0),
                ME.has(Zone::Hand, Card::Island, 1),
                ME.has(Zone::Hand, Card::Forest, 0),
            ]),
        Scenario::new("A copy of the Jacked Rabbit spell keeps X")
            .interaction(&[Card::DoubleMajor])
            .hand(P0, &[JACKED, Card::DoubleMajor])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Forest,
                    Card::Island,
                ],
            )
            .library(P0, &[Card::Mountain, Card::Swamp, Card::Plains])
            .actions(&[
                ME.casts(JACKED),
                ME.x(5),
                ME.casts(Card::DoubleMajor),
                Resolve,
                Resolve,
                ME.token_pt(JACKED, 6, 7),
                Resolve,
                ME.has(Zone::Hand, Card::Mountain, 1),
                Resolve,
                Resolve,
                ME.has(Zone::Hand, Card::Swamp, 1),
            ]),
        Scenario::new("Doubling the counters doesn't change Jacked Rabbit's ravenous X")
            .interaction(&[Card::DoublingSeason])
            .hand(P0, &[JACKED])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::DoublingSeason,
                ],
            )
            .actions(&[
                ME.casts(JACKED),
                ME.x(3),
                Resolve,
                ME.counters(JACKED, CounterKind::PlusOne, 6),
                stack(0),
                ME.has_cards(Zone::Hand, 0),
            ]),
    ];
}
