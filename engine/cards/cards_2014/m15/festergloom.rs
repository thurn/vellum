// Generated from the card store by `just card header`: notes go below the end marker.
//! Festergloom {2}{B}
//! Sorcery
//!
//! Nonblack creatures get -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 093bd2b4ee90, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Festergloom
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Colors(Colors::BLACK)),
        ])),
        &[Modification::ModifyPt(-1, -1)],
        Duration::EndOfTurn,
    ))])
    .card();
