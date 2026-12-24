// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodtithe Collector {4}{B}
//! Creature — Vampire Noble, 3/4
//!
//! Flying
//! When this creature enters, if an opponent lost life this turn, each opponent discards a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodtitheCollector
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::EachOpponent, Tally::LifeLost, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&discard(each_opponent(), 1))])
    .card();
