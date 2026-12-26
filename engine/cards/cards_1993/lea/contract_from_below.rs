// Generated from the card store by `just card header`: notes go below the end marker.
//! Contract from Below {B}
//! Sorcery
//!
//! Remove this card from your deck before playing if you're not playing for ante.
//! Discard your hand, ante the top card of your library, then draw seven cards.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ContractFromBelow
    .abilities(&[
        Ability::ONLY_FOR_ANTE,
        Ability::spell().effect(&sequence(&[
            Effect::Discard {
                player: you(),
                count: Amount::Count(&hand_of(&Players::You)),
            },
            Effect::Keyword(&KeywordEffect::Ante(&AnteEffect::Ante(top_of_library(
                &Players::You,
                1,
            )))),
            draw(you(), 7),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CAST: Scenario = Scenario::setup()
        .battlefield(P0, &[Card::Swamp])
        .hand(P0, &[Card::ContractFromBelow, Card::Mountain]);

    pub const SCENARIOS: &[Scenario] = &[
        CAST.titled("Discards the hand, antes a card, then draws seven")
            .library(P0, &[Card::Plains; 8])
            .actions(&[
                ME.casts(Card::ContractFromBelow),
                Resolve,
                ME.has(Zone::Graveyard, Card::Mountain, 1),
                ME.has(Zone::Ante, Card::Plains, 1),
                ME.has(Zone::Hand, Card::Plains, 7),
                ME.has_cards(Zone::Hand, 7),
                ME.has_cards(Zone::Library, 0),
            ]),
        CAST.titled("With an empty library the hand is still discarded")
            .library(P0, &[])
            .actions(&[
                ME.casts(Card::ContractFromBelow),
                Resolve,
                ME.has(Zone::Graveyard, Card::Mountain, 1),
                ME.has_cards(Zone::Ante, 0),
                ME.has_cards(Zone::Hand, 0),
            ]),
    ];
}
