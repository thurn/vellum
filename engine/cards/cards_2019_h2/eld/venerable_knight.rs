// Generated from the card store by `just card header`: notes go below the end marker.
//! Venerable Knight {W}
//! Creature — Human Knight, 2/1
//!
//! When this creature dies, put a +1/+1 counter on target Knight you control.
// End of the generated card header.
// Phase draft e6e0a1ebab37: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VenerableKnight
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Subtype(Subtype::Knight),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
