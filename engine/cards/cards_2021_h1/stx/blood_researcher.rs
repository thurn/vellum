// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Researcher {1}{B}{G}
//! Creature — Vampire Druid, 2/2
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever you gain life, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 02c2ac6e743d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodResearcher
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
