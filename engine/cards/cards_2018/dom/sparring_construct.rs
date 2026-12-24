// Generated from the card store by `just card header`: notes go below the end marker.
//! Sparring Construct {1}
//! Artifact Creature — Construct, 1/1
//!
//! When this creature dies, put a +1/+1 counter on target creature you control.
// End of the generated card header.
// Provisional (unread b1395f76a07a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SparringConstruct
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
