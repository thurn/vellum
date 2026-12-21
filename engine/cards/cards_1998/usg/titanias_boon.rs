// Generated from the card store by `just card header`: notes go below the end marker.
//! Titania's Boon {3}{G}
//! Sorcery
//!
//! Put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Phase draft 3fddf7990e4f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TitaniasBoon
    .abilities(&[Ability::spell().effect(&add_counters(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
