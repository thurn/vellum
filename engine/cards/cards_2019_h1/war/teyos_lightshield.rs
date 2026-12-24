// Generated from the card store by `just card header`: notes go below the end marker.
//! Teyo's Lightshield {2}{W}
//! Creature — Illusion, 0/3
//!
//! When this creature enters, put a +1/+1 counter on target creature you control.
// End of the generated card header.
// Provisional (unread b85ad43a62fc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeyosLightshield
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
