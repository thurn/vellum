// Generated from the card store by `just card header`: notes go below the end marker.
//! Hold the Line {1}{W}{W}
//! Instant
//!
//! Blocking creatures get +7/+7 until end of turn.
// End of the generated card header.
// Phase draft 2ed63ca81d48: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HoldTheLine
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Blocking,
        ])),
        &[Modification::ModifyPt(7, 7)],
        Duration::EndOfTurn,
    ))])
    .card();
