// Generated from the card store by `just card header`: notes go below the end marker.
//! Hostile Negotiations {3}{B}
//! Instant
//!
//! Exile the top three cards of your library in a face-down pile, then exile the top three cards of
//! your library in another face-down pile. Look at the cards in each pile, then turn a pile of your
//! choice face up. An opponent chooses one of those piles. Put that pile into your hand and the
//! other into your graveyard. You lose 3 life.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HostileNegotiations
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(3),
            take: Taken::ExiledPiles {
                chooser: &Players::EachOpponent,
            },
            top: 0,
            top_optional: false,
            rest: LibraryRest::Graveyard,
        },
        lose_life(you(), 3),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::HostileNegotiations;
    const BASE: Scenario = Scenario::setup()
        .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp])
        .hand(P0, &[SPELL]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Hostile Negotiations: the opponent takes the face-down pile for you")
            .library(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .actions(&[
                ME.casts(SPELL),
                Resolve,
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                THEM.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.has_cards(Zone::Hand, 3),
                ME.has_cards(Zone::Graveyard, 4),
                ME.life(17),
            ]),
        BASE.titled("Hostile Negotiations: a short library leaves the second pile empty")
            .library(P0, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(SPELL),
                Resolve,
                Resolve,
                // Turns the empty pile up, so the other stays face down.
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                THEM.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.has(Zone::Hand, Card::Island, 2),
                ME.life(17),
            ]),
    ];
}
