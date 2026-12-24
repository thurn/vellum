// Generated from the card store by `just card header`: notes go below the end marker.
//! Patron of the Valiant {3}{W}{W}
//! Creature — Angel, 4/4
//!
//! Flying
//! When this creature enters, put a +1/+1 counter on each creature you control with a +1/+1 counter
//! on it.
// End of the generated card header.
// Provisional (unread 13c0f246ab42, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PatronOfTheValiant
    .keywords(Keywords::FLYING)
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
