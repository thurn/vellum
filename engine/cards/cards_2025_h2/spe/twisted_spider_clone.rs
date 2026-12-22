// Generated from the card store by `just card header`: notes go below the end marker.
//! Twisted Spider-Clone {3}{G}
//! Creature — Spider Human, 4/4
//!
//! When this creature enters, put a +1/+1 counter on each creature you control with a +1/+1 counter
//! on it.
// End of the generated card header.
// Phase draft df1dd773b5ed: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TwistedSpiderClone
    .abilities(&[when_enters(&add_counters(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            with_counter(CounterKind::PlusOne),
        ])),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
