// Generated from the card store by `just card header`: notes go below the end marker.
//! Headlong Rush {1}{R}
//! Instant
//!
//! Attacking creatures gain first strike until end of turn.
// End of the generated card header.
// Provisional (unread 4f9e3e6924d1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeadlongRush
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ])),
        &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        Duration::EndOfTurn,
    ))])
    .card();
