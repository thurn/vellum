// Generated from the card store by `just card header`: notes go below the end marker.
//! Snapping Sailback {4}{G}
//! Creature — Dinosaur, 4/4
//!
//! Flash
//! Enrage — Whenever this creature is dealt damage, put a +1/+1 counter on it. (It must survive the
//! damage to get the counter.)
// End of the generated card header.
// Provisional (unread ae07aef6a7ea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SnappingSailback
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
        .enrage()
        .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
