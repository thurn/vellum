// Generated from the card store by `just card header`: notes go below the end marker.
//! Darkness Descends {2}{B}{B}
//! Sorcery
//!
//! Put two -1/-1 counters on each creature.
// End of the generated card header.
// Phase draft c6989f9b97a1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarknessDescends
    .abilities(&[Ability::spell().effect(&add_counters(
        permanents(Filter::Types(Types::CREATURE)),
        CounterKind::MinusOne,
        2,
    ))])
    .card();
