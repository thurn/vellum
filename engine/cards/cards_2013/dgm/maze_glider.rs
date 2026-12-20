// Generated from the card store by `just card header`: notes go below the end marker.
//! Maze Glider {5}{U}
//! Creature — Elemental, 3/5
//!
//! Flying
//! Multicolored creatures you control have flying.
// End of the generated card header.
// Phase draft b00f7e207093: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MazeGlider
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Multicolored,
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .card();
