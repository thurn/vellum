// Generated from the card store by `just card header`: notes go below the end marker.
//! Choking Fumes {2}{W}
//! Instant
//!
//! Put a -1/-1 counter on each attacking creature.
// End of the generated card header.
// Phase draft 6f8db520d55d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChokingFumes
    .abilities(&[Ability::spell().effect(&add_counters(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ])),
        CounterKind::MinusOne,
        1,
    ))])
    .card();
