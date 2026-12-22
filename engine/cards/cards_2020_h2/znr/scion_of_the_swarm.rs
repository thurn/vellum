// Generated from the card store by `just card header`: notes go below the end marker.
//! Scion of the Swarm {3}{B}{B}
//! Creature — Vampire Cleric, 3/3
//!
//! Flying
//! Whenever you gain life, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 3576831c638f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScionOfTheSwarm
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
