// Generated from the card store by `just card header`: notes go below the end marker.
//! Headlong Rush {1}{R}
//! Instant
//!
//! Attacking creatures gain first strike until end of turn.
// End of the generated card header.
// Phase draft 4f9e3e6924d1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeadlongRush
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ])),
        &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        Duration::EndOfTurn,
    ))])
    .card();
