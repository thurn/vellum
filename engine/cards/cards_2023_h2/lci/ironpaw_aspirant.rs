// Generated from the card store by `just card header`: notes go below the end marker.
//! Ironpaw Aspirant {1}{W}
//! Creature — Cat Warrior, 1/2
//!
//! When this creature enters, put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (unread 8d6f9d279411, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronpawAspirant
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
