// Generated from the card store by `just card header`: notes go below the end marker.
//! Shrivel {1}{B}
//! Sorcery
//!
//! All creatures get -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 348ec849dacb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shrivel
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::Types(Types::CREATURE)),
        &[Modification::ModifyPt(-1, -1)],
        Duration::EndOfTurn,
    ))])
    .card();
