// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Excavation {2}{U}{B}
//! Instant
//!
//! Draw cards equal to the number of cards in your hand, then discard a card for each card drawn
//! this way.
//! Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal
//! it, put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncientExcavation
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: Amount::Count(&hand_of(&Players::You)),
            },
            Effect::Discard {
                player: you(),
                count: Amount::ThatMany,
            },
        ])),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ])),
        ),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Draws one card for each in hand, then discards as many")
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Island, Card::Island])
            .hand(P0, &[Card::AncientExcavation, Card::Plains, Card::Plains])
            .library(P0, &[Card::Forest, Card::Forest, Card::Forest])
            .actions(&[
                ME.casts(Card::AncientExcavation),
                Resolve,
                ME.picks(Card::Plains),
                ME.picks(Card::Plains),
                ME.has(Zone::Hand, Card::Forest, 2),
                ME.has(Zone::Graveyard, Card::Plains, 2),
            ]),
        Scenario::new("Only the cards actually drawn are discarded")
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Island, Card::Island])
            .hand(P0, &[Card::AncientExcavation, Card::Plains, Card::Plains])
            .library(P0, &[Card::Forest])
            .actions(&[
                ME.casts(Card::AncientExcavation),
                Resolve,
                ME.picks(Card::Forest),
                ME.has(Zone::Graveyard, Card::Forest, 1),
                ME.has(Zone::Hand, Card::Plains, 2),
                wins(THEM),
            ]),
        Scenario::new("An empty hand draws and discards nothing")
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Island, Card::Island])
            .hand(P0, &[Card::AncientExcavation])
            .actions(&[
                ME.casts(Card::AncientExcavation),
                Resolve,
                ME.has_cards(Zone::Hand, 0),
            ]),
    ];
}
