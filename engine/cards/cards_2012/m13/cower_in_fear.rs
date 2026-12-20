// Generated from the card store by `just card header`: notes go below the end marker.
//! Cower in Fear {1}{B}{B}
//! Instant
//!
//! Creatures your opponents control get -1/-1 until end of turn.
// End of the generated card header.
// Phase draft 6f7a8b5277b8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CowerInFear
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ])),
        &[Modification::ModifyPt(-1, -1)],
        Duration::EndOfTurn,
    ))])
    .card();
