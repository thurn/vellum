// Generated from the card store by `just card header`: notes go below the end marker.
//! Stromkirk Mentor {3}{B}
//! Creature — Vampire Soldier, 4/2
//!
//! When this creature enters, put a +1/+1 counter on another target Vampire you control.
// End of the generated card header.
// Phase draft 99b6462c7d74: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StromkirkMentor
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Vampire),
                    Filter::Whose(&Players::You),
                ]),
            )
            .other(),
        )
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
