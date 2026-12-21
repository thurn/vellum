// Generated from the card store by `just card header`: notes go below the end marker.
//! Tortoise Formation {3}{U}
//! Instant
//!
//! Creatures you control gain shroud until end of turn. (They can't be the targets of spells or
//! abilities.)
// End of the generated card header.
// Phase draft 4945aeebb763: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TortoiseFormation
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::AddKeywords(Keywords::SHROUD)],
        Duration::EndOfTurn,
    ))])
    .card();
