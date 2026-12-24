// Generated from the card store by `just card header`: notes go below the end marker.
//! Famished Foragers {3}{R}
//! Creature — Vampire, 4/3
//!
//! When this creature enters, if an opponent lost life this turn, add {R}{R}{R}.
//! {2}{R}, Discard a card: Draw a card.
// End of the generated card header.
// Provisional (unread 32038229c97f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FamishedForagers
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachOpponent, Tally::LifeLost, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(3))),
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::discard(Filter::Any)]))
            .effect(&draw(you(), 1)),
    ])
    .card();
