// Generated from the card store by `just card header`: notes go below the end marker.
//! Crocodile of the Crossing {3}{G}
//! Creature — Crocodile, 5/4
//!
//! Haste
//! When this creature enters, put a -1/-1 counter on target creature you control.
// End of the generated card header.
// Phase draft 5a1f98fae9d1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrocodileOfTheCrossing
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&add_counters(target(), CounterKind::MinusOne, 1))])
    .card();
