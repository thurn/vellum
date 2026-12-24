// Generated from the card store by `just card header`: notes go below the end marker.
//! Valorous Charge {1}{W}{W}
//! Sorcery
//!
//! White creatures get +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread a31f4fff9deb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ValorousCharge
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::WHITE),
        ])),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
