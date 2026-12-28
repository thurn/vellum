// Generated from the card store by `just card header`: notes go below the end marker.
//! Sift Through Sands {1}{U}{U}
//! Instant — Arcane
//!
//! Draw two cards, then discard a card.
//! If you've cast a spell named Peer Through Depths and a spell named Reach Through Mists this
//! turn, you may search your library for a card named The Unspeakable, put it onto the battlefield,
//! then shuffle.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const fn cast_this_turn(name: &'static Filter) -> Condition {
    Condition::Compare(
        Amount::Tally(
            Players::You,
            Tally::SpellsCastMatching(name),
            Span::ThisTurn,
        ),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )
}

const BOTH_WERE_CAST: Condition = Condition::All(&[
    cast_this_turn(&Filter::Named("Peer Through Depths")),
    cast_this_turn(&Filter::Named("Reach Through Mists")),
]);

pub static CARD: CardDef = Printed::SiftThroughSands
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        discard(you(), 1),
        if_then(
            BOTH_WERE_CAST,
            &may(
                you(),
                &search(
                    you(),
                    Filter::Named("The Unspeakable"),
                    Found::OntoBattlefield,
                ),
            ),
        ),
    ]))])
    .card();
#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SIFT: &str = Card::SiftThroughSands;
    const REACH: &str = Card::ReachThroughMists;
    const PEER: &str = Card::PeerThroughDepths;
    const PRIZE: &str = Card::TheUnspeakable;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Sift Through Sands fetches The Unspeakable after both named spells")
                .interaction(&[REACH, PEER, PRIZE])
                .hand(P0, &[REACH, PEER, SIFT])
                .battlefield(P0, &[Card::Island; 6])
                .library(
                    P0,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        PRIZE,
                    ],
                )
                .actions(&[
                    ME.casts(REACH),
                    Resolve,
                    ME.casts(PEER),
                    Resolve,
                    ME.casts(SIFT),
                    Resolve,
                    ME.yes(),
                    ME.picks_up_to(PRIZE),
                    ME.has(Zone::Battlefield, PRIZE, 1),
                ]),
        ];
}
