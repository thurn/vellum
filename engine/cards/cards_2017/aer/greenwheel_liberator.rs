// Generated from the card store by `just card header`: notes go below the end marker.
//! Greenwheel Liberator {1}{G}
//! Creature — Elf Warrior, 2/1
//!
//! Revolt — This creature enters with two +1/+1 counters on it if a permanent left the battlefield
//! under your control this turn.
// End of the generated card header.
// Provisional (unread 3ad0b20ecfc2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreenwheelLiberator
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(2),
    ))
    .only_if(&Condition::Compare(
        Amount::Tally(Players::You, Tally::PermanentsLeft, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))
    .revolt()])
    .card();
