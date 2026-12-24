// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Bully {3}
//! Artifact Creature — Golem, 1/1
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When this creature enters, put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (unread 8db77442eaa8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronBully
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
