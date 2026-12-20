// Generated from the card store by `just card header`: notes go below the end marker.
//! Pileated Provisioner {4}{W}
//! Creature — Bird Scout, 3/4
//!
//! Flying
//! When this creature enters, put a +1/+1 counter on target creature you control without flying.
// End of the generated card header.
// Phase draft 4e4b9ff6abbc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PileatedProvisioner
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
