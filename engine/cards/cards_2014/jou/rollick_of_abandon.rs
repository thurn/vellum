// Generated from the card store by `just card header`: notes go below the end marker.
//! Rollick of Abandon {3}{R}{R}
//! Sorcery
//!
//! All creatures get +2/-2 until end of turn.
// End of the generated card header.
// Provisional (unread 59bc2e424842, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RollickOfAbandon
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::Types(Types::CREATURE)),
        &[Modification::ModifyPt(2, -2)],
        Duration::EndOfTurn,
    ))])
    .card();
