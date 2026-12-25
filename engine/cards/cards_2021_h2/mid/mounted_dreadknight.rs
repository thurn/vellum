// Generated from the card store by `just card header`: notes go below the end marker.
//! Mounted Dreadknight {4}{R}
//! Creature — Vampire Knight, 5/4
//!
//! Trample
//! This creature enters with a +1/+1 counter on it if an opponent lost life this turn.
// End of the generated card header.
// Provisional (unread ac73a9ecf3ef, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MountedDreadknight
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(1),
    ))
    .only_if(&Condition::Compare(
        Amount::Tally(Players::EachOpponent, Tally::LifeLost, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))])
    .card();
