// Generated from the card store by `just card header`: notes go below the end marker.
//! Falkenrath Pit Fighter {R}
//! Creature — Vampire Warrior, 2/1
//!
//! {1}{R}, Discard a card, Sacrifice a Vampire: Draw two cards. Activate only if an opponent lost
//! life this turn.
// End of the generated card header.
// Provisional (unread 669427ec1d98, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FalkenrathPitFighter
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{R}"),
        &[
            CostPart::discard(Filter::Any),
            CostPart::sacrifice(Filter::Subtype(Subtype::Vampire)),
        ],
    ))
    .only_if(&Condition::Compare(
        Amount::Tally(Players::EachOpponent, Tally::LifeLost, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))
    .effect(&draw(you(), 2))])
    .card();
