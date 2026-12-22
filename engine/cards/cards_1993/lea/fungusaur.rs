// Generated from the card store by `just card header`: notes go below the end marker.
//! Fungusaur {3}{G}
//! Creature — Fungus Dinosaur, 2/2
//!
//! Whenever this creature is dealt damage, put a +1/+1 counter on it.
// End of the generated card header.
// Phase draft b593da09ac94: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fungusaur
    .abilities(&[
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
