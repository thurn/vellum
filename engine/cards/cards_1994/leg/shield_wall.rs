// Generated from the card store by `just card header`: notes go below the end marker.
//! Shield Wall {1}{W}
//! Instant
//!
//! Creatures you control get +0/+2 until end of turn.
// End of the generated card header.
// Phase draft 284d30840f19: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShieldWall
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(0, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
