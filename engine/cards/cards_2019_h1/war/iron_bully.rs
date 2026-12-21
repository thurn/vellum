// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Bully {3}
//! Artifact Creature — Golem, 1/1
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When this creature enters, put a +1/+1 counter on target creature.
// End of the generated card header.
// Phase draft 8db77442eaa8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronBully
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
