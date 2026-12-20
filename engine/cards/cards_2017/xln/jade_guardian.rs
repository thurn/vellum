// Generated from the card store by `just card header`: notes go below the end marker.
//! Jade Guardian {3}{G}
//! Creature — Merfolk Shaman, 2/2
//!
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! When this creature enters, put a +1/+1 counter on target Merfolk you control.
// End of the generated card header.
// Phase draft 043365470a1f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
