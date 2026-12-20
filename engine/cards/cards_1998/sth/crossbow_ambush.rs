// Generated from the card store by `just card header`: notes go below the end marker.
//! Crossbow Ambush {G}
//! Instant
//!
//! Creatures you control gain reach until end of turn. (They can block creatures with flying.)
// End of the generated card header.
// Phase draft 76fb881ed3de: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrossbowAmbush
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::AddKeywords(Keywords::REACH)],
        Duration::EndOfTurn,
    ))])
    .card();
