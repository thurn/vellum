// Generated from the card store by `just card header`: notes go below the end marker.
//! Marsh Gas {B}
//! Instant
//!
//! All creatures get -2/-0 until end of turn.
// End of the generated card header.
// Provisional (unread 267fdfb4d438, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarshGas
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::Types(Types::CREATURE)),
        &[Modification::ModifyPt(-2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
