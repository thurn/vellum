// Generated from the card store by `just card header`: notes go below the end marker.
//! Ridgescale Tusker {3}{G}{G}
//! Creature — Pangolin Beast, 5/5
//!
//! When this creature enters, put a +1/+1 counter on each other creature you control.
// End of the generated card header.
// Provisional (unread d31db1c971c1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RidgescaleTusker
    .abilities(&[when_enters(&add_counters(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
