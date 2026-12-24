// Generated from the card store by `just card header`: notes go below the end marker.
//! Guul Draz Mucklord {2}{B}
//! Creature — Crocodile, 2/3
//!
//! When this creature dies, put a +1/+1 counter on target creature you control.
// End of the generated card header.
// Provisional (unread 18dfcadccedc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuulDrazMucklord
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
