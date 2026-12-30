// Generated from the card store by `just card header`: notes go below the end marker.
//! Flux {2}{U}
//! Sorcery
//!
//! Each player discards any number of cards, then draws that many cards.
//! Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Flux
    .abilities(&[Ability::spell().effect(&sequence(&[
        discard_up_to(each_player(), u8::MAX),
        for_each_player(
            each_player(),
            &Effect::Draw {
                player: Players::ThatPlayer,
                count: Amount::DiscardedThisWayBy(Players::ThatPlayer),
            },
        ),
        draw(you(), 1),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Each player draws what they discarded, and only you draw one more")
            .battlefield(P0, &[Card::Island, Card::Island, Card::Island])
            .hand(P0, &[Card::Flux, Card::Plains, Card::Plains])
            .hand(P1, &[Card::Plains, Card::Plains, Card::Plains])
            .library(P0, &[Card::Forest; 4])
            .library(P1, &[Card::Forest; 4])
            .actions(&[
                ME.casts(Card::Flux),
                Resolve,
                ME.picks_up_to(Card::Plains),
                ME.done_picking(),
                THEM.picks_up_to(Card::Plains),
                THEM.picks_up_to(Card::Plains),
                THEM.done_picking(),
                ME.has_cards(Zone::Hand, 3),
                ME.has(Zone::Hand, Card::Forest, 2),
                THEM.has_cards(Zone::Hand, 3),
                THEM.has(Zone::Hand, Card::Forest, 2),
            ]),
        Scenario::new("Discarding nothing still draws your one card")
            .battlefield(P0, &[Card::Island, Card::Island, Card::Island])
            .hand(P0, &[Card::Flux, Card::Plains])
            .hand(P1, &[Card::Plains])
            .library(P0, &[Card::Forest; 2])
            .actions(&[
                ME.casts(Card::Flux),
                Resolve,
                ME.done_picking(),
                THEM.done_picking(),
                ME.has_cards(Zone::Hand, 2),
                THEM.has_cards(Zone::Hand, 1),
            ]),
    ];
}
