// Generated from the card store by `just card header`: notes go below the end marker.
//! Veteran of the Depths {3}{W}
//! Creature — Merfolk Soldier, 2/2
//!
//! Whenever this creature becomes tapped, you may put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread 4d6a5ad900c7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VeteranOfTheDepths
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED)
        .effect(&may(you(), &add_counters(this(), CounterKind::PlusOne, 1)))])
    .card();
