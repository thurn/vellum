// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Snuffers {2}{B}{B}
//! Creature — Elemental Shaman, 3/3
//!
//! When this creature enters, put a -1/-1 counter on each creature.
// End of the generated card header.
// Provisional (unread 7a1a62dc3f2a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulSnuffers
    .abilities(&[when_enters(&add_counters(
        permanents(Filter::Types(Types::CREATURE)),
        CounterKind::MinusOne,
        1,
    ))])
    .card();
