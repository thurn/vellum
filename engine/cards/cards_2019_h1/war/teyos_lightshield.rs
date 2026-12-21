// Generated from the card store by `just card header`: notes go below the end marker.
//! Teyo's Lightshield {2}{W}
//! Creature — Illusion, 0/3
//!
//! When this creature enters, put a +1/+1 counter on target creature you control.
// End of the generated card header.
// Phase draft b85ad43a62fc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeyosLightshield
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
