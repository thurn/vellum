// Generated from the card store by `just card header`: notes go below the end marker.
//! Wurmskin Forger {5}{G}{G}
//! Creature — Elf Warrior, 2/2
//!
//! When this creature enters, distribute three +1/+1 counters among one, two, or three target
//! creatures.
// End of the generated card header.
// Provisional (unread a3feab5f0d6c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WurmskinForger
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature().range(1, 3))
        .effect(&distribute_counters(CounterKind::PlusOne, 3))])
    .card();
