// Generated from the card store by `just card header`: notes go below the end marker.
//! Deeproot Champion {1}{G}
//! Creature — Merfolk Shaman, 1/1
//!
//! Whenever you cast a noncreature spell, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 64de14cb382b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeeprootChampion
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
