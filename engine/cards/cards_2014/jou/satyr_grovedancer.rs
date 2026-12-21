// Generated from the card store by `just card header`: notes go below the end marker.
//! Satyr Grovedancer {1}{G}
//! Creature — Satyr Shaman, 1/1
//!
//! When this creature enters, put a +1/+1 counter on target creature.
// End of the generated card header.
// Phase draft fe18e6c2037d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SatyrGrovedancer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
