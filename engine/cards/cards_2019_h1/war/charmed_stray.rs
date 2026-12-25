// Generated from the card store by `just card header`: notes go below the end marker.
//! Charmed Stray {W}
//! Creature — Cat, 1/1
//!
//! Lifelink
//! When this creature enters, put a +1/+1 counter on each other creature you control named Charmed
//! Stray.
// End of the generated card header.
// Provisional (unread 88862493a11f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CharmedStray
    .keywords(Keywords::LIFELINK)
    .abilities(&[when_enters(&add_counters(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Named("Charmed Stray"),
        ]))),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
