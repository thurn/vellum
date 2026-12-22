// Generated from the card store by `just card header`: notes go below the end marker.
//! Rally {W}{W}
//! Instant
//!
//! Blocking creatures get +1/+1 until end of turn.
// End of the generated card header.
// Phase draft bf4b9b70c048: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rally
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Blocking,
        ])),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
