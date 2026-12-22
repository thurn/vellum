// Generated from the card store by `just card header`: notes go below the end marker.
//! Morale {1}{W}{W}
//! Instant
//!
//! Attacking creatures get +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 27f3016c708a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Morale
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ])),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
