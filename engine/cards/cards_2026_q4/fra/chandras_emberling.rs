// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra's Emberling {2}{R}
//! Creature — Gremlin Elemental, 2/2
//!
//! Haste
//! Whenever you cast a noncreature spell, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 35b04be9c497, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChandrasEmberling
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
