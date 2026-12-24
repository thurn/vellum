// Generated from the card store by `just card header`: notes go below the end marker.
//! Ornery Kudu {2}{G}
//! Creature — Antelope, 3/4
//!
//! When this creature enters, put a -1/-1 counter on target creature you control.
// End of the generated card header.
// Provisional (unread 80915dcb113f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrneryKudu
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&add_counters(target(), CounterKind::MinusOne, 1))])
    .card();
