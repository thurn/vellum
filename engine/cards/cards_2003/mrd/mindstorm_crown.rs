// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindstorm Crown {3}
//! Artifact
//!
//! At the beginning of your upkeep, draw a card if you had no cards in hand at the beginning of
//! this turn. If you had a card in hand, this artifact deals 1 damage to you.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindstormCrown
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&if_else(
            Condition::HadNoCardsInHandAtTurnStart(Players::You),
            &draw(you(), 1),
            &deal_damage_to(you(), 1),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CROWN: &str = Card::MindstormCrown;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("with no cards in hand as the turn began, it draws")
            .battlefield(P0, &[CROWN])
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                ME.life(20),
            ]),
        Scenario::new("with a card in hand as the turn began, it deals 1 damage")
            .battlefield(P0, &[CROWN])
            .hand(P0, &[Card::Island])
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                ME.life(19),
            ]),
    ];
}
