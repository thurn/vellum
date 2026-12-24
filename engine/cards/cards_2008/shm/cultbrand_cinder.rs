// Generated from the card store by `just card header`: notes go below the end marker.
//! Cultbrand Cinder {4}{B/R}
//! Creature — Elemental Shaman, 3/3
//!
//! When this creature enters, put a -1/-1 counter on target creature.
// End of the generated card header.
// Provisional (unread 28fc9b670c44, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CultbrandCinder
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::MinusOne, 1))])
    .card();
