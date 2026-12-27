// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Deal {2}{B}
//! Sorcery
//!
//! Each player discards all the cards in their hand, then draws that many cards minus one.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkDeal
    .abilities(&[Ability::spell().effect(&sequence(&[
        discard_cards(hand_of(&each_player())),
        for_each_player(
            each_player(),
            &Effect::Draw {
                player: Players::ThatPlayer,
                count: Amount::Difference(
                    &Amount::DiscardedThisWayBy(Players::ThatPlayer),
                    &Amount::Fixed(1),
                ),
            },
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "A player who discards four draws three, and one who discards one draws none",
        )
        .battlefield(P0, &[Card::Swamp; 3])
        .hand(
            P0,
            &[
                Card::DarkDeal,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
            ],
        )
        .hand(P1, &[Card::Plains])
        .library(P0, &[Card::Island; 4])
        .library(P1, &[Card::Island; 4])
        .actions(&[
            ME.casts(Card::DarkDeal),
            Resolve,
            ME.has(Zone::Hand, Card::Island, 3),
            ME.has(Zone::Graveyard, Card::Plains, 4),
            THEM.has_cards(Zone::Hand, 0),
            THEM.has(Zone::Graveyard, Card::Plains, 1),
        ]),
        Scenario::new("Discards that a replacement effect exiles still count toward the draw")
            .battlefield(P0, &[Card::Swamp; 3])
            .battlefield(P1, &[Card::RestInPeace])
            .hand(P0, &[Card::DarkDeal])
            .hand(
                P1,
                &[Card::Plains, Card::Plains, Card::Plains, Card::Plains],
            )
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Island; 4])
            .interaction(&[Card::RestInPeace])
            .actions(&[
                ME.casts(Card::DarkDeal),
                Resolve,
                ME.has_cards(Zone::Hand, 0),
                THEM.has(Zone::Exile, Card::Plains, 4),
                THEM.has(Zone::Hand, Card::Island, 3),
            ]),
        Scenario::new("Thought Reflection doubles the draw of one fewer than were discarded")
            .battlefield(P0, &[Card::Swamp; 3])
            .battlefield(P1, &[Card::ThoughtReflection])
            .hand(P0, &[Card::DarkDeal, Card::Plains])
            .hand(P1, &[Card::Plains, Card::Plains])
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Island; 4])
            .interaction(&[Card::ThoughtReflection])
            .actions(&[
                ME.casts(Card::DarkDeal),
                Resolve,
                ME.has_cards(Zone::Hand, 0),
                THEM.has(Zone::Hand, Card::Island, 2),
            ]),
    ];
}
