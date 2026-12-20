// Generated from the card store by `just card header`: notes go below the end marker.
//! Infest {1}{B}{B}
//! Sorcery
//!
//! All creatures get -2/-2 until end of turn.
// End of the generated card header.
// Phase draft 4792304b1c70: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Infest
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::Types(Types::CREATURE)),
        &[Modification::ModifyPt(-2, -2)],
        Duration::EndOfTurn,
    ))])
    .card();
