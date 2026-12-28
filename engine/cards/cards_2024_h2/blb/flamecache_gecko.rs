// Generated from the card store by `just card header`: notes go below the end marker.
//! Flamecache Gecko {1}{R}
//! Creature — Lizard Warlock, 2/2
//!
//! When this creature enters, if an opponent lost life this turn, add {B}{R}.
//! {1}{R}, Discard a card: Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlamecacheGecko
    .abilities(&[
        when_enters(&sequence(&[
            Effect::Mana(ManaGain::OfKind {
                player: you(),
                kind: ManaColor::Black,
                amount: Amount::Fixed(1),
                spent_only: None,
            }),
            Effect::Mana(ManaGain::OfKind {
                player: you(),
                kind: ManaColor::Red,
                amount: Amount::Fixed(1),
                spent_only: None,
            }),
        ]))
        .only_if(&Condition::LostLifeThisTurn(Players::EachOpponent)),
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::discard(Filter::Any)]))
            .effect(&draw(you(), 1)),
    ])
    .card();
