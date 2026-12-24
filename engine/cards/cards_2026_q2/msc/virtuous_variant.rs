// Generated from the card store by `just card header`: notes go below the end marker.
//! Virtuous Variant {2}{W}
//! Creature — Spider Human Hero, 1/2
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! When this creature enters, put a +1/+1 counter on target creature you control.
// End of the generated card header.
// Provisional (unread 1a47904c9e6b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VirtuousVariant
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
