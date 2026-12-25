// Generated from the card store by `just card header`: notes go below the end marker.
//! Vineshaper Mystic {2}{G}
//! Creature — Merfolk Shaman, 1/3
//!
//! When this creature enters, put a +1/+1 counter on each of up to two target Merfolk you control.
// End of the generated card header.
// Provisional (unread d0570239028a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VineshaperMystic
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Subtype(Subtype::Merfolk),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
