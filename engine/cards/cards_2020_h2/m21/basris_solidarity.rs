// Generated from the card store by `just card header`: notes go below the end marker.
//! Basri's Solidarity {1}{W}
//! Sorcery
//!
//! Put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Provisional (unread d066ea602d2b, rulings, ui): `just set debt` says what is left to settle.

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
