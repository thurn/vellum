// Generated from the card store by `just card header`: notes go below the end marker.
//! Festering Mummy {B}
//! Creature — Zombie, 1/1
//!
//! When this creature dies, you may put a -1/-1 counter on target creature.
// End of the generated card header.
// Phase draft 0781900d9bf4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FesteringMummy
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::creature())
        .effect(&may(
            you(),
            &add_counters(target(), CounterKind::MinusOne, 1),
        ))])
    .card();
