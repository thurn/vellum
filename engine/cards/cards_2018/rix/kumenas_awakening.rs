// Generated from the card store by `just card header`: notes go below the end marker.
//! Kumena's Awakening {2}{U}{U}
//! Enchantment
//!
//! Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the
//! game.)
//! At the beginning of your upkeep, each player draws a card. If you have the city's blessing,
//! instead only you draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KumenasAwakening
    .keywords(Keywords::ASCEND)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&if_else(
            Condition::Holds(you(), PlayerDesignation::CitysBlessing),
            &draw(you(), 1),
            &draw(Players::EachPlayer, 1),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("with three players and no blessing, each player draws on your upkeep")
            .seats(3)
            .battlefield(P0, &[Card::KumenasAwakening])
            .library(P0, &[Card::Island; 2])
            .library(P1, &[Card::Island; 2])
            .library(P2, &[Card::Island; 2])
            .actions(&[
                advance_to(4, TurnStep::Upkeep),
                Resolve,
                // P1 and P2 each drew 1 card on their own turn's draw step (turns 2 and 3).
                ME.has_cards(Zone::Hand, 1),
                THEM.has_cards(Zone::Hand, 2),
                Player(P2).has_cards(Zone::Hand, 2),
            ]),
        Scenario::new("with three players and city's blessing, only you draw on your upkeep")
            .seats(3)
            .battlefield(
                P0,
                &[
                    Card::KumenasAwakening,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .library(P0, &[Card::Island; 2])
            .library(P1, &[Card::Island; 2])
            .library(P2, &[Card::Island; 2])
            .actions(&[
                advance_to(4, TurnStep::Upkeep),
                Resolve,
                // P1 and P2 each drew 1 card on their own turn's draw step (turns 2 and 3).
                ME.has_cards(Zone::Hand, 1),
                THEM.has_cards(Zone::Hand, 1),
                Player(P2).has_cards(Zone::Hand, 1),
            ]),
    ];
}
