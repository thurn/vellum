// Generated from the card store by `just card header`: notes go below the end marker.
//! Heroic Intervention {1}{G}
//! Instant
//!
//! Permanents you control gain hexproof and indestructible until end of turn.
// End of the generated card header.
// Phase draft 31579709d663: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeroicIntervention
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::Whose(&Players::You)),
        &[Modification::AddKeywords(
            Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
