// Generated from the card store by `just card header`: notes go below the end marker.
//! Shrivel {1}{B}
//! Sorcery
//!
//! All creatures get -1/-1 until end of turn.
// End of the generated card header.
// Phase draft 348ec849dacb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shrivel
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::Types(Types::CREATURE)),
        &[Modification::ModifyPt(-1, -1)],
        Duration::EndOfTurn,
    ))])
    .card();
