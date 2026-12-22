// Generated from the card store by `just card header`: notes go below the end marker.
//! Pest Mascot {1}{B}{G}
//! Creature — Pest Ape, 2/3
//!
//! Trample
//! Whenever you gain life, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft db13ce487612: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PestMascot
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
