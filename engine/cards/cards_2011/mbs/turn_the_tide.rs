// Generated from the card store by `just card header`: notes go below the end marker.
//! Turn the Tide {1}{U}
//! Instant
//!
//! Creatures your opponents control get -2/-0 until end of turn.
// End of the generated card header.
// Phase draft 18a9e722db24: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TurnTheTide
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ])),
        &[Modification::ModifyPt(-2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
