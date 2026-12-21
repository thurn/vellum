// Generated from the card store by `just card header`: notes go below the end marker.
//! Celestial Unicorn {2}{W}
//! Creature — Unicorn, 3/2
//!
//! Whenever you gain life, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft f359536e2946: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CelestialUnicorn
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
