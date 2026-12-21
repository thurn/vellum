// Generated from the card store by `just card header`: notes go below the end marker.
//! Valorous Charge {1}{W}{W}
//! Sorcery
//!
//! White creatures get +2/+0 until end of turn.
// End of the generated card header.
// Phase draft a31f4fff9deb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
