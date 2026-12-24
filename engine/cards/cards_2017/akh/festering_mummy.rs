// Generated from the card store by `just card header`: notes go below the end marker.
//! Festering Mummy {B}
//! Creature — Zombie, 1/1
//!
//! When this creature dies, you may put a -1/-1 counter on target creature.
// End of the generated card header.
// Provisional (unread 0781900d9bf4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FesteringMummy
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::creature())
        .effect(&may(
            you(),
            &add_counters(target(), CounterKind::MinusOne, 1),
        ))])
    .card();
