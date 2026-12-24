// Generated from the card store by `just card header`: notes go below the end marker.
//! Morale {1}{W}{W}
//! Instant
//!
//! Attacking creatures get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 27f3016c708a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Morale
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ])),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
