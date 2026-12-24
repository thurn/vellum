// Generated from the card store by `just card header`: notes go below the end marker.
//! Web-Warriors {4}{G/W}
//! Creature — Spider Hero, 4/3
//!
//! When this creature enters, put a +1/+1 counter on each other creature you control.
// End of the generated card header.
// Provisional (unread 7446c8412160, rulings, ui): `just set debt` says what is left to settle.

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
