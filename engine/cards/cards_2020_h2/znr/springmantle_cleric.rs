// Generated from the card store by `just card header`: notes go below the end marker.
//! Springmantle Cleric {4}{G}
//! Creature — Elf Cleric, 2/3
//!
//! This creature enters with a +1/+1 counter on it for each color of mana spent to cast it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpringmantleCleric
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Paid(PaidAmount::ColorsSpent),
    ))])
    .card();
