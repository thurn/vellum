// Generated from the card store by `just card header`: notes go below the end marker.
//! Sterling Supplier {4}{W}
//! Creature — Bird Soldier, 3/4
//!
//! Flying
//! When this creature enters, put a +1/+1 counter on another target creature you control.
// End of the generated card header.
// Phase draft 641e20d257cf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SterlingSupplier
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
