// Generated from the card store by `just card header`: notes go below the end marker.
//! Keen-Eyed Raven {2}{W}
//! Creature — Bird, 2/2
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! When this creature enters, put a +1/+1 counter on another target creature you control.
// End of the generated card header.
// Provisional (unread e9ac25979811, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeenEyedRaven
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
