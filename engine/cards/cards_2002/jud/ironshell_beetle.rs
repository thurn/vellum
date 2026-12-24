// Generated from the card store by `just card header`: notes go below the end marker.
//! Ironshell Beetle {1}{G}
//! Creature — Insect, 1/1
//!
//! When this creature enters, put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (unread a8625ee29692, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronshellBeetle
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
