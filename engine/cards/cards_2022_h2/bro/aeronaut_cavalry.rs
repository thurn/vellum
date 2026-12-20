// Generated from the card store by `just card header`: notes go below the end marker.
//! Aeronaut Cavalry {4}{W}
//! Creature — Human Soldier, 3/4
//!
//! Flying
//! When this creature enters, put a +1/+1 counter on another target Soldier you control.
// End of the generated card header.
// Phase draft 20aa004a09fc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AeronautCavalry
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Soldier),
                    Filter::Whose(&Players::You),
                ]),
            )
            .other(),
        )
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
