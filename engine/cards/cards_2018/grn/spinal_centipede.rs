// Generated from the card store by `just card header`: notes go below the end marker.
//! Spinal Centipede {2}{B}
//! Creature — Insect, 3/2
//!
//! When this creature dies, put a +1/+1 counter on target creature you control.
// End of the generated card header.
// Phase draft 83e44bde2df3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpinalCentipede
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
