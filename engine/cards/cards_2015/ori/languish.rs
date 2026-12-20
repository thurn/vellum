// Generated from the card store by `just card header`: notes go below the end marker.
//! Languish {2}{B}{B}
//! Sorcery
//!
//! All creatures get -4/-4 until end of turn.
// End of the generated card header.
// Phase draft 80040dff53d4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Languish
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::Types(Types::CREATURE)),
        &[Modification::ModifyPt(-4, -4)],
        Duration::EndOfTurn,
    ))])
    .card();
