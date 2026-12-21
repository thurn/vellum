// Generated from the card store by `just card header`: notes go below the end marker.
//! Ambush {3}{R}
//! Instant
//!
//! Blocking creatures gain first strike until end of turn.
// End of the generated card header.
// Phase draft 1708f3c9c9e6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ambush
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Blocking,
        ])),
        &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        Duration::EndOfTurn,
    ))])
    .card();
