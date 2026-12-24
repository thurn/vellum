// Generated from the card store by `just card header`: notes go below the end marker.
//! Choking Fumes {2}{W}
//! Instant
//!
//! Put a -1/-1 counter on each attacking creature.
// End of the generated card header.
// Provisional (unread 6f8db520d55d, rulings, ui): `just set debt` says what is left to settle.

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
