// Generated from the card store by `just card header`: notes go below the end marker.
//! Festergloom {2}{B}
//! Sorcery
//!
//! Nonblack creatures get -1/-1 until end of turn.
// End of the generated card header.
// Phase draft 093bd2b4ee90: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
