// Generated from the card store by `just card header`: notes go below the end marker.
//! Rally {W}{W}
//! Instant
//!
//! Blocking creatures get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread bf4b9b70c048, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rally
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Blocking,
        ])),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
