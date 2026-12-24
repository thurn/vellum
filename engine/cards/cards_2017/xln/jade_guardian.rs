// Generated from the card store by `just card header`: notes go below the end marker.
//! Jade Guardian {3}{G}
//! Creature — Merfolk Shaman, 2/2
//!
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! When this creature enters, put a +1/+1 counter on target Merfolk you control.
// End of the generated card header.
// Provisional (unread 043365470a1f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JadeGuardian
    .keywords(Keywords::HEXPROOF)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Subtype(Subtype::Merfolk),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
