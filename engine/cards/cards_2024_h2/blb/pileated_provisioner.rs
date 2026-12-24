// Generated from the card store by `just card header`: notes go below the end marker.
//! Pileated Provisioner {4}{W}
//! Creature — Bird Scout, 3/4
//!
//! Flying
//! When this creature enters, put a +1/+1 counter on target creature you control without flying.
// End of the generated card header.
// Provisional (unread 4e4b9ff6abbc, rulings, ui): `just set debt` says what is left to settle.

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
