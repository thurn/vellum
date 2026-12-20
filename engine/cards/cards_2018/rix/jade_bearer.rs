// Generated from the card store by `just card header`: notes go below the end marker.
//! Jade Bearer {G}
//! Creature — Merfolk Shaman, 1/1
//!
//! When this creature enters, put a +1/+1 counter on another target Merfolk you control.
// End of the generated card header.
// Phase draft 4aa84b8fd9ff: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JadeBearer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Merfolk),
                    Filter::Whose(&Players::You),
                ]),
            )
            .other(),
        )
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
