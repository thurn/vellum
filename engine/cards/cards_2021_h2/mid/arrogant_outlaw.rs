// Generated from the card store by `just card header`: notes go below the end marker.
//! Arrogant Outlaw {2}{B}
//! Creature — Vampire Noble, 3/2
//!
//! When this creature enters, if an opponent lost life this turn, each opponent loses 2 life and
//! you gain 2 life.
// End of the generated card header.
// Provisional (unread 7832fb83b5d3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArrogantOutlaw
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::EachOpponent, Tally::LifeLost, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&sequence(&[
            lose_life(each_opponent(), 2),
            gain_life(you(), 2),
        ]))])
    .card();
