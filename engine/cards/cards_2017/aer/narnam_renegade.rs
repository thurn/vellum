// Generated from the card store by `just card header`: notes go below the end marker.
//! Narnam Renegade {G}
//! Creature — Elf Warrior, 1/2
//!
//! Deathtouch
//! Revolt — This creature enters with a +1/+1 counter on it if a permanent left the battlefield
//! under your control this turn.
// End of the generated card header.
// Provisional (unread ef7de4886709, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NarnamRenegade
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(1),
    ))
    .only_if(&Condition::Compare(
        Amount::Tally(Players::You, Tally::PermanentsLeft, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))
    .revolt()])
    .card();
