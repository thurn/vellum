// Generated from the card store by `just card header`: notes go below the end marker.
//! Basri's Solidarity {1}{W}
//! Sorcery
//!
//! Put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Phase draft d066ea602d2b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BasrisSolidarity
    .abilities(&[Ability::spell().effect(&add_counters(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
