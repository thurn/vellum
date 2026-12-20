// Generated from the card store by `just card header`: notes go below the end marker.
//! Maze Rusher {5}{R}
//! Creature — Elemental, 6/3
//!
//! Haste
//! Multicolored creatures you control have haste.
// End of the generated card header.
// Phase draft 25379dfeef4c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MazeRusher
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Multicolored,
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::HASTE)],
    })])
    .card();
