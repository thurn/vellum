// Generated from the card store by `just card header`: notes go below the end marker.
//! Deeproot Champion {1}{G}
//! Creature — Merfolk Shaman, 1/1
//!
//! Whenever you cast a noncreature spell, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 64de14cb382b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
