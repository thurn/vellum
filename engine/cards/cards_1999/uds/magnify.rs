// Generated from the card store by `just card header`: notes go below the end marker.
//! Magnify {G}
//! Instant
//!
//! All creatures get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread ae407f8b86d7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Magnify
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::Types(Types::CREATURE)),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
