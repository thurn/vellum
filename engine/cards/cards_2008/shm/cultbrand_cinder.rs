// Generated from the card store by `just card header`: notes go below the end marker.
//! Cultbrand Cinder {4}{B/R}
//! Creature — Elemental Shaman, 3/3
//!
//! When this creature enters, put a -1/-1 counter on target creature.
// End of the generated card header.
// Phase draft 28fc9b670c44: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CultbrandCinder
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::MinusOne, 1))])
    .card();
