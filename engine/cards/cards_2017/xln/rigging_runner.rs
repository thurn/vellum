// Generated from the card store by `just card header`: notes go below the end marker.
//! Rigging Runner {R}
//! Creature — Goblin Pirate, 1/1
//!
//! First strike
//! Raid — This creature enters with a +1/+1 counter on it if you attacked this turn.
// End of the generated card header.
// Provisional (unread d726af7ffa6b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiggingRunner
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(1),
    ))
    .only_if(&Condition::Compare(
        Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))])
    .card();
