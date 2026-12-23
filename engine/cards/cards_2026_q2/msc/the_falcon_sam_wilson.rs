// Generated from the card store by `just card header`: notes go below the end marker.
//! The Falcon, Sam Wilson {4}{W}
//! Legendary Creature — Human Hero, 3/3
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! When The Falcon enters, put a +1/+1 counter on each other creature you control.
// End of the generated card header.
// Phase draft d4dc8e4d0f44: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheFalconSamWilson
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&add_counters(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
