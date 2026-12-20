// Generated from the card store by `just card header`: notes go below the end marker.
//! Cleaver Riot {4}{R}
//! Sorcery
//!
//! Creatures you control gain double strike until end of turn. (They deal both first-strike and
//! regular combat damage.)
// End of the generated card header.
// Phase draft d5ac59c21c6a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CleaverRiot
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        Duration::EndOfTurn,
    ))])
    .card();
