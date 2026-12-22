// Generated from the card store by `just card header`: notes go below the end marker.
//! Piety {2}{W}
//! Instant
//!
//! Blocking creatures get +0/+3 until end of turn.
// End of the generated card header.
// Phase draft 16ff921f27e6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Piety
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Blocking,
        ])),
        &[Modification::ModifyPt(0, 3)],
        Duration::EndOfTurn,
    ))])
    .card();
