// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Snuffers {2}{B}{B}
//! Creature — Elemental Shaman, 3/3
//!
//! When this creature enters, put a -1/-1 counter on each creature.
// End of the generated card header.
// Phase draft 7a1a62dc3f2a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulSnuffers
    .abilities(&[when_enters(&add_counters(
        permanents(Filter::Types(Types::CREATURE)),
        CounterKind::MinusOne,
        1,
    ))])
    .card();
