// Generated from the card store by `just card header`: notes go below the end marker.
//! Nausea {1}{B}
//! Sorcery
//!
//! All creatures get -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 46873e23b043, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Nausea
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::Types(Types::CREATURE)),
        &[Modification::ModifyPt(-1, -1)],
        Duration::EndOfTurn,
    ))])
    .card();
