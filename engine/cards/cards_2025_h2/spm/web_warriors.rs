// Generated from the card store by `just card header`: notes go below the end marker.
//! Web-Warriors {4}{G/W}
//! Creature — Spider Hero, 4/3
//!
//! When this creature enters, put a +1/+1 counter on each other creature you control.
// End of the generated card header.
// Phase draft 7446c8412160: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WebWarriors
    .abilities(&[when_enters(&add_counters(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
