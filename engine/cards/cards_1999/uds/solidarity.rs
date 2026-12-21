// Generated from the card store by `just card header`: notes go below the end marker.
//! Solidarity {3}{W}
//! Instant
//!
//! Creatures you control get +0/+5 until end of turn.
// End of the generated card header.
// Phase draft bcfa87e5e111: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Solidarity
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(0, 5)],
        Duration::EndOfTurn,
    ))])
    .card();
