// Generated from the card store by `just card header`: notes go below the end marker.
//! Satyr Grovedancer {1}{G}
//! Creature — Satyr Shaman, 1/1
//!
//! When this creature enters, put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (unread fe18e6c2037d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SatyrGrovedancer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
