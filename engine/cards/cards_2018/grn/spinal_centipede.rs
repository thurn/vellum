// Generated from the card store by `just card header`: notes go below the end marker.
//! Spinal Centipede {2}{B}
//! Creature — Insect, 3/2
//!
//! When this creature dies, put a +1/+1 counter on target creature you control.
// End of the generated card header.
// Provisional (unread 83e44bde2df3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpinalCentipede
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
