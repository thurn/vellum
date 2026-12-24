// Generated from the card store by `just card header`: notes go below the end marker.
//! Twisted Spider-Clone {3}{G}
//! Creature — Spider Human, 4/4
//!
//! When this creature enters, put a +1/+1 counter on each creature you control with a +1/+1 counter
//! on it.
// End of the generated card header.
// Provisional (unread df1dd773b5ed, rulings, ui): `just set debt` says what is left to settle.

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
