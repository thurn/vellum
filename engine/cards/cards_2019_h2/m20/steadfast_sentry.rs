// Generated from the card store by `just card header`: notes go below the end marker.
//! Steadfast Sentry {2}{W}
//! Creature — Human Soldier, 3/2
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! When this creature dies, put a +1/+1 counter on target creature you control.
// End of the generated card header.
// Phase draft 4cabec4a1bfe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteadfastSentry
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
