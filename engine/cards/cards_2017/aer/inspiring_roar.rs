// Generated from the card store by `just card header`: notes go below the end marker.
//! Inspiring Roar {3}{W}
//! Sorcery
//!
//! Put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Phase draft 9c8f7d8ebb4e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InspiringRoar
    .abilities(&[Ability::spell().effect(&add_counters(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
