// Generated from the card store by `just card header`: notes go below the end marker.
//! Infest {1}{B}{B}
//! Sorcery
//!
//! All creatures get -2/-2 until end of turn.
// End of the generated card header.
// Provisional (unread 4792304b1c70, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Infest
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::Types(Types::CREATURE)),
        &[Modification::ModifyPt(-2, -2)],
        Duration::EndOfTurn,
    ))])
    .card();
